//! Dépôts : référence `propriétaire/nom` (validée avant d'entrer dans une adresse ou une
//! requête GraphQL), dépôts accessibles au compte, détail d'un dépôt, vue d'ensemble (une
//! requête GraphQL par page de 100 dépôts, compteurs d'issues et de PR ouvertes compris).
//!
//! Repris de Gitsune ae9906a (`providers/github.rs` : `repos`, `remote_repo` ;
//! `github_org.rs` : `safe_name`). Écarts : pas de compte ni d'hébergeur de Gitsune dans le
//! résultat (l'application les ajoute), pages suivies d'après l'en-tête `Link`.

use std::fmt;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::GitHubApi;
use super::account::GitHubAccount;
use super::http::not_found_as;
use super::util::{UnixTime, nodes, parse_time, text};
use crate::{Error, ErrorCode, Result};

/// Pages de 100 dépôts lues au plus (5 000 dépôts : grandes organisations comprises).
const REPO_PAGES: usize = 50;
/// Dépôts de la vue d'ensemble par défaut, et au plus.
pub const OVERVIEW_LIMIT: u32 = 300;
pub const MAX_OVERVIEW: u32 = 1000;
/// Dépôts par requête GraphQL (le maximum de GitHub).
const OVERVIEW_PAGE: usize = 100;

/// Dépôt désigné par son propriétaire et son nom.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct RepoRef {
    pub owner: String,
    pub name: String,
}

/// Nom de propriétaire ou de dépôt sûr dans une adresse et dans une requête GraphQL
/// (lettres, chiffres, `.`, `_`, `-`, comme GitHub l'impose), ni `.` ni `..`.
pub fn safe_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 100
        && name != "."
        && name != ".."
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
}

impl RepoRef {
    pub fn new(owner: &str, name: &str) -> Result<Self> {
        let name = name.strip_suffix(".git").unwrap_or(name);
        if !safe_name(owner) || !safe_name(name) {
            return Err(Error::invalid_input("repo").detail(format!("{owner}/{name}")));
        }
        Ok(Self {
            owner: owner.to_owned(),
            name: name.to_owned(),
        })
    }

    /// `propriétaire/nom` (`.git` final toléré).
    pub fn parse(input: &str) -> Result<Self> {
        let (owner, name) = input
            .trim()
            .split_once('/')
            .ok_or_else(|| Error::invalid_input("repo").detail(input))?;
        Self::new(owner, name)
    }

    /// Chemin REST du dépôt : `/repos/o/n`.
    pub fn path(&self) -> String {
        format!("/repos/{}/{}", self.owner, self.name)
    }

    /// `propriétaire/nom#42`, sujet des erreurs d'un ticket ou d'une PR.
    pub fn number(&self, number: u64) -> String {
        format!("{self}#{number}")
    }
}

impl fmt::Display for RepoRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.owner, self.name)
    }
}

/// Dépôt accessible au compte.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Repository {
    pub full_name: String,
    pub name: String,
    pub owner: String,
    pub description: Option<String>,
    pub https_url: String,
    pub ssh_url: Option<String>,
    pub web_url: String,
    pub private: bool,
    pub fork: bool,
    pub archived: bool,
    pub default_branch: Option<String>,
    pub language: Option<String>,
    /// Dernier envoi (secondes Unix).
    pub pushed_at: Option<UnixTime>,
}

/// Dépôt d'une réponse REST.
pub fn parse_repository(r: &Value) -> Repository {
    Repository {
        full_name: text(&r["full_name"]).unwrap_or_default(),
        name: text(&r["name"]).unwrap_or_default(),
        owner: text(&r["owner"]["login"]).unwrap_or_default(),
        description: text(&r["description"]).filter(|d| !d.is_empty()),
        https_url: text(&r["clone_url"]).unwrap_or_default(),
        ssh_url: text(&r["ssh_url"]),
        web_url: text(&r["html_url"]).unwrap_or_default(),
        private: r["private"].as_bool().unwrap_or(false),
        fork: r["fork"].as_bool().unwrap_or(false),
        archived: r["archived"].as_bool().unwrap_or(false),
        default_branch: text(&r["default_branch"]),
        language: text(&r["language"]),
        pushed_at: Some(parse_time(&r["pushed_at"])).filter(|t| *t > 0),
    }
}

/// Liste de dépôts, et s'il en restait au-delà du plafond.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RepositoryList {
    pub items: Vec<Repository>,
    pub truncated: bool,
}

/// Dépôt de la vue d'ensemble : description, langage, dernière activité, compteurs ouverts.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RepositoryOverview {
    pub full_name: String,
    pub name: String,
    pub owner: String,
    pub description: Option<String>,
    pub web_url: String,
    pub private: bool,
    pub fork: bool,
    pub archived: bool,
    /// Langage principal et sa couleur chez GitHub (hexadécimal sans `#`), donnée du service.
    pub language: Option<String>,
    pub language_color: Option<String>,
    pub stars: u64,
    pub open_issues: u64,
    pub open_pull_requests: u64,
    /// Dernier envoi et dernière modification (secondes Unix).
    pub pushed_at: Option<UnixTime>,
    pub updated_at: Option<UnixTime>,
}

/// Vue d'ensemble : dépôts lus (les plus récemment envoyés d'abord), total chez GitHub.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RepositoryOverviewList {
    pub items: Vec<RepositoryOverview>,
    pub total: u64,
    /// Il reste des dépôts au-delà de la limite demandée.
    pub truncated: bool,
}

pub(crate) fn parse_overview(n: &Value) -> RepositoryOverview {
    let time = |v: &Value| Some(parse_time(v)).filter(|t| *t > 0);
    RepositoryOverview {
        full_name: text(&n["nameWithOwner"]).unwrap_or_default(),
        name: text(&n["name"]).unwrap_or_default(),
        owner: text(&n["owner"]["login"]).unwrap_or_default(),
        description: text(&n["description"]).filter(|d| !d.trim().is_empty()),
        web_url: text(&n["url"]).unwrap_or_default(),
        private: n["isPrivate"].as_bool().unwrap_or(false),
        fork: n["isFork"].as_bool().unwrap_or(false),
        archived: n["isArchived"].as_bool().unwrap_or(false),
        language: text(&n["primaryLanguage"]["name"]),
        language_color: text(&n["primaryLanguage"]["color"])
            .map(|c| c.trim_start_matches('#').to_ascii_lowercase())
            .filter(|c| c.len() == 6 && c.bytes().all(|b| b.is_ascii_hexdigit())),
        stars: n["stargazerCount"].as_u64().unwrap_or(0),
        open_issues: n["issues"]["totalCount"].as_u64().unwrap_or(0),
        open_pull_requests: n["pullRequests"]["totalCount"].as_u64().unwrap_or(0),
        pushed_at: time(&n["pushedAt"]),
        updated_at: time(&n["updatedAt"]),
    }
}

impl GitHubApi {
    /// Vue d'ensemble des dépôts du compte et de ses organisations (dont il est membre ou
    /// collaborateur), les plus récemment envoyés d'abord : une requête GraphQL par page de 100,
    /// compteurs d'issues et de PR ouvertes compris. `limit` : [`OVERVIEW_LIMIT`] par défaut,
    /// [`MAX_OVERVIEW`] au plus.
    pub async fn repository_overview(
        &self,
        account: &GitHubAccount,
        limit: Option<u32>,
    ) -> Result<RepositoryOverviewList> {
        let limit = limit.unwrap_or(OVERVIEW_LIMIT).clamp(1, MAX_OVERVIEW) as usize;
        let mut list = RepositoryOverviewList::default();
        let mut after: Option<String> = None;
        loop {
            let first = (limit - list.items.len()).min(OVERVIEW_PAGE);
            let gql = format!(
                "query($after: String) {{
                  viewer {{
                    repositories(first: {first}, after: $after,
                      ownerAffiliations: [OWNER, COLLABORATOR, ORGANIZATION_MEMBER],
                      orderBy: {{field: PUSHED_AT, direction: DESC}}) {{
                      totalCount
                      pageInfo {{ hasNextPage endCursor }}
                      nodes {{
                        nameWithOwner name owner {{ login }} description url
                        isPrivate isFork isArchived stargazerCount pushedAt updatedAt
                        primaryLanguage {{ name color }}
                        issues(states: OPEN) {{ totalCount }}
                        pullRequests(states: OPEN) {{ totalCount }}
                      }}
                    }}
                  }}
                }}"
            );
            let data = self
                .graphql_data(account, &gql, json!({ "after": after }), None)
                .await?;
            let repositories = &data["viewer"]["repositories"];
            list.total = repositories["totalCount"].as_u64().unwrap_or(0);
            list.items.extend(
                nodes(repositories)
                    .map(parse_overview)
                    .filter(|r| !r.full_name.is_empty()),
            );
            after = text(&repositories["pageInfo"]["endCursor"]);
            let more = repositories["pageInfo"]["hasNextPage"].as_bool() == Some(true) && after.is_some();
            if !more || list.items.len() >= limit {
                list.truncated = more;
                break;
            }
        }
        list.items.truncate(limit);
        Ok(list)
    }

    /// Dépôts accessibles au compte (les siens, ceux de ses organisations), les plus
    /// récemment modifiés d'abord, par pages de 100 lues en parallèle.
    pub async fn repositories(&self, account: &GitHubAccount) -> Result<RepositoryList> {
        let pages = self
            .list(account, "/user/repos", &[("sort", "updated")], None, REPO_PAGES)
            .await?;
        Ok(RepositoryList {
            items: pages.items.iter().map(parse_repository).collect(),
            truncated: pages.truncated,
        })
    }

    pub async fn repository(&self, account: &GitHubAccount, repo: &RepoRef) -> Result<Repository> {
        let body = self
            .get(account, &repo.path(), &[])
            .await
            .map_err(|e| not_found_as(e, ErrorCode::NotFound, repo.to_string()))?;
        Ok(parse_repository(&body))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn references_de_depots() {
        let repo = RepoRef::parse(" MrBiggleux/bestiaire.git ").unwrap();
        assert_eq!(repo.to_string(), "MrBiggleux/bestiaire");
        assert_eq!(repo.path(), "/repos/MrBiggleux/bestiaire");
        assert_eq!(repo.number(6), "MrBiggleux/bestiaire#6");
        for bad in ["bestiaire", "a/b/c", "a/..", "../b", "a/b\") { x }", "a/", "/b"] {
            assert!(RepoRef::parse(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn vue_d_ensemble_d_un_depot() {
        let repo = parse_overview(&serde_json::json!({
            "nameWithOwner": "acme/api", "name": "api", "owner": { "login": "acme" },
            "description": "  ", "url": "https://github.com/acme/api",
            "isPrivate": true, "isFork": false, "isArchived": false, "stargazerCount": 12,
            "pushedAt": "2026-11-20T10:00:00Z", "updatedAt": null,
            "primaryLanguage": { "name": "Rust", "color": "#DEA584" },
            "issues": { "totalCount": 7 }, "pullRequests": { "totalCount": 2 }
        }));
        assert_eq!(repo.full_name, "acme/api");
        assert_eq!(repo.description, None);
        assert_eq!(repo.language_color.as_deref(), Some("dea584"));
        assert_eq!((repo.open_issues, repo.open_pull_requests, repo.stars), (7, 2, 12));
        assert!(repo.pushed_at.is_some() && repo.updated_at.is_none());
        let odd = parse_overview(&serde_json::json!({ "nameWithOwner": "a/b", "primaryLanguage": { "color": "red" } }));
        assert_eq!(odd.language_color, None);
    }
}
