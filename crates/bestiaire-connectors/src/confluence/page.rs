//! Page Confluence simplifiée, identique pour Cloud (`/wiki/rest/api/search`) et auto-hébergé
//! (`/rest/api/content/search`).

use serde::Serialize;
use serde_json::Value;

use super::config::ConfluenceSite;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Space {
    pub key: String,
    pub name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfluencePage {
    pub id: String,
    pub site_id: String,
    pub site_name: String,
    /// Adresse de la page dans Confluence.
    pub url: String,
    pub title: String,
    /// `page` ou `blogpost`.
    pub kind: String,
    pub space: Option<Space>,
    /// Auteur de la dernière modification (nom affiché).
    pub author: Option<String>,
    /// Date de la dernière modification (ISO 8601).
    pub modified: Option<String>,
    /// Numéro de la dernière version.
    pub version: Option<u64>,
    /// Extrait du texte où la recherche a trouvé le texte demandé (recherche sur Cloud).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub excerpt: Option<String>,
    /// Dernière modification faite par l'utilisateur connecté (action `changes` seulement).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub by_me: Option<bool>,
    /// Identifiants de l'auteur de la dernière modification (`accountId` sur Cloud,
    /// `userKey` et `username` en auto-hébergé), pour reconnaître l'utilisateur lui-même.
    #[serde(skip)]
    pub author_ids: Vec<String>,
}

fn text(value: &Value) -> Option<String> {
    value
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

/// Identifiants d'un utilisateur Confluence : `accountId` (Cloud), `userKey` et `username`
/// (auto-hébergé).
pub fn user_ids(user: &Value) -> Vec<String> {
    ["accountId", "userKey", "username"]
        .iter()
        .filter_map(|field| text(&user[*field]))
        .collect()
}

impl ConfluencePage {
    /// Résultat de recherche (Cloud : `{ content, url, lastModified, resultGlobalContainer }`)
    /// ou contenu seul (auto-hébergé). Les pièces jointes et commentaires sont ignorés.
    pub fn from_json(item: &Value, site: &ConfluenceSite) -> Option<ConfluencePage> {
        let content = if item["content"].is_object() {
            &item["content"]
        } else {
            item
        };
        let id = match &content["id"] {
            Value::String(id) => id.clone(),
            Value::Number(id) => id.to_string(),
            _ => return None,
        };
        let kind = text(&content["type"]).unwrap_or_else(|| "page".into());
        if !matches!(kind.as_str(), "page" | "blogpost") {
            return None;
        }
        // Lien web relatif à la racine du site ; il n'est jamais pris tel quel d'ailleurs.
        let url = text(&content["_links"]["webui"])
            .or_else(|| text(&item["url"]))
            .filter(|path| path.starts_with('/'))
            .map(|path| format!("{}{path}", site.web_base()))
            .unwrap_or_else(|| format!("{}/pages/viewpage.action?pageId={id}", site.web_base()));
        let space = text(&content["space"]["key"]).map(|key| Space {
            key,
            name: text(&content["space"]["name"]),
        });
        let space = space.or_else(|| {
            text(&item["resultGlobalContainer"]["title"]).map(|name| Space {
                key: String::new(),
                name: Some(name),
            })
        });
        let version = &content["version"];
        let last = &content["history"]["lastUpdated"];
        Some(ConfluencePage {
            title: text(&content["title"])
                .or_else(|| text(&item["title"]))
                .unwrap_or_default(),
            id,
            site_id: site.id.clone(),
            site_name: site.name.clone(),
            url,
            kind,
            space,
            author: text(&version["by"]["displayName"]).or_else(|| text(&last["by"]["displayName"])),
            modified: text(&version["when"])
                .or_else(|| text(&last["when"]))
                .or_else(|| text(&item["lastModified"])),
            version: version["number"].as_u64().or_else(|| last["number"].as_u64()),
            excerpt: text(&item["excerpt"])
                .map(|e| {
                    e.replace("@@@hl@@@", "")
                        .replace("@@@endhl@@@", "")
                        .split_whitespace()
                        .collect::<Vec<_>>()
                        .join(" ")
                })
                .filter(|e| !e.is_empty()),
            by_me: None,
            author_ids: user_ids(if version["by"].is_object() {
                &version["by"]
            } else {
                &last["by"]
            }),
        })
    }
}
