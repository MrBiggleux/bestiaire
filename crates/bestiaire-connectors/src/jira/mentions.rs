//! Tickets en cours où l'utilisateur est mentionné.
//!
//! JQL n'a pas d'opérateur « mentionné » : `comment ~ currentUser()` est refusé (une recherche
//! de texte n'accepte pas de fonction) et l'index de texte ne garde pas l'identifiant d'une
//! mention. La recherche se fait donc en deux temps, en une seule requête :
//! 1. candidats par JQL : tickets « En cours » mis à jour depuis 30 jours, que l'utilisateur
//!    observe ou dont le texte contient son nom affiché (une mention s'affiche « @Nom ») ;
//! 2. vérification ici, dans la description et les commentaires renvoyés par la recherche :
//!    nœud `mention` de l'ADF (Cloud, identifiant de compte) ou balise `[~nom]` du
//!    balisage wiki (auto-hébergé, ou `[~accountid:…]`).
//!
//! Limite : une mention sur un ticket que l'utilisateur n'observe pas, et dont l'index de
//! texte ne contient pas son nom, n'est pas trouvée.

use serde_json::Value;

use super::{JiraConnector, JiraIssue, JiraSite};
use crate::Result;
use crate::error::err;

/// Candidats examinés par interrogation.
const MAX_CANDIDATES: usize = 100;
const MENTION_FIELDS: &str =
    "summary,status,issuetype,priority,assignee,updated,duedate,labels,project,description,comment";

/// Identité de l'utilisateur connecté, lue une fois par site (`/myself`).
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Me {
    /// Identifiants qu'une mention peut porter : `accountId` (Cloud), `name` et `key` (auto-hébergé).
    ids: Vec<String>,
    display_name: Option<String>,
}

impl Me {
    pub(super) fn from_json(json: &Value) -> Me {
        let ids = ["accountId", "name", "key"]
            .iter()
            .filter_map(|field| json[field].as_str())
            .filter(|id| !id.is_empty())
            .map(str::to_owned)
            .fold(Vec::new(), |mut ids, id| {
                if !ids.contains(&id) {
                    ids.push(id);
                }
                ids
            });
        Me {
            ids,
            display_name: json["displayName"].as_str().map(str::to_owned),
        }
    }
}

/// JQL des candidats : en cours, récents, suivis par l'utilisateur ou contenant son nom.
fn candidates_jql(me: &Me) -> String {
    let named = me
        .display_name
        .as_deref()
        .filter(|name| !name.trim().is_empty())
        .map(|name| {
            let escaped = name.replace('\\', "\\\\").replace('"', "\\\"");
            format!(" OR text ~ \"\\\"{escaped}\\\"\"")
        })
        .unwrap_or_default();
    format!(
        "statusCategory = \"In Progress\" AND updated >= -30d AND (watcher = currentUser(){named}) ORDER BY updated DESC"
    )
}

/// Le contenu (ADF, balisage wiki ou chaîne) mentionne-t-il l'un de ces identifiants ?
pub(super) fn mentions(value: &Value, ids: &[String]) -> bool {
    match value {
        Value::Object(object) => {
            let is_mention = object.get("type").and_then(Value::as_str) == Some("mention")
                && object
                    .get("attrs")
                    .and_then(|attrs| attrs["id"].as_str())
                    .is_some_and(|id| ids.iter().any(|me| me == id));
            is_mention || object.values().any(|v| mentions(v, ids))
        }
        Value::Array(items) => items.iter().any(|v| mentions(v, ids)),
        Value::String(text) => ids
            .iter()
            .any(|id| text.contains(&format!("[~{id}]")) || text.contains(&format!("[~accountid:{id}]"))),
        _ => false,
    }
}

impl JiraConnector {
    /// Identité de l'utilisateur du site, gardée en mémoire après la première lecture.
    async fn me(&self, site: &JiraSite) -> Result<Me> {
        if let Some(me) = self.me.read().ok().and_then(|cache| cache.get(&site.id).cloned()) {
            return Ok(me);
        }
        let me = Me::from_json(&self.get(site, "/rest/api/2/myself", &[]).await?);
        if let Ok(mut cache) = self.me.write() {
            cache.insert(site.id.clone(), me.clone());
        }
        Ok(me)
    }

    /// Tickets « En cours » dont la description ou un commentaire mentionne l'utilisateur.
    /// Lecture seule : rien n'est écrit dans Jira.
    pub async fn mentioned(&self, site_id: Option<&str>) -> Result<Vec<JiraIssue>> {
        let site = self.site(site_id)?;
        if site.auth.is_anonymous() {
            return Err(err!(AccountRequired, "jira"));
        }
        let me = self.me(&site).await?;
        if me.ids.is_empty() {
            return Err(err!(UnexpectedResponse, site.name.clone()).detail("myself"));
        }
        let jql = candidates_jql(&me);
        let (raw, _) = self.search_raw(&site, &jql, MENTION_FIELDS, MAX_CANDIDATES).await?;
        Ok(raw
            .iter()
            .filter(|json| {
                let fields = &json["fields"];
                mentions(&fields["description"], &me.ids) || mentions(&fields["comment"], &me.ids)
            })
            .filter_map(|json| JiraIssue::from_json(json, &site))
            // L'API v3 renvoie la description en ADF : le résumé suffit à la tâche.
            .map(|issue| JiraIssue {
                description: None,
                ..issue
            })
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn mentions_in_adf_and_wiki_markup() {
        let ids = vec!["5b10ac8d".to_string()];
        let adf = json!({ "type": "doc", "content": [{ "type": "paragraph", "content": [
            { "type": "text", "text": "Peux-tu regarder " },
            { "type": "mention", "attrs": { "id": "5b10ac8d", "text": "@Camille" } }
        ] }] });
        assert!(mentions(&adf, &ids));
        assert!(!mentions(&adf, &["autre".to_string()]));
        assert!(mentions(
            &json!({ "comments": [{ "body": "Merci [~accountid:5b10ac8d] !" }] }),
            &ids
        ));
        let server = vec!["cmartin".to_string()];
        assert!(mentions(&json!("Voir avec [~cmartin]"), &server));
        // Le nom seul, sans balise de mention, ne suffit pas.
        assert!(!mentions(&json!("cmartin a dit"), &server));
    }

    #[test]
    fn candidates_are_in_progress_and_watched_or_named() {
        let me = Me::from_json(&json!({ "accountId": "5b10", "displayName": "Camille \"Cam\" Martin" }));
        assert_eq!(me.ids, vec!["5b10"]);
        let jql = candidates_jql(&me);
        assert!(jql.starts_with("statusCategory = \"In Progress\""), "{jql}");
        assert!(jql.contains("watcher = currentUser()"), "{jql}");
        assert!(jql.contains(r#"text ~ "\"Camille \"Cam\" Martin\"""#), "{jql}");
        let server = Me::from_json(&json!({ "name": "cmartin", "key": "JIRAUSER1" }));
        assert_eq!(server.ids, vec!["cmartin", "JIRAUSER1"]);
        assert!(!candidates_jql(&server).contains("text ~"));
    }
}
