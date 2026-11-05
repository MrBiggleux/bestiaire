//! Recherche JQL paginée (listes, « Mes tickets ») et filtres enregistrés.

use serde::Serialize;
use serde_json::Value;

use bestiaire_net::reqwest::StatusCode;

use super::{Deployment, JiraConnector, JiraIssue, JiraSite, issues_of};
use crate::atlassian::{Reply, http_error};
use crate::{Error, Result};

/// Tickets demandés par page : le maximum de `/rest/api/3/search/jql` avec des champs.
pub const PAGE_SIZE: usize = 100;
/// Plafond d'une liste, quelle que soit la demande.
pub const MAX_ISSUES: usize = 1000;

/// Résultat d'une liste : les tickets, et s'il en reste au-delà du plafond demandé.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IssueList {
    pub issues: Vec<JiraIssue>,
    pub truncated: bool,
}

/// Filtre enregistré sur Jira (favori ou visible par l'utilisateur).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JiraFilter {
    pub id: String,
    pub name: String,
    pub jql: Option<String>,
    pub favourite: bool,
    pub owner: Option<String>,
}

fn filter_of(json: &Value, favourite: bool) -> Option<JiraFilter> {
    let id = match &json["id"] {
        Value::String(id) => id.clone(),
        Value::Number(id) => id.to_string(),
        _ => return None,
    };
    Some(JiraFilter {
        id,
        name: json["name"].as_str()?.to_owned(),
        jql: json["jql"].as_str().map(str::to_owned),
        favourite: favourite || json["favourite"] == true,
        owner: json["owner"]["displayName"].as_str().map(str::to_owned),
    })
}

/// Page demandée à une recherche : jeton de la page suivante sur Cloud, rang du premier
/// ticket en auto-hébergé (les deux sont donnés, l'hébergement effectif choisit).
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Paging<'a> {
    pub next: Option<&'a str>,
    pub start_at: usize,
}

impl JiraConnector {
    /// Hébergement effectif d'un site pour la recherche JQL : celui qu'il déclare, sauf un
    /// site déclaré auto-hébergé dont l'ancienne recherche a répondu 410 (voir
    /// [`Self::search_page`]) : Jira Cloud en réalité.
    pub(super) fn search_deployment(&self, site: &JiraSite) -> Deployment {
        let cloud = site.deployment == Deployment::Cloud
            || self
                .cloud_detected
                .read()
                .map(|ids| ids.contains(&site.id))
                .unwrap_or(false);
        if cloud { Deployment::Cloud } else { Deployment::Server }
    }

    /// Une page d'une recherche JQL sur l'API de l'hébergement du site : `/rest/api/3/search/jql`
    /// sur Cloud (`paging.next`), `/rest/api/2/search` en auto-hébergé (`paging.start_at` ;
    /// `lenient` : une clé inconnue devient un simple avertissement). Rend la réponse telle
    /// quelle (l'appelant lit un 400) et l'hébergement utilisé.
    ///
    /// Jira Cloud a retiré l'ancienne recherche (410 « The requested API has been removed.
    /// Please migrate to the /rest/api/3/search/jql API ») : un site déclaré auto-hébergé qui
    /// répond ainsi (adresse personnalisée, type choisi par erreur ou pour l'option « réseau
    /// local ») est noté comme Cloud, pour lui seul et jusqu'à la prochaine configuration, et
    /// la requête repart aussitôt sur l'API de Cloud : l'utilisateur garde ses tickets.
    pub(super) async fn search_page(
        &self,
        site: &JiraSite,
        jql: &str,
        fields: &str,
        max_results: usize,
        paging: Paging<'_>,
        lenient: bool,
    ) -> Result<(Reply, Deployment)> {
        let max_results = max_results.to_string();
        let start_at = paging.start_at.to_string();
        loop {
            let deployment = self.search_deployment(site);
            let mut params = vec![("jql", jql), ("maxResults", max_results.as_str()), ("fields", fields)];
            let path = match deployment {
                Deployment::Cloud => {
                    if let Some(next) = paging.next {
                        params.push(("nextPageToken", next));
                    }
                    "/rest/api/3/search/jql"
                }
                Deployment::Server => {
                    params.push(("startAt", start_at.as_str()));
                    if lenient {
                        params.push(("validateQuery", "warn"));
                    }
                    "/rest/api/2/search"
                }
            };
            let reply = self.send(site, path, &params).await?;
            if deployment == Deployment::Server && reply.status == StatusCode::GONE {
                if let Ok(mut ids) = self.cloud_detected.write() {
                    ids.insert(site.id.clone());
                }
                continue;
            }
            return Ok((reply, deployment));
        }
    }

    /// Tickets bruts d'une requête JQL, par pages de [`PAGE_SIZE`] jusqu'à `limit` :
    /// `nextPageToken` sur Cloud, `startAt` en auto-hébergé. Renvoie aussi s'il en restait.
    pub(super) async fn search_raw(
        &self,
        site: &JiraSite,
        jql: &str,
        fields: &str,
        limit: usize,
    ) -> Result<(Vec<Value>, bool)> {
        let limit = limit.clamp(1, MAX_ISSUES);
        let mut found: Vec<Value> = Vec::new();
        let mut token: Option<String> = None;
        loop {
            let page = PAGE_SIZE.min(limit - found.len());
            let paging = Paging {
                next: token.as_deref(),
                start_at: found.len(),
            };
            let (reply, deployment) = self.search_page(site, jql, fields, page, paging, false).await?;
            if !reply.is_success() {
                return Err(http_error(site, &reply));
            }
            let body = reply.body;
            let issues = body["issues"].as_array().cloned().unwrap_or_default();
            let received = issues.len();
            found.extend(issues);
            let more = match deployment {
                Deployment::Cloud => {
                    token = body["nextPageToken"].as_str().map(str::to_owned);
                    token.is_some() && body["isLast"] != true
                }
                Deployment::Server => body["total"].as_u64().is_some_and(|total| (found.len() as u64) < total),
            };
            if !more || received == 0 {
                return Ok((found, false));
            }
            if found.len() >= limit {
                found.truncate(limit);
                return Ok((found, true));
            }
        }
    }

    /// Tickets d'une requête JQL ou d'un filtre enregistré (`filter = ID`), dans l'ordre de Jira.
    pub async fn query(
        &self,
        jql: Option<&str>,
        filter_id: Option<&str>,
        site_id: Option<&str>,
        limit: usize,
    ) -> Result<IssueList> {
        let site = self.site(site_id)?;
        let jql = match (filter_id.map(str::trim).filter(|f| !f.is_empty()), jql.map(str::trim)) {
            (Some(id), _) if id.chars().all(|c| c.is_ascii_digit()) => format!("filter = {id}"),
            (Some(id), _) => return Err(Error::invalid_input("filterId").detail(id)),
            (None, Some(jql)) if !jql.is_empty() => jql.to_owned(),
            _ => return Err(Error::invalid_input("jql")),
        };
        let (raw, truncated) = self.search_raw(&site, &jql, super::issue::LIST_FIELDS, limit).await?;
        Ok(IssueList {
            issues: issues_of(&serde_json::json!({ "issues": raw }), &site),
            truncated,
        })
    }

    /// Filtres favoris, puis les autres filtres visibles (Cloud seulement : l'auto-hébergé n'a
    /// que les favoris dans l'API).
    pub async fn filters(&self, site_id: Option<&str>) -> Result<Vec<JiraFilter>> {
        let site = self.site(site_id)?;
        if site.auth.is_anonymous() {
            return Ok(Vec::new());
        }
        let version = match site.deployment {
            Deployment::Cloud => 3,
            Deployment::Server => 2,
        };
        let favourites = self
            .get(&site, &format!("/rest/api/{version}/filter/favourite"), &[])
            .await?;
        let mut filters: Vec<JiraFilter> = favourites
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|f| filter_of(f, true))
            .collect();
        if site.deployment == Deployment::Cloud {
            let others = self
                .get(
                    &site,
                    "/rest/api/3/filter/search",
                    &[
                        ("expand", "jql,favourite,owner"),
                        ("orderBy", "name"),
                        ("maxResults", "50"),
                    ],
                )
                .await?;
            for filter in others["values"].as_array().into_iter().flatten() {
                if let Some(filter) = filter_of(filter, false) {
                    if !filters.iter().any(|f| f.id == filter.id) {
                        filters.push(filter);
                    }
                }
            }
        }
        Ok(filters)
    }
}
