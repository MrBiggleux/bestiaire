//! Dépôts : référence `propriétaire/nom` (validée avant d'entrer dans une adresse ou une
//! requête GraphQL), dépôts accessibles au compte, détail d'un dépôt.
//!
//! Repris de Gitsune ae9906a (`providers/github.rs` : `repos`, `remote_repo` ;
//! `github_org.rs` : `safe_name`). Écarts : pas de compte ni d'hébergeur de Gitsune dans le
//! résultat (l'application les ajoute), pages suivies d'après l'en-tête `Link`.

use std::fmt;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::GitHubApi;
use super::account::GitHubAccount;
use super::http::not_found_as;
use super::util::{UnixTime, parse_time, text};
use crate::{Error, ErrorCode, Result};

/// Pages de 100 dépôts lues au plus (5 000 dépôts : grandes organisations comprises).
const REPO_PAGES: usize = 50;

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

impl GitHubApi {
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
}
