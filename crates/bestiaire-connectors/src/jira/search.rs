//! Recherche JQL paginée (listes, « Mes tickets ») et filtres enregistrés.

use serde::Serialize;
use serde_json::Value;

use super::{Deployment, JiraConnector, JiraIssue, JiraSite, issues_of};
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

impl JiraConnector {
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
            let page = PAGE_SIZE.min(limit - found.len()).to_string();
            let start_at = found.len().to_string();
            let mut params = vec![("jql", jql), ("maxResults", page.as_str()), ("fields", fields)];
            let path = match site.deployment {
                Deployment::Cloud => {
                    if let Some(token) = &token {
                        params.push(("nextPageToken", token.as_str()));
                    }
                    "/rest/api/3/search/jql"
                }
                Deployment::Server => {
                    params.push(("startAt", start_at.as_str()));
                    "/rest/api/2/search"
                }
            };
            let body = self.get(site, path, &params).await?;
            let issues = body["issues"].as_array().cloned().unwrap_or_default();
            let received = issues.len();
            found.extend(issues);
            let more = match site.deployment {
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
