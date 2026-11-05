//! Connecteur Jira : tickets à partir de leur clé ou de leur adresse, recherches JQL, filtres,
//! tableaux, mentions et « mes tickets ouverts » ; détail d'un ticket (description et
//! commentaires en Markdown, transitions) et écritures demandées par l'utilisateur
//! (transition, commentaire, assignation : `workflow` ; création d'un ticket ou d'une
//! sous-tâche et temps passé : `create`).
//!
//! Fonctionne avec Jira Cloud (e-mail + jeton d'API) et Jira Server / Data Center
//! auto-hébergé (jeton d'accès personnel, identifiant + mot de passe, ou lecture anonyme).
//! L'API REST v2, commune aux deux, sert pour les tickets ; la recherche passe par
//! `/rest/api/3/search/jql` sur Cloud (l'ancienne recherche y est retirée) et
//! `/rest/api/2/search` en auto-hébergé ; un site déclaré auto-hébergé qui répond 410 à
//! l'ancienne recherche est traité comme Cloud ([`JiraConnector::search_page`]). Les tickets
//! d'un écran partent en une requête (`key in (…)`), jamais un par un. Le détail et les écritures passent par la v3 sur Cloud
//! (ADF) et la v2 en auto-hébergé (balisage wiki), convertis depuis et vers Markdown
//! ([`crate::markup`]).
//!
//! Repris d'Inkoi `crates/notylus-connectors/src/jira` (d5ddf2a) et de Gitsune, branche
//! `claude/jolly-turing-klsrc2` (2bfee43) `src-tauri/src/jira.rs` (« mes tickets ouverts »,
//! erreurs codées, hébergement explicite). Corriger ici, puis monter le sous-module.

mod board;
mod config;
mod create;
mod detail;
mod issue;
mod mentions;
mod refs;
mod search;
mod workflow;

use std::collections::{HashMap, HashSet};
use std::sync::RwLock;

use async_trait::async_trait;
use bestiaire_net::ClientConfig;
use bestiaire_net::reqwest::{Method, StatusCode, Url};
use serde_json::{Value, json};

pub use board::{BoardColumn, JiraBoard, JiraBoardInfo, Sprint};
pub use config::{JiraAuth, JiraConfig, JiraSite};
pub use create::{JiraIssueType, JiraProject, JiraWorklog, NewJiraIssue, is_jira_duration};
pub use detail::{
    COMMENTS_PAGE, CommentPage, CommentQuery, JiraAttachment, JiraComment, JiraIssueDetail, JiraIssueLink,
    JiraTransition, MAX_COMMENTS_PAGE, TransitionField, rich_text_to_markdown,
};
pub use issue::{JiraIssue, Named, Person, Status};
pub use refs::{key_from_url, parse_key};
pub use search::{IssueList, JiraFilter};
pub use workflow::JiraUser;

use crate::atlassian::{Clients, Deployment, Reply, endpoint, http_error, url_belongs_to};
use crate::error::err;
use crate::{ActionSpec, Connector, ConnectorManifest, Error, ErrorCode, Permission, Result};
use search::Paging;

const MAX_RESULTS: u64 = 20;
/// Clés par requête groupée : bien au-delà des tickets d'une page, sous la limite de Jira Cloud.
const BATCH_SIZE: usize = 100;
/// « Mes tickets ouverts » : assignés à l'utilisateur, pas terminés, les plus récents d'abord.
pub const MY_ISSUES_JQL: &str = "assignee = currentUser() AND statusCategory != Done ORDER BY updated DESC";
/// Tickets de « Mes tickets ouverts » au plus, par défaut.
const MY_ISSUES: usize = 50;

pub struct JiraConnector {
    manifest: ConnectorManifest,
    clients: Clients,
    config: RwLock<JiraConfig>,
    /// Utilisateur connecté de chaque site (mentions), lu une fois.
    me: RwLock<HashMap<String, mentions::Me>>,
    /// Sites déclarés auto-hébergés dont l'ancienne recherche a répondu 410 : Jira Cloud en
    /// réalité, cherchés par l'API de Cloud ([`Self::search_page`]).
    cloud_detected: RwLock<HashSet<String>>,
}

impl JiraConnector {
    /// `client` : réglages du client HTTP de l'application (user agent, délais).
    pub fn new(client: ClientConfig) -> Self {
        let site_id = json!({ "type": "string", "description": "Identifiant du site ; le premier site par défaut" });
        Self {
            manifest: ConnectorManifest {
                id: "jira".into(),
                name: "Jira".into(),
                version: env!("CARGO_PKG_VERSION").into(),
                description: "Affiche les tickets Jira (Cloud ou auto-hébergé) à partir de leur clé ou de leur adresse"
                    .into(),
                permissions: vec![Permission::Network {
                    hosts: vec!["*".into()],
                }],
                actions: vec![
                    ActionSpec::new(
                        "get_issue",
                        "Ticket",
                        "Détails d'un ticket à partir de sa clé (PROJ-123)",
                        json!({ "type": "object", "required": ["key"], "properties": { "key": { "type": "string" }, "siteId": site_id } }),
                    ),
                    ActionSpec::new(
                        "get_issues",
                        "Tickets",
                        "Détails de plusieurs tickets d'un même site en une requête JQL (`key in (…)`) ; les tickets introuvables sont omis",
                        json!({ "type": "object", "required": ["keys"], "properties": { "keys": { "type": "array", "items": { "type": "string" } }, "siteId": site_id } }),
                    ),
                    ActionSpec::new(
                        "resolve",
                        "Référence",
                        "Détails d'un ticket à partir d'une clé ou d'une adresse Jira",
                        json!({ "type": "object", "required": ["reference"], "properties": { "reference": { "type": "string" }, "siteId": site_id } }),
                    ),
                    ActionSpec::new(
                        "search",
                        "Recherche",
                        "Tickets correspondant à un texte ou une clé ; récents si le texte est vide",
                        json!({ "type": "object", "properties": { "query": { "type": "string" }, "siteId": site_id, "limit": { "type": "integer", "maximum": MAX_RESULTS } } }),
                    ),
                    ActionSpec::new(
                        "query",
                        "Liste",
                        "Tickets d'une requête JQL ou d'un filtre enregistré, par pages de 100",
                        json!({ "type": "object", "properties": { "jql": { "type": "string" }, "filterId": { "type": "string" }, "siteId": site_id, "limit": { "type": "integer", "maximum": search::MAX_ISSUES } } }),
                    ),
                    ActionSpec::new(
                        "my_issues",
                        "Mes tickets ouverts",
                        "Tickets assignés à l'utilisateur et pas encore terminés, les plus récents d'abord ; vide en lecture anonyme",
                        json!({ "type": "object", "properties": { "siteId": site_id, "limit": { "type": "integer", "maximum": search::MAX_ISSUES } } }),
                    ),
                    ActionSpec::new(
                        "filters",
                        "Filtres",
                        "Filtres favoris et enregistrés visibles par ce compte",
                        json!({ "type": "object", "properties": { "siteId": site_id } }),
                    ),
                    ActionSpec::new(
                        "boards",
                        "Tableaux",
                        "Tableaux Scrum et Kanban d'un projet",
                        json!({ "type": "object", "properties": { "project": { "type": "string" }, "siteId": site_id } }),
                    ),
                    ActionSpec::new(
                        "board",
                        "Tableau",
                        "Colonnes et tickets d'un tableau (sprint actif pour Scrum)",
                        json!({ "type": "object", "required": ["boardId"], "properties": { "boardId": { "type": "integer" }, "siteId": site_id } }),
                    ),
                    ActionSpec::new(
                        "mentions",
                        "Mentions",
                        "Tickets en cours où l'utilisateur est mentionné (description ou commentaires)",
                        json!({ "type": "object", "properties": { "siteId": site_id } }),
                    ),
                    ActionSpec::new(
                        "issue_detail",
                        "Détail d'un ticket",
                        "Ticket, description entière en Markdown, première page de commentaires (Markdown) et transitions possibles avec leurs champs obligatoires",
                        json!({ "type": "object", "required": ["key"], "properties": { "key": { "type": "string" }, "siteId": site_id, "commentsStartAt": { "type": "integer" }, "commentsLimit": { "type": "integer", "maximum": MAX_COMMENTS_PAGE }, "newestFirst": { "type": "boolean" } } }),
                    ),
                    ActionSpec::new(
                        "comments",
                        "Commentaires",
                        "Une page de commentaires d'un ticket, en Markdown (`nextStartAt` pour la suivante)",
                        json!({ "type": "object", "required": ["key"], "properties": { "key": { "type": "string" }, "siteId": site_id, "startAt": { "type": "integer" }, "limit": { "type": "integer", "maximum": MAX_COMMENTS_PAGE }, "newestFirst": { "type": "boolean" } } }),
                    ),
                    ActionSpec::new(
                        "transitions",
                        "Transitions",
                        "Transitions possibles d'un ticket, avec les champs obligatoires de leur écran (signalés, jamais remplis)",
                        json!({ "type": "object", "required": ["key"], "properties": { "key": { "type": "string" }, "siteId": site_id } }),
                    ),
                    ActionSpec::new(
                        "transition",
                        "Changer le statut",
                        "Fait passer un ticket par une transition (écriture dans Jira) ; `invalidInput` de sujet `fields` si son écran exige des champs, `transitionId` si elle n'est plus possible",
                        json!({ "type": "object", "required": ["key", "transitionId"], "properties": { "key": { "type": "string" }, "transitionId": { "type": "string" }, "siteId": site_id } }),
                    ),
                    ActionSpec::new(
                        "comment",
                        "Commenter",
                        "Ajoute un commentaire écrit en Markdown (ADF sur Cloud, balisage wiki en auto-hébergé ; écriture dans Jira)",
                        json!({ "type": "object", "required": ["key", "body"], "properties": { "key": { "type": "string" }, "body": { "type": "string", "description": "Markdown" }, "siteId": site_id } }),
                    ),
                    ActionSpec::new(
                        "assignable_users",
                        "Personnes assignables",
                        "Personnes à qui le ticket peut être assigné, dont le nom contient le texte",
                        json!({ "type": "object", "required": ["key"], "properties": { "key": { "type": "string" }, "query": { "type": "string" }, "limit": { "type": "integer", "maximum": 100 }, "siteId": site_id } }),
                    ),
                    ActionSpec::new(
                        "assign",
                        "Assigner",
                        "Assigne le ticket (`accountId` d'`assignable_users`, `null` : personne ; écriture dans Jira)",
                        json!({ "type": "object", "required": ["key", "accountId"], "properties": { "key": { "type": "string" }, "accountId": { "type": ["string", "null"] }, "siteId": site_id } }),
                    ),
                    ActionSpec::new(
                        "projects",
                        "Projets",
                        "Projets visibles par ce compte (identifiant, clé, nom), triés par clé",
                        json!({ "type": "object", "properties": { "siteId": site_id } }),
                    ),
                    ActionSpec::new(
                        "issue_types",
                        "Types de tickets",
                        "Types de tickets d'un projet ; `subtask` pour les sous-tâches",
                        json!({ "type": "object", "required": ["project"], "properties": { "project": { "type": "string" }, "siteId": site_id } }),
                    ),
                    ActionSpec::new(
                        "create_issue",
                        "Créer un ticket",
                        "Crée un ticket, ou une sous-tâche de `parent` (écriture dans Jira) ; description en Markdown ; rend le ticket créé ; `invalidInput` de sujet `fields` si l'écran de création exige d'autres champs",
                        json!({ "type": "object", "required": ["project", "issueTypeId", "summary"], "properties": { "project": { "type": "string" }, "issueTypeId": { "type": "string" }, "summary": { "type": "string" }, "description": { "type": "string", "description": "Markdown" }, "parent": { "type": "string" }, "labels": { "type": "array", "items": { "type": "string" } }, "siteId": site_id } }),
                    ),
                    ActionSpec::new(
                        "log_work",
                        "Enregistrer du temps",
                        "Ajoute du temps passé sur un ticket (`timeSpent` au format de Jira, `1h 30m`, ou `timeSpentSeconds`), avec un commentaire en Markdown (écriture dans Jira)",
                        json!({ "type": "object", "required": ["key"], "properties": { "key": { "type": "string" }, "timeSpent": { "type": "string" }, "timeSpentSeconds": { "type": "integer", "minimum": 60 }, "comment": { "type": "string", "description": "Markdown" }, "started": { "type": "string", "description": "2026-11-03T09:30:00.000+0000" }, "siteId": site_id } }),
                    ),
                    ActionSpec::new(
                        "test",
                        "Tester la connexion",
                        "Vérifie l'adresse et les identifiants d'un site",
                        json!({ "type": "object", "properties": { "siteId": site_id } }),
                    ),
                ],
                credentials_from: None,
            },
            clients: Clients::new(client),
            config: RwLock::new(JiraConfig::default()),
            me: RwLock::default(),
            cloud_detected: RwLock::default(),
        }
    }

    pub fn sites(&self) -> Vec<JiraSite> {
        self.config.read().map(|c| c.sites.clone()).unwrap_or_default()
    }

    /// Site demandé, ou le premier configuré.
    fn site(&self, id: Option<&str>) -> Result<JiraSite> {
        let sites = self.sites();
        let site = match id {
            Some(id) => sites.iter().find(|s| s.id == id),
            None => sites.first(),
        };
        site.cloned().ok_or_else(|| match id {
            Some(id) if !sites.is_empty() => err!(UnknownSite, id),
            _ => err!(NoSite, "jira"),
        })
    }

    /// Requête GET : renvoie le statut et le corps, et n'échoue que si Jira est injoignable.
    async fn send(&self, site: &JiraSite, path: &str, query: &[(&str, &str)]) -> Result<Reply> {
        let url = endpoint(&site.base_url, path, query)?;
        self.clients.send(Method::GET, site, url, &[]).await
    }

    async fn get(&self, site: &JiraSite, path: &str, query: &[(&str, &str)]) -> Result<Value> {
        let reply = self.send(site, path, query).await?;
        if reply.is_success() {
            return Ok(reply.body);
        }
        Err(http_error(site, &reply))
    }

    pub async fn issue(&self, site: &JiraSite, key: &str) -> Result<JiraIssue> {
        let path = format!("/rest/api/2/issue/{key}");
        let json = self
            .get(site, &path, &[("fields", issue::ISSUE_FIELDS)])
            .await
            .map_err(|e| match e.code {
                ErrorCode::NotFound => err!(IssueNotFound, key).detail(e.detail.unwrap_or_default()),
                _ => e,
            })?;
        JiraIssue::from_json(&json, site).ok_or_else(|| err!(UnexpectedResponse, site.name.clone()))
    }

    /// Clé (`PROJ-123`) ou adresse d'un ticket. Une adresse choisit d'elle-même son site.
    pub async fn resolve(&self, reference: &str, site_id: Option<&str>) -> Result<JiraIssue> {
        let reference = reference.trim();
        if let Ok(url) = Url::parse(reference) {
            let key = key_from_url(&url).ok_or_else(|| err!(UnrecognizedUrl, reference))?;
            let site = self
                .sites()
                .into_iter()
                .find(|s| url_belongs_to(&url, &s.base_url))
                .ok_or_else(|| err!(SiteNotConfigured, url.host_str().unwrap_or_default()))?;
            return self.issue(&site, &key).await;
        }
        let key = parse_key(reference).ok_or_else(|| err!(InvalidReference, reference))?;
        self.issue(&self.site(site_id)?, &key).await
    }

    /// Tickets d'un même site en une requête JQL par lot de [`BATCH_SIZE`] clés, dans l'ordre
    /// des clés demandées. Les tickets supprimés ou invisibles pour ce compte sont omis.
    pub async fn issues(&self, requested: &[String], site_id: Option<&str>) -> Result<Vec<JiraIssue>> {
        let site = self.site(site_id)?;
        let mut keys: Vec<String> = Vec::with_capacity(requested.len());
        for key in requested.iter().filter_map(|k| parse_key(k)) {
            if !keys.contains(&key) {
                keys.push(key);
            }
        }
        let mut found = Vec::with_capacity(requested.len());
        for chunk in keys.chunks(BATCH_SIZE) {
            found.extend(self.issues_batch(&site, chunk).await?);
        }
        found.sort_by_key(|issue: &JiraIssue| keys.iter().position(|k| *k == issue.key));
        Ok(found)
    }

    async fn issues_batch(&self, site: &JiraSite, keys: &[String]) -> Result<Vec<JiraIssue>> {
        let mut keys = keys.to_vec();
        // Jira Cloud refuse toute la requête si une clé n'existe pas (ou est invisible) : les clés
        // citées dans l'erreur sont retirées et la requête relancée une fois.
        let mut attempt = 0;
        loop {
            if keys.is_empty() {
                return Ok(Vec::new());
            }
            let jql = format!("key in ({}) ORDER BY key", keys.join(", "));
            // Auto-hébergé : une clé inconnue devient un simple avertissement (`lenient`).
            let (reply, _) = self
                .search_page(site, &jql, issue::ISSUE_FIELDS, keys.len(), Paging::default(), true)
                .await?;
            if reply.is_success() {
                return Ok(issues_of(&reply.body, site));
            }
            if reply.status == StatusCode::BAD_REQUEST && attempt == 0 {
                let missing = missing_keys(&reply.body);
                if !missing.is_empty() {
                    keys.retain(|k| !missing.contains(k));
                    attempt += 1;
                    continue;
                }
            }
            return Err(http_error(site, &reply));
        }
    }

    pub async fn search(&self, query: &str, site_id: Option<&str>, limit: u64) -> Result<Vec<JiraIssue>> {
        let site = self.site(site_id)?;
        let query = query.trim();
        if let Some(key) = parse_key(query) {
            // Une clé exacte : pas besoin de JQL (et pas d'erreur si elle n'existe pas).
            return Ok(self.issue(&site, &key).await.map(|i| vec![i]).unwrap_or_default());
        }
        let jql = search_jql(query, &site);
        let limit = limit.clamp(1, MAX_RESULTS) as usize;
        let (reply, _) = self
            .search_page(&site, &jql, issue::SEARCH_FIELDS, limit, Paging::default(), false)
            .await?;
        if !reply.is_success() {
            return Err(http_error(&site, &reply));
        }
        Ok(issues_of(&reply.body, &site))
    }

    /// Tickets assignés à l'utilisateur et pas encore terminés, du plus récemment modifié au
    /// plus ancien. Vide en lecture anonyme : aucun compte à qui assigner.
    pub async fn my_issues(&self, site_id: Option<&str>, limit: usize) -> Result<IssueList> {
        let site = self.site(site_id)?;
        if site.auth.is_anonymous() {
            return Ok(IssueList {
                issues: Vec::new(),
                truncated: false,
            });
        }
        let (raw, truncated) = self.search_raw(&site, MY_ISSUES_JQL, issue::LIST_FIELDS, limit).await?;
        Ok(IssueList {
            issues: raw.iter().filter_map(|i| JiraIssue::from_json(i, &site)).collect(),
            truncated,
        })
    }

    /// Vérifie l'adresse puis, s'il y en a, les identifiants.
    pub async fn test(&self, site_id: Option<&str>) -> Result<Value> {
        let site = self.site(site_id)?;
        let info = self.get(&site, "/rest/api/2/serverInfo", &[]).await?;
        let user = if site.auth.is_anonymous() {
            None
        } else {
            let me = self.get(&site, "/rest/api/2/myself", &[]).await?;
            me["displayName"].as_str().map(str::to_owned)
        };
        Ok(json!({
            "serverTitle": info["serverTitle"],
            "version": info["version"],
            "deploymentType": info["deploymentType"],
            "user": user,
        }))
    }
}

/// Tickets d'une réponse de recherche.
fn issues_of(json: &Value, site: &JiraSite) -> Vec<JiraIssue> {
    json["issues"]
        .as_array()
        .map(|issues| issues.iter().filter_map(|i| JiraIssue::from_json(i, site)).collect())
        .unwrap_or_default()
}

/// Clés citées dans les erreurs JQL de Jira : « An issue with key 'PAY-404' does not exist for
/// field 'key'. », ou « La valeur 'PAY-404' n'existe pas pour le champ 'key'. » selon la langue.
fn missing_keys(body: &Value) -> Vec<String> {
    body["errorMessages"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .flat_map(|message| message.split(['\'', '"', '«', '»', ' ']).filter_map(parse_key))
        .collect()
}

/// JQL d'une recherche libre, bornée comme l'exige Jira Cloud.
fn search_jql(query: &str, site: &JiraSite) -> String {
    let project = site
        .default_project
        .as_ref()
        .map(|p| format!("project = \"{p}\" AND "))
        .unwrap_or_default();
    if query.is_empty() {
        return if site.auth.is_anonymous() {
            format!("{project}updated >= -30d ORDER BY updated DESC")
        } else {
            // Les derniers tickets consultés, comme le menu « Récents » de Jira.
            format!("{project}issue in issueHistory() ORDER BY lastViewed DESC")
        };
    }
    let escaped = query.replace('\\', "\\\\").replace('"', "\\\"");
    format!("{project}text ~ \"{escaped}\" ORDER BY updated DESC")
}

#[async_trait]
impl Connector for JiraConnector {
    fn manifest(&self) -> &ConnectorManifest {
        &self.manifest
    }

    fn config(&self) -> Option<Value> {
        Some(self.config.read().map(|c| c.redacted()).unwrap_or_default())
    }

    fn configure(&self, input: Value) -> Result<Value> {
        let mut current = self.config.write().unwrap_or_else(|poisoned| poisoned.into_inner());
        let next = JiraConfig::from_input(input, &current)?;
        let stored = serde_json::to_value(&next).map_err(|e| Error::invalid_input("sites").detail(e))?;
        // Un site dont l'adresse change est à redécouvrir ([`Self::search_page`]).
        if let Ok(mut ids) = self.cloud_detected.write() {
            ids.retain(|id| {
                let old = current.sites.iter().find(|s| s.id == *id);
                let new = next.sites.iter().find(|s| s.id == *id);
                matches!((old, new), (Some(old), Some(new)) if old.base_url == new.base_url)
            });
        }
        *current = next;
        Ok(stored)
    }

    async fn invoke(&self, action: &str, input: Value) -> Result<Value> {
        let site_id = input["siteId"].as_str().filter(|s| !s.is_empty());
        let string = |name: &str| {
            input[name]
                .as_str()
                .map(str::to_owned)
                .ok_or_else(|| Error::invalid_input(name))
        };
        let value = match action {
            "get_issue" => {
                let raw = string("key")?;
                let key = parse_key(&raw).ok_or_else(|| Error::invalid_input("key").detail(&raw))?;
                json!(self.issue(&self.site(site_id)?, &key).await?)
            }
            "get_issues" => {
                let keys: Vec<String> = input["keys"]
                    .as_array()
                    .ok_or_else(|| Error::invalid_input("keys"))?
                    .iter()
                    .filter_map(|k| k.as_str().map(str::to_owned))
                    .collect();
                json!(self.issues(&keys, site_id).await?)
            }
            "resolve" => json!(self.resolve(&string("reference")?, site_id).await?),
            "search" => {
                let query = input["query"].as_str().unwrap_or_default();
                let limit = input["limit"].as_u64().unwrap_or(8);
                json!(self.search(query, site_id, limit).await?)
            }
            "query" => {
                let limit = input["limit"].as_u64().unwrap_or(500) as usize;
                json!(
                    self.query(input["jql"].as_str(), input["filterId"].as_str(), site_id, limit)
                        .await?
                )
            }
            "my_issues" => {
                let limit = input["limit"].as_u64().map_or(MY_ISSUES, |l| l as usize);
                json!(self.my_issues(site_id, limit).await?)
            }
            "filters" => json!(self.filters(site_id).await?),
            "boards" => json!(self.boards(input["project"].as_str(), site_id).await?),
            "board" => {
                let id = input["boardId"]
                    .as_u64()
                    .ok_or_else(|| Error::invalid_input("boardId"))?;
                json!(self.board(id, site_id).await?)
            }
            "mentions" => json!(self.mentioned(site_id).await?),
            "issue_detail" => {
                let key = detail::key_input(&input)?;
                let query = CommentQuery::from_input(&input, true);
                json!(self.issue_detail(&key, query, site_id).await?)
            }
            "comments" => {
                let key = detail::key_input(&input)?;
                json!(
                    self.comments(&key, CommentQuery::from_input(&input, false), site_id)
                        .await?
                )
            }
            "transitions" => json!(self.transitions(&detail::key_input(&input)?, site_id).await?),
            "transition" => {
                let key = detail::key_input(&input)?;
                let id = match &input["transitionId"] {
                    Value::String(id) => id.clone(),
                    Value::Number(id) => id.to_string(),
                    _ => return Err(Error::invalid_input("transitionId")),
                };
                self.transition(&key, &id, site_id).await?;
                Value::Null
            }
            "comment" => {
                let key = detail::key_input(&input)?;
                json!(self.comment(&key, &string("body")?, site_id).await?)
            }
            "assignable_users" => {
                let key = detail::key_input(&input)?;
                let query = input["query"].as_str().unwrap_or_default();
                let limit = input["limit"].as_u64().unwrap_or(workflow::USERS);
                json!(self.assignable_users(&key, query, limit, site_id).await?)
            }
            "assign" => {
                let key = detail::key_input(&input)?;
                // Absent n'est pas `null` : retirer l'assignation se demande explicitement.
                let account = match input.get("accountId") {
                    Some(Value::String(id)) => Some(id.as_str()),
                    Some(Value::Null) => None,
                    _ => return Err(Error::invalid_input("accountId")),
                };
                self.assign(&key, account, site_id).await?;
                Value::Null
            }
            "projects" => json!(self.projects(site_id).await?),
            "issue_types" => json!(self.issue_types(&string("project")?, site_id).await?),
            "create_issue" => json!(self.create_issue(&create::new_issue_input(&input)?, site_id).await?),
            "log_work" => {
                let key = detail::key_input(&input)?;
                let spent = match &input["timeSpentSeconds"] {
                    Value::Null => input["timeSpent"].clone(),
                    seconds => seconds.clone(),
                };
                json!(
                    self.log_work(
                        &key,
                        &spent,
                        input["comment"].as_str(),
                        input["started"].as_str(),
                        site_id
                    )
                    .await?
                )
            }
            "test" => self.test(site_id).await?,
            other => return Err(err!(UnknownAction, other)),
        };
        Ok(value)
    }
}

#[cfg(test)]
mod create_tests;
#[cfg(test)]
mod detail_tests;
#[cfg(test)]
pub(crate) mod tests;
