//! Écritures dans Jira, toujours demandées par l'utilisateur : transition, commentaire,
//! assignation ; et les données qui les préparent (transitions possibles, personnes
//! assignables).
//!
//! - Commentaire : saisi en Markdown, envoyé en ADF sur Cloud (API v3) et en balisage wiki en
//!   auto-hébergé (API v2) ; rendu en Markdown tel que Jira l'a enregistré.
//! - Transition : les champs obligatoires d'un écran de transition sont signalés
//!   ([`JiraTransition::required_fields`], erreur `invalidInput` de sujet `fields`), jamais
//!   remplis.
//! - Assignation : `accountId` sur Cloud, identifiant (`name`) en auto-hébergé ; `null` retire
//!   l'assignation.
//!
//! Un `POST` (commentaire, transition) part une seule fois ; un `PUT` (assignation) est repris
//! comme une lecture, sans effet de plus. En lecture anonyme : `accountRequired`.

use bestiaire_net::reqwest::{Method, StatusCode};
use serde::Serialize;
use serde_json::{Value, json};

use super::detail::{JiraComment, JiraTransition, api, not_found, transitions_of};
use super::issue::text;
use super::{Deployment, JiraConnector, JiraSite, parse_key};
use crate::atlassian::{Reply, endpoint, http_error};
use crate::error::err;
use crate::markup::{markdown_to_adf, markdown_to_wiki};
use crate::{Error, Result};

/// Personnes proposées par défaut, et au plus.
pub(super) const USERS: u64 = 20;
const MAX_USERS: u64 = 100;

/// Personne à qui un ticket peut être assigné.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JiraUser {
    /// Identifiant à rendre à `assign` : `accountId` sur Cloud, identifiant de connexion
    /// (`name`) en auto-hébergé.
    pub account_id: String,
    /// Nom affiché.
    pub name: String,
    pub avatar_url: Option<String>,
}

impl JiraUser {
    pub fn from_json(json: &Value) -> Option<JiraUser> {
        if json["active"] == false {
            return None;
        }
        let account_id = text(&json["accountId"]).or_else(|| text(&json["name"]))?;
        Some(JiraUser {
            name: text(&json["displayName"]).unwrap_or_else(|| account_id.clone()),
            avatar_url: text(&json["avatarUrls"]["48x48"]),
            account_id,
        })
    }
}

/// Transition plus possible depuis le statut du ticket (ou pour ce compte).
fn transition_unavailable(id: &str) -> Error {
    Error::invalid_input("transitionId").detail(id)
}

/// Champs obligatoires de l'écran d'une transition, jamais remplis par le kit.
fn fields_required(fields: &[&str]) -> Error {
    Error::invalid_input("fields").detail(fields.join(", "))
}

impl JiraConnector {
    pub(super) fn writable(&self, site_id: Option<&str>) -> Result<JiraSite> {
        let site = self.site(site_id)?;
        if site.auth.is_anonymous() {
            return Err(err!(AccountRequired, "jira"));
        }
        Ok(site)
    }

    pub(super) fn key(&self, key: &str) -> Result<String> {
        parse_key(key).ok_or_else(|| Error::invalid_input("key").detail(key))
    }

    /// Écriture JSON (protection XSRF de l'auto-hébergé levée, comme le fait le navigateur).
    pub(super) async fn write(&self, method: Method, site: &JiraSite, path: &str, body: &Value) -> Result<Reply> {
        let url = endpoint(&site.base_url, path, &[])?;
        self.clients
            .send_json(method, site, url, &[("X-Atlassian-Token", "no-check")], Some(body))
            .await
    }

    /// Transitions possibles d'un ticket pour ce compte, avec leurs champs obligatoires.
    pub async fn transitions(&self, key: &str, site_id: Option<&str>) -> Result<Vec<JiraTransition>> {
        let site = self.writable(site_id)?;
        let key = self.key(key)?;
        self.transitions_on(&site, &key).await
    }

    async fn transitions_on(&self, site: &JiraSite, key: &str) -> Result<Vec<JiraTransition>> {
        let path = format!("{}/issue/{key}/transitions", api(site));
        let json = self
            .get(site, &path, &[("expand", "transitions.fields")])
            .await
            .map_err(not_found(key))?;
        Ok(transitions_of(&json))
    }

    /// Fait passer un ticket par une transition. Refusée par Jira, la transition est
    /// expliquée par une seconde lecture : `invalidInput` de sujet `transitionId` (elle n'est
    /// plus possible ; détail : son identifiant) ou `fields` (champs obligatoires de son écran ;
    /// détail : leurs identifiants).
    pub async fn transition(&self, key: &str, transition_id: &str, site_id: Option<&str>) -> Result<()> {
        let site = self.writable(site_id)?;
        let key = self.key(key)?;
        let id = transition_id.trim();
        if id.is_empty() || !id.chars().all(|c| c.is_ascii_digit()) {
            return Err(Error::invalid_input("transitionId").detail(transition_id));
        }
        let path = format!("{}/issue/{key}/transitions", api(&site));
        let reply = self
            .write(Method::POST, &site, &path, &json!({ "transition": { "id": id } }))
            .await?;
        if reply.is_success() {
            return Ok(());
        }
        if reply.status == StatusCode::NOT_FOUND {
            return Err(err!(IssueNotFound, key));
        }
        if reply.status == StatusCode::BAD_REQUEST {
            let fields: Vec<&str> = reply.body["errors"]
                .as_object()
                .map(|errors| errors.keys().map(String::as_str).collect())
                .unwrap_or_default();
            match self.transitions_on(&site, &key).await {
                Ok(transitions) => match transitions.iter().find(|t| t.id == id) {
                    None => return Err(transition_unavailable(id)),
                    Some(t) if !t.required_fields.is_empty() || !fields.is_empty() => {
                        let names: Vec<&str> = if fields.is_empty() {
                            t.required_fields.iter().map(|f| f.id.as_str()).collect()
                        } else {
                            fields
                        };
                        return Err(fields_required(&names));
                    }
                    Some(_) => {}
                },
                Err(_) if !fields.is_empty() => {
                    return Err(fields_required(&fields));
                }
                Err(_) => {}
            }
        }
        Err(http_error(&site, &reply))
    }

    /// Ajoute un commentaire saisi en Markdown ; rend le commentaire enregistré.
    pub async fn comment(&self, key: &str, markdown: &str, site_id: Option<&str>) -> Result<JiraComment> {
        let site = self.writable(site_id)?;
        let key = self.key(key)?;
        if markdown.trim().is_empty() {
            return Err(Error::invalid_input("body"));
        }
        let body = match site.deployment {
            Deployment::Cloud => markdown_to_adf(markdown),
            Deployment::Server => Value::String(markdown_to_wiki(markdown)),
        };
        let path = format!("{}/issue/{key}/comment", api(&site));
        let reply = self.write(Method::POST, &site, &path, &json!({ "body": body })).await?;
        if reply.status == StatusCode::NOT_FOUND {
            return Err(err!(IssueNotFound, key));
        }
        if !reply.is_success() {
            return Err(http_error(&site, &reply));
        }
        JiraComment::from_json(&reply.body, &site, &key).ok_or_else(|| err!(UnexpectedResponse, site.name.clone()))
    }

    /// Personnes à qui le ticket peut être assigné, dont le nom contient `query` (toutes si
    /// vide), en une requête.
    pub async fn assignable_users(
        &self,
        key: &str,
        query: &str,
        limit: u64,
        site_id: Option<&str>,
    ) -> Result<Vec<JiraUser>> {
        let site = self.writable(site_id)?;
        let key = self.key(key)?;
        let path = format!("{}/user/assignable/search", api(&site));
        let limit = limit.clamp(1, MAX_USERS).to_string();
        let mut params = vec![("issueKey", key.as_str()), ("maxResults", limit.as_str())];
        let query = query.trim();
        if !query.is_empty() {
            // Cloud cherche dans `query`, l'auto-hébergé dans `username` (nom ou identifiant).
            params.push((
                match site.deployment {
                    Deployment::Cloud => "query",
                    Deployment::Server => "username",
                },
                query,
            ));
        }
        let json = self.get(&site, &path, &params).await.map_err(not_found(&key))?;
        Ok(json
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(JiraUser::from_json)
            .collect())
    }

    /// Assigne le ticket (`None` : personne).
    pub async fn assign(&self, key: &str, account_id: Option<&str>, site_id: Option<&str>) -> Result<()> {
        let site = self.writable(site_id)?;
        let key = self.key(key)?;
        let account = account_id.map(str::trim).filter(|a| !a.is_empty());
        let body = match site.deployment {
            Deployment::Cloud => json!({ "accountId": account }),
            Deployment::Server => json!({ "name": account }),
        };
        let path = format!("{}/issue/{key}/assignee", api(&site));
        let reply = self.write(Method::PUT, &site, &path, &body).await?;
        if reply.is_success() {
            return Ok(());
        }
        if reply.status == StatusCode::NOT_FOUND {
            return Err(err!(IssueNotFound, key));
        }
        Err(http_error(&site, &reply))
    }
}
