//! Secrets des réglages d'un connecteur, au trousseau du système (`bestiaire-secrets`).
//!
//! Un connecteur renvoie ses réglages secrets compris (`Connector::configure`) ; l'application
//! les enregistre en deux parts : chaque champ secret (`token`, `apiKey`, `password`,
//! `secret`) au trousseau, sous `connector:<id>:<chemin>`, et le reste dans ses propres
//! réglages, champs secrets vidés. Dans une liste, le chemin prend l'identifiant de l'élément
//! (`sites/acme-0/auth/token`), pas sa position : retirer un site ne décale pas les autres.
//!
//! Repris d'Inkoi `src-tauri/src/secrets.rs` (d5ddf2a, `connector_secrets`, `strip_secrets`,
//! `fill_secrets`, `borrow_tokens`). Écart : la reprise d'un jeton suit le manifeste
//! (`ConnectorManifest::credentials_from`) au lieu d'un identifiant écrit en dur.

use bestiaire_net::reqwest::Url;
use bestiaire_secrets::SecretStore;
use serde_json::Value;

use crate::Result;
use crate::error::err;

/// Noms des champs secrets dans les réglages d'un connecteur.
pub const SECRET_FIELDS: &[&str] = &["token", "apiKey", "password", "secret"];

/// Champ des réglages qui demande la reprise du jeton d'un site d'un autre connecteur.
pub const TOKEN_FROM: &str = "tokenFrom";

/// Clé au trousseau d'un secret : `connector:<id>:<chemin>`.
pub fn secret_key(id: &str, path: &str) -> String {
    format!("connector:{id}:{path}")
}

/// Segment de chemin d'un élément de liste : son `id` s'il en a un, sinon sa position.
fn segment(item: &Value, index: usize) -> String {
    item.get("id")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| index.to_string())
}

fn child(path: &str, name: &str) -> String {
    if path.is_empty() {
        name.to_owned()
    } else {
        format!("{path}/{name}")
    }
}

/// Champs secrets des réglages d'un connecteur : clé au trousseau et valeur (`None` si le
/// champ est vide ou `null` : le secret est à effacer).
pub fn secret_entries(id: &str, config: &Value) -> Vec<(String, Option<String>)> {
    fn walk(value: &Value, path: &str, out: &mut Vec<(String, Option<String>)>) {
        match value {
            Value::Object(map) => {
                for (name, value) in map {
                    let path = child(path, name);
                    match value {
                        Value::String(s) if SECRET_FIELDS.contains(&name.as_str()) => {
                            out.push((path, Some(s.clone()).filter(|s| !s.is_empty())));
                        }
                        Value::Null if SECRET_FIELDS.contains(&name.as_str()) => out.push((path, None)),
                        _ => walk(value, &path, out),
                    }
                }
            }
            Value::Array(items) => {
                for (index, item) in items.iter().enumerate() {
                    walk(item, &child(path, &segment(item, index)), out);
                }
            }
            _ => {}
        }
    }
    let mut out = Vec::new();
    walk(config, "", &mut out);
    out.into_iter()
        .map(|(path, secret)| (secret_key(id, &path), secret))
        .collect()
}

/// Remplace chaque secret par une chaîne vide (forme gardée par l'application).
pub fn strip_secrets(config: &mut Value) {
    match config {
        Value::Object(map) => {
            for (name, value) in map.iter_mut() {
                if SECRET_FIELDS.contains(&name.as_str()) && value.is_string() {
                    *value = Value::String(String::new());
                } else {
                    strip_secrets(value);
                }
            }
        }
        Value::Array(items) => items.iter_mut().for_each(strip_secrets),
        _ => {}
    }
}

/// Remet les secrets du trousseau dans les champs vides de réglages relus.
pub fn fill_secrets(id: &str, config: &mut Value, secrets: &dyn SecretStore) -> Result<()> {
    fn walk(value: &mut Value, path: &str, id: &str, secrets: &dyn SecretStore) -> Result<()> {
        match value {
            Value::Object(map) => {
                for (name, value) in map.iter_mut() {
                    let path = child(path, name);
                    if SECRET_FIELDS.contains(&name.as_str()) && value.as_str() == Some("") {
                        if let Some(secret) = secrets.get(&secret_key(id, &path))? {
                            *value = Value::String(secret);
                        }
                    } else {
                        walk(value, &path, id, secrets)?;
                    }
                }
            }
            Value::Array(items) => {
                for (index, item) in items.iter_mut().enumerate() {
                    let path = child(path, &segment(item, index));
                    walk(item, &path, id, secrets)?;
                }
            }
            _ => {}
        }
        Ok(())
    }
    walk(config, "", id, secrets)
}

/// Hôte d'une adresse, en minuscules (`None` si l'adresse est invalide).
fn host_of(url: &str) -> Option<String> {
    Url::parse(url).ok()?.host_str().map(str::to_ascii_lowercase)
}

/// Reprise du jeton d'un site d'un autre connecteur, `source` (celui que déclare
/// `credentials_from` dans le manifeste : même compte Atlassian pour Jira et Confluence).
///
/// Un site qui porte `tokenFrom: "<siteId>"` et un jeton vide reçoit, du trousseau, celui du
/// site de même identifiant dans `source_config`, **seulement si les deux adresses ont le même
/// hôte** : une interface compromise ne peut pas envoyer le jeton à une autre adresse. Le champ
/// `tokenFrom` est toujours retiré ; l'interface n'a jamais vu le jeton.
pub fn borrow_tokens(
    config: &mut Value,
    source: &str,
    source_config: Option<&Value>,
    secrets: &dyn SecretStore,
) -> Result<()> {
    let Some(sites) = config.get_mut("sites").and_then(Value::as_array_mut) else {
        return Ok(());
    };
    for site in sites.iter_mut().filter_map(Value::as_object_mut) {
        let Some(from) = site.remove(TOKEN_FROM) else {
            continue;
        };
        let from = from.as_str().unwrap_or_default();
        let source_site = source_config
            .and_then(|c| c["sites"].as_array())
            .into_iter()
            .flatten()
            .find(|s| s["id"].as_str() == Some(from));
        let same_host = source_site.is_some_and(|s| {
            let theirs = s["baseUrl"].as_str().and_then(host_of);
            theirs.is_some() && theirs == site.get("baseUrl").and_then(Value::as_str).and_then(host_of)
        });
        if !same_host {
            return Err(err!(InvalidInput, TOKEN_FROM).detail(format!("{source}/{from}")));
        }
        let Some(auth) = site.get_mut("auth").and_then(Value::as_object_mut) else {
            continue;
        };
        if auth.get("token").and_then(Value::as_str).is_some_and(|t| !t.is_empty()) {
            continue;
        }
        if let Some(token) = secrets.get(&secret_key(source, &format!("sites/{from}/auth/token")))? {
            auth.insert("token".into(), Value::String(token));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ErrorCode;
    use bestiaire_secrets::{MemoryStore, UnavailableStore};
    use serde_json::json;

    fn jira(token: &str) -> Value {
        json!({ "sites": [
            { "id": "acme-0", "name": "Acme", "baseUrl": "https://acme.atlassian.net", "deployment": "cloud",
              "auth": { "type": "basic", "username": "moi@acme.fr", "token": token } },
            { "id": "public-1", "name": "Apache", "baseUrl": "https://issues.apache.org/jira",
              "deployment": "server", "auth": { "type": "none" } }
        ]})
    }

    #[test]
    fn secrets_ranges_par_identifiant() {
        let entries = secret_entries("jira", &jira("jeton"));
        assert_eq!(
            entries,
            [(
                "connector:jira:sites/acme-0/auth/token".to_owned(),
                Some("jeton".to_owned())
            )]
        );
        let mut stripped = jira("jeton");
        strip_secrets(&mut stripped);
        assert_eq!(stripped, jira(""));

        let secrets = MemoryStore::default();
        secrets.set("connector:jira:sites/acme-0/auth/token", "jeton").unwrap();
        fill_secrets("jira", &mut stripped, &secrets).unwrap();
        assert_eq!(stripped, jira("jeton"));

        // Secrets vides ou nuls : à effacer ; sans identifiant, la position sert de chemin.
        let entries = secret_entries(
            "x",
            &json!({ "account": { "token": null }, "feeds": [{ "secret": "" }] }),
        );
        assert_eq!(
            entries,
            [
                ("connector:x:account/token".to_owned(), None),
                ("connector:x:feeds/0/secret".to_owned(), None)
            ]
        );
        let mut config = jira("");
        assert_eq!(
            fill_secrets("jira", &mut config, &UnavailableStore).unwrap_err().code,
            ErrorCode::KeyringUnavailable
        );
    }

    #[test]
    fn un_site_confluence_reprend_le_jeton_jira_du_meme_hote() {
        let secrets = MemoryStore::default();
        secrets
            .set("connector:jira:sites/acme-0/auth/token", "jeton-jira")
            .unwrap();
        let jira = jira("");
        let mut config = json!({ "sites": [{
            "id": "acme", "baseUrl": "https://ACME.atlassian.net/wiki", "tokenFrom": "acme-0",
            "auth": { "type": "basic", "username": "moi@acme.fr", "token": "" }
        }]});
        borrow_tokens(&mut config, "jira", Some(&jira), &secrets).unwrap();
        assert_eq!(config["sites"][0]["auth"]["token"], "jeton-jira");
        assert!(config["sites"][0].get("tokenFrom").is_none());

        // Une autre adresse ne reçoit jamais le jeton.
        let mut elsewhere = json!({ "sites": [{
            "id": "x", "baseUrl": "https://pirate.example", "tokenFrom": "acme-0",
            "auth": { "type": "basic", "username": "moi@acme.fr", "token": "" }
        }]});
        let error = borrow_tokens(&mut elsewhere, "jira", Some(&jira), &secrets).unwrap_err();
        assert_eq!(error.code, ErrorCode::InvalidInput);
        assert_eq!(error.subject.as_deref(), Some("tokenFrom"));
        assert_eq!(elsewhere["sites"][0]["auth"]["token"], "");

        // Site source inconnu : refusé aussi.
        let mut unknown = json!({ "sites": [{ "id": "y", "baseUrl": "https://acme.atlassian.net", "tokenFrom": "z",
            "auth": { "type": "basic", "username": "a", "token": "" } }] });
        assert!(borrow_tokens(&mut unknown, "jira", Some(&jira), &secrets).is_err());
    }
}
