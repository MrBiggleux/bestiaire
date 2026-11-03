//! Détail d'un ticket : description entière en Markdown, commentaires par pages, transitions
//! possibles (avec leurs champs obligatoires), en deux requêtes parallèles.
//!
//! Jira Cloud passe par l'API REST v3 (description et commentaires en ADF), l'auto-hébergé
//! par la v2 (balisage wiki) ; les deux sont rendus en Markdown (`crate::markup`).

use futures_util::future::try_join;
use serde::Serialize;
use serde_json::Value;

use super::issue::{ISSUE_FIELDS, Person, Status, person, text};
use super::{Deployment, JiraConnector, JiraIssue, JiraSite, parse_key};
use crate::error::err;
use crate::markup::{adf_to_markdown, wiki_to_markdown};
use crate::{Error, ErrorCode, Result};

/// Commentaires par page, par défaut.
pub const COMMENTS_PAGE: u64 = 50;
/// Plafond d'une page de commentaires (celui de Jira).
pub const MAX_COMMENTS_PAGE: u64 = 100;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JiraComment {
    pub id: String,
    pub author: Option<Person>,
    /// Texte en Markdown.
    pub body: String,
    pub created: Option<String>,
    pub updated: Option<String>,
    /// Adresse du commentaire dans Jira (`…/browse/KEY?focusedCommentId=ID`).
    pub url: String,
}

/// Une page de commentaires, du plus ancien au plus récent (ou l'inverse sur demande).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CommentPage {
    pub comments: Vec<JiraComment>,
    pub start_at: u64,
    /// Commentaires du ticket en tout.
    pub total: u64,
    /// `startAt` de la page suivante, s'il en reste.
    pub next_start_at: Option<u64>,
}

/// Champ à remplir pour une transition : Jira refuse la transition sans lui (erreur
/// `invalidInput` de sujet `fields`). Il est signalé, jamais rempli par le kit (l'application
/// ouvre le ticket dans Jira).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TransitionField {
    /// Identifiant du champ (`resolution`, `customfield_10020`).
    pub id: String,
    pub name: String,
    /// Type du champ selon Jira (`resolution`, `array`, `user`…).
    pub kind: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JiraTransition {
    pub id: String,
    pub name: String,
    /// Statut d'arrivée.
    pub to: Option<Status>,
    /// La transition a un écran (champs proposés, obligatoires ou non).
    pub has_screen: bool,
    /// Champs obligatoires sans valeur par défaut.
    pub required_fields: Vec<TransitionField>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JiraIssueDetail {
    pub issue: JiraIssue,
    /// Description entière en Markdown.
    pub description: Option<String>,
    pub comments: CommentPage,
    /// Transitions possibles pour ce compte (vide en lecture anonyme).
    pub transitions: Vec<JiraTransition>,
}

/// Page de commentaires demandée.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommentQuery {
    pub start_at: u64,
    pub limit: u64,
    /// Les plus récents d'abord.
    pub newest_first: bool,
}

impl Default for CommentQuery {
    fn default() -> Self {
        Self {
            start_at: 0,
            limit: COMMENTS_PAGE,
            newest_first: false,
        }
    }
}

impl CommentQuery {
    /// `commentsStartAt`, `commentsLimit`, `newestFirst` (ou `startAt`, `limit` pour l'action
    /// `comments`).
    pub(super) fn from_input(input: &Value, prefix: bool) -> CommentQuery {
        let (start, limit) = if prefix {
            ("commentsStartAt", "commentsLimit")
        } else {
            ("startAt", "limit")
        };
        CommentQuery {
            start_at: input[start].as_u64().unwrap_or(0),
            limit: input[limit]
                .as_u64()
                .unwrap_or(COMMENTS_PAGE)
                .clamp(1, MAX_COMMENTS_PAGE),
            newest_first: input["newestFirst"] == true,
        }
    }
}

/// Racine de l'API selon l'hébergement : v3 (ADF) sur Cloud, v2 (balisage wiki) sinon.
pub(super) fn api(site: &JiraSite) -> &'static str {
    match site.deployment {
        Deployment::Cloud => "/rest/api/3",
        Deployment::Server => "/rest/api/2",
    }
}

/// Texte riche de Jira en Markdown : ADF (objet) ou balisage wiki (chaîne).
pub fn rich_text_to_markdown(value: &Value) -> Option<String> {
    let markdown = match value {
        Value::String(wiki) => wiki_to_markdown(wiki),
        Value::Object(_) => adf_to_markdown(value),
        _ => return None,
    };
    (!markdown.trim().is_empty()).then_some(markdown)
}

impl JiraComment {
    pub fn from_json(json: &Value, site: &JiraSite, key: &str) -> Option<JiraComment> {
        let id = match &json["id"] {
            Value::String(id) => id.clone(),
            Value::Number(id) => id.to_string(),
            _ => return None,
        };
        Some(JiraComment {
            url: format!("{}/browse/{key}?focusedCommentId={id}", site.base_url),
            author: person(&json["author"]),
            body: rich_text_to_markdown(&json["body"]).unwrap_or_default(),
            created: text(&json["created"]),
            updated: text(&json["updated"]),
            id,
        })
    }
}

impl JiraTransition {
    pub fn from_json(json: &Value) -> Option<JiraTransition> {
        let id = match &json["id"] {
            Value::String(id) => id.clone(),
            Value::Number(id) => id.to_string(),
            _ => return None,
        };
        let mut required_fields: Vec<TransitionField> = json["fields"]
            .as_object()
            .into_iter()
            .flatten()
            .filter(|(_, field)| field["required"] == true && field["hasDefaultValue"] != true)
            .map(|(field_id, field)| TransitionField {
                id: field["key"].as_str().unwrap_or(field_id).to_owned(),
                name: text(&field["name"]).unwrap_or_else(|| field_id.clone()),
                kind: text(&field["schema"]["type"]),
            })
            .collect();
        required_fields.sort_by(|a, b| a.id.cmp(&b.id));
        Some(JiraTransition {
            name: text(&json["name"]).unwrap_or_else(|| id.clone()),
            to: text(&json["to"]["name"]).map(|name| Status {
                name,
                category: text(&json["to"]["statusCategory"]["key"]).unwrap_or_else(|| "new".into()),
            }),
            has_screen: json["hasScreen"] == true,
            required_fields,
            id,
        })
    }
}

/// Transitions d'une réponse (`/transitions` ou `expand=transitions`) ; celles que Jira Cloud
/// marque indisponibles (`isAvailable: false`) sont retirées.
pub(super) fn transitions_of(json: &Value) -> Vec<JiraTransition> {
    json["transitions"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|t| t["isAvailable"] != false)
        .filter_map(JiraTransition::from_json)
        .collect()
}

/// Clé reçue d'une action, normalisée.
pub(super) fn key_input(input: &Value) -> Result<String> {
    let raw = input["key"].as_str().ok_or_else(|| Error::invalid_input("key"))?;
    parse_key(raw).ok_or_else(|| Error::invalid_input("key").detail(raw))
}

/// 404 d'un ticket : introuvable ou invisible pour ce compte.
pub(super) fn not_found(key: &str) -> impl Fn(Error) -> Error + '_ {
    move |e| match e.code {
        ErrorCode::NotFound => err!(IssueNotFound, key).detail(e.detail.unwrap_or_default()),
        _ => e,
    }
}

impl JiraConnector {
    /// Ticket, description entière, première page de commentaires et transitions possibles :
    /// deux requêtes en parallèle (le ticket avec `expand=transitions`, les commentaires).
    pub async fn issue_detail(&self, key: &str, query: CommentQuery, site_id: Option<&str>) -> Result<JiraIssueDetail> {
        let site = self.site(site_id)?;
        let key = parse_key(key).ok_or_else(|| Error::invalid_input("key").detail(key))?;
        let path = format!("{}/issue/{key}", api(&site));
        let expand = if site.auth.is_anonymous() {
            ""
        } else {
            "transitions,transitions.fields"
        };
        let mut params = vec![("fields", ISSUE_FIELDS)];
        if !expand.is_empty() {
            params.push(("expand", expand));
        }
        let (json, comments) = try_join(
            async { self.get(&site, &path, &params).await.map_err(not_found(&key)) },
            self.comments_page(&site, &key, query),
        )
        .await?;
        let issue = JiraIssue::from_json(&json, &site).ok_or_else(|| err!(UnexpectedResponse, site.name.clone()))?;
        Ok(JiraIssueDetail {
            issue,
            description: rich_text_to_markdown(&json["fields"]["description"]),
            comments,
            transitions: transitions_of(&json),
        })
    }

    /// Une page de commentaires d'un ticket.
    pub async fn comments(&self, key: &str, query: CommentQuery, site_id: Option<&str>) -> Result<CommentPage> {
        let site = self.site(site_id)?;
        let key = parse_key(key).ok_or_else(|| Error::invalid_input("key").detail(key))?;
        self.comments_page(&site, &key, query).await
    }

    async fn comments_page(&self, site: &JiraSite, key: &str, query: CommentQuery) -> Result<CommentPage> {
        let path = format!("{}/issue/{key}/comment", api(site));
        let start = query.start_at.to_string();
        let limit = query.limit.clamp(1, MAX_COMMENTS_PAGE).to_string();
        let order = if query.newest_first { "-created" } else { "created" };
        let json = self
            .get(
                site,
                &path,
                &[
                    ("startAt", start.as_str()),
                    ("maxResults", limit.as_str()),
                    ("orderBy", order),
                ],
            )
            .await
            .map_err(not_found(key))?;
        let comments: Vec<JiraComment> = json["comments"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|c| JiraComment::from_json(c, site, key))
            .collect();
        let start_at = json["startAt"].as_u64().unwrap_or(query.start_at);
        let total = json["total"].as_u64().unwrap_or(start_at + comments.len() as u64);
        let end = start_at + comments.len() as u64;
        Ok(CommentPage {
            next_start_at: (end < total && !comments.is_empty()).then_some(end),
            start_at,
            total,
            comments,
        })
    }
}
