//! Pull requests : liste d'un dépôt avec revues et vérifications (une requête GraphQL),
//! PR ouvertes de plusieurs dépôts (une requête par lot de dépôts, un alias chacun), « mes
//! PR » (deux recherches dans une requête), listes de PR ouvertes (les miennes, à relire,
//! assignées, des dépôts suivis : une recherche par liste, toutes dans une requête) et PR d'où
//! vient un commit. Jamais une requête par PR ni par dépôt.
//!
//! Repris de Gitsune ae9906a (`providers/mod.rs` : types ; `github.rs` : `PR_QUERY`,
//! `parse_pull_request` ; `github_org.rs` : `PR_FIELDS`, `batch_query` ; `my_prs.rs` ;
//! `commit_pull_request`). Écarts : dépôts de propriétaires différents dans un même lot,
//! erreurs par dépôt codées (au lieu d'un message), auteur supprimé noté `ghost`.

use futures_util::future::join_all;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::GitHubApi;
use super::account::GitHubAccount;
use super::http::{Graphql, graphql_error};
use super::issues::{IssueLabel, label, pr_state};
use super::repos::{RepoRef, safe_name};
use super::util::{UnixTime, nodes, parse_time, text};
use crate::error::err;
use crate::{Error, Result};

/// PR lues au plus par liste (les plus récemment modifiées).
const LIMIT: usize = 50;
/// Dépôts par requête de PR ouvertes (alias `r0`, `r1`…).
const REPO_BATCH: usize = 20;
/// Requêtes de lots en parallèle.
const PARALLEL: usize = 3;
/// PR ouvertes lues par dépôt dans un lot (les plus récentes).
const PRS_PER_REPO: usize = 30;

/// PR à lister : ouvertes, fermées (fusionnées ou abandonnées) ou toutes. Sert aussi aux
/// issues.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum PrFilter {
    #[default]
    Open,
    Closed,
    All,
}

impl PrFilter {
    /// Garde une PR d'état « open », « merged » ou « closed ».
    pub fn keeps(self, state: &str) -> bool {
        match self {
            PrFilter::Open => state == "open",
            PrFilter::Closed => state != "open",
            PrFilter::All => true,
        }
    }

    fn graphql_states(self) -> Value {
        match self {
            PrFilter::Open => json!(["OPEN"]),
            PrFilter::Closed => json!(["CLOSED", "MERGED"]),
            PrFilter::All => json!(["OPEN", "CLOSED", "MERGED"]),
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum ReviewState {
    Approved,
    ChangesRequested,
    ReviewRequired,
    Commented,
    None,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum CheckState {
    Success,
    Failure,
    Pending,
    Neutral,
    None,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CheckRun {
    pub name: String,
    pub state: CheckState,
    pub url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Reviewer {
    pub name: String,
    pub avatar_url: Option<String>,
    pub state: ReviewState,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PullRequest {
    pub id: String,
    pub number: u64,
    pub title: String,
    pub author: String,
    pub author_avatar: Option<String>,
    pub source_branch: String,
    pub target_branch: String,
    pub url: String,
    pub draft: bool,
    /// « open », « merged », « closed ».
    pub state: String,
    pub review: ReviewState,
    pub reviewers: Vec<Reviewer>,
    pub checks: CheckState,
    /// Détail des vérifications (liste d'un dépôt seulement ; vide dans les lots).
    pub check_runs: Vec<CheckRun>,
    pub comments: u64,
    pub additions: Option<u64>,
    pub deletions: Option<u64>,
    pub created_at: UnixTime,
    pub updated_at: UnixTime,
    /// Étiquettes (couleur de GitHub, donnée du service).
    #[serde(default)]
    pub labels: Vec<IssueLabel>,
    /// En conflit avec la branche cible ; `None` : GitHub ne l'a pas encore calculé.
    #[serde(default)]
    pub conflicts: Option<bool>,
}

/// Pull request avec le dépôt où elle se trouve (`propriétaire/nom`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RepoPullRequest {
    pub repo: String,
    #[serde(flatten)]
    pub pr: PullRequest,
}

/// Dépôt d'un lot illisible (droits, dépôt renommé…), avec l'erreur.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RepoFailure {
    pub repo: String,
    pub error: Error,
}

/// PR ouvertes de plusieurs dépôts : les plus récemment modifiées d'abord.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RepoPullRequests {
    pub items: Vec<RepoPullRequest>,
    pub failed: Vec<RepoFailure>,
}

/// « Mon travail » : vos PR ouvertes, et celles dont la relecture vous est demandée.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct MyPullRequests {
    pub authored: Vec<RepoPullRequest>,
    pub review_requested: Vec<RepoPullRequest>,
}

/// Propriétaires des « dépôts suivis » lus au plus (qualificatifs `user:` d'une recherche).
pub const MAX_PR_OWNERS: usize = 5;

/// Listes de PR ouvertes de l'utilisateur, lues par une recherche chacune, en une requête.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PullRequestLists {
    /// Ouvertes par l'utilisateur (`author:@me`).
    pub authored: Vec<RepoPullRequest>,
    /// Relecture demandée (`review-requested:@me`).
    pub review_requested: Vec<RepoPullRequest>,
    /// Assignées (`assignee:@me`).
    pub assigned: Vec<RepoPullRequest>,
    /// Ouvertes dans les dépôts des propriétaires suivis (`user:…`) ; vide sans propriétaire.
    pub watched: Vec<RepoPullRequest>,
    /// Nombre total de chaque liste chez GitHub (au-delà des 50 lues).
    pub totals: PullRequestTotals,
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PullRequestTotals {
    pub authored: u64,
    pub review_requested: u64,
    pub assigned: u64,
    pub watched: u64,
}

/// Requête de recherche des « dépôts suivis » : PR ouvertes chez ces propriétaires (validés).
pub(crate) fn watched_query(owners: &[String]) -> Option<String> {
    let owners: Vec<&String> = owners.iter().filter(|o| safe_name(o)).take(MAX_PR_OWNERS).collect();
    if owners.is_empty() {
        return None;
    }
    let users: Vec<String> = owners.iter().map(|o| format!("user:{o}")).collect();
    Some(format!(
        "is:pr is:open archived:false {} sort:updated-desc",
        users.join(" ")
    ))
}

/// Pull request d'où vient un commit (blame, historique d'un fichier).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CommitPullRequest {
    pub number: u64,
    pub title: String,
    pub url: String,
    /// `open`, `merged` ou `closed`.
    pub state: String,
}

/* ── Requêtes ─────────────────────────────────────────────────────────────── */

const PR_QUERY: &str = r#"
query($owner: String!, $name: String!, $states: [PullRequestState!], $first: Int!) {
  repository(owner: $owner, name: $name) {
    pullRequests(states: $states, first: $first, orderBy: {field: UPDATED_AT, direction: DESC}) {
      nodes {
        id number title url isDraft state createdAt updatedAt additions deletions
        headRefName baseRefName reviewDecision
        author { login avatarUrl }
        comments { totalCount }
        latestReviews(first: 20) { nodes { state author { login avatarUrl } } }
        reviewRequests(first: 20) {
          nodes { requestedReviewer { ... on User { login avatarUrl } ... on Team { name } } }
        }
        commits(last: 1) {
          nodes { commit { statusCheckRollup {
            state
            contexts(first: 50) { nodes {
              __typename
              ... on CheckRun { name conclusion status detailsUrl }
              ... on StatusContext { context state targetUrl }
            } }
          } } }
        }
      }
    }
  }
}"#;

/// Champs d'une PR dans les lots et les recherches (l'état des vérifications sans leur
/// détail).
pub(crate) const PR_FIELDS: &str = r#"
  id number title url isDraft state createdAt updatedAt additions deletions
  headRefName baseRefName reviewDecision mergeable
  author { login avatarUrl }
  labels(first: 10) { nodes { name color description } }
  comments { totalCount }
  latestReviews(first: 10) { nodes { state author { login avatarUrl } } }
  reviewRequests(first: 10) {
    nodes { requestedReviewer { ... on User { login avatarUrl } ... on Team { name } } }
  }
  commits(last: 1) { nodes { commit { statusCheckRollup { state } } } }
"#;

pub(crate) fn review_state(value: &str) -> ReviewState {
    match value {
        "APPROVED" => ReviewState::Approved,
        "CHANGES_REQUESTED" => ReviewState::ChangesRequested,
        "REVIEW_REQUIRED" => ReviewState::ReviewRequired,
        "COMMENTED" => ReviewState::Commented,
        _ => ReviewState::None,
    }
}

fn rollup_state(value: &str) -> CheckState {
    match value {
        "SUCCESS" => CheckState::Success,
        "FAILURE" | "ERROR" => CheckState::Failure,
        "PENDING" | "EXPECTED" => CheckState::Pending,
        "" => CheckState::None,
        _ => CheckState::Neutral,
    }
}

fn check_run(node: &Value) -> CheckRun {
    if node["__typename"] == "StatusContext" {
        return CheckRun {
            name: text(&node["context"]).unwrap_or_default(),
            state: rollup_state(node["state"].as_str().unwrap_or("")),
            url: text(&node["targetUrl"]),
        };
    }
    let state = if node["status"].as_str() != Some("COMPLETED") {
        CheckState::Pending
    } else {
        match node["conclusion"].as_str().unwrap_or("") {
            "SUCCESS" => CheckState::Success,
            "NEUTRAL" | "SKIPPED" | "STALE" => CheckState::Neutral,
            _ => CheckState::Failure,
        }
    };
    CheckRun {
        name: text(&node["name"]).unwrap_or_default(),
        state,
        url: text(&node["detailsUrl"]),
    }
}

/// Pull request d'un nœud GraphQL (`PR_QUERY`, `PR_FIELDS` ou détail).
pub fn parse_pull_request(n: &Value) -> PullRequest {
    let mut reviewers: Vec<Reviewer> = nodes(&n["latestReviews"])
        .map(|r| Reviewer {
            name: text(&r["author"]["login"]).unwrap_or_default(),
            avatar_url: text(&r["author"]["avatarUrl"]),
            state: review_state(r["state"].as_str().unwrap_or("")),
        })
        .collect();
    for r in nodes(&n["reviewRequests"]) {
        let who = &r["requestedReviewer"];
        if let Some(name) = text(&who["login"]).or_else(|| text(&who["name"])) {
            if !reviewers.iter().any(|x| x.name == name) {
                reviewers.push(Reviewer {
                    name,
                    avatar_url: text(&who["avatarUrl"]),
                    state: ReviewState::ReviewRequired,
                });
            }
        }
    }
    let review = match n["reviewDecision"].as_str() {
        Some(decision) => review_state(decision),
        None if reviewers.iter().any(|r| r.state == ReviewState::Commented) => ReviewState::Commented,
        None => ReviewState::None,
    };
    let rollup = &n["commits"]["nodes"][0]["commit"]["statusCheckRollup"];
    PullRequest {
        id: text(&n["id"]).unwrap_or_default(),
        number: n["number"].as_u64().unwrap_or(0),
        title: text(&n["title"]).unwrap_or_default(),
        author: text(&n["author"]["login"]).unwrap_or_else(|| "ghost".into()),
        author_avatar: text(&n["author"]["avatarUrl"]),
        source_branch: text(&n["headRefName"]).unwrap_or_default(),
        target_branch: text(&n["baseRefName"]).unwrap_or_default(),
        url: text(&n["url"]).unwrap_or_default(),
        draft: n["isDraft"].as_bool().unwrap_or(false),
        state: pr_state(&n["state"]),
        review,
        reviewers,
        checks: rollup_state(rollup["state"].as_str().unwrap_or("")),
        check_runs: nodes(&rollup["contexts"]).map(check_run).collect(),
        comments: n["comments"]["totalCount"].as_u64().unwrap_or(0),
        additions: n["additions"].as_u64(),
        deletions: n["deletions"].as_u64(),
        created_at: parse_time(&n["createdAt"]),
        updated_at: parse_time(&n["updatedAt"]),
        labels: nodes(&n["labels"]).map(label).collect(),
        conflicts: match n["mergeable"].as_str() {
            Some("CONFLICTING") => Some(true),
            Some("MERGEABLE") => Some(false),
            _ => None,
        },
    }
}

/// Requête des PR ouvertes d'un lot de dépôts (un alias par dépôt). Les noms sont validés
/// par [`RepoRef`] : écrits tels quels entre guillemets.
pub(crate) fn batch_query(repos: &[RepoRef]) -> String {
    let fields: String = repos
        .iter()
        .enumerate()
        .map(|(i, repo)| {
            format!(
                "r{i}: repository(owner: \"{}\", name: \"{}\") {{ pullRequests(states: OPEN, first: {PRS_PER_REPO}, orderBy: {{field: UPDATED_AT, direction: DESC}}) {{ nodes {{ {PR_FIELDS} }} }} }}\n",
                repo.owner, repo.name
            )
        })
        .collect();
    format!("query {{\n{fields}}}")
}

/// PR d'une réponse de recherche (`search(type: ISSUE)`), avec leur dépôt.
fn search_list(connection: &Value) -> Vec<RepoPullRequest> {
    nodes(connection)
        .filter(|n| n["number"].is_u64())
        .map(|n| RepoPullRequest {
            repo: text(&n["repository"]["nameWithOwner"]).unwrap_or_default(),
            pr: parse_pull_request(n),
        })
        .collect()
}

impl GitHubApi {
    /// PR d'un dépôt (50 au plus, les plus récemment modifiées), revues et vérifications
    /// comprises, en une requête.
    pub async fn pull_requests(
        &self,
        account: &GitHubAccount,
        repo: &RepoRef,
        filter: PrFilter,
    ) -> Result<Vec<PullRequest>> {
        let variables = json!({
            "owner": repo.owner, "name": repo.name, "states": filter.graphql_states(), "first": LIMIT,
        });
        let data = self.graphql_data(account, PR_QUERY, variables, None).await?;
        if data["repository"].is_null() {
            return Err(err!(NotFound, repo.to_string()));
        }
        Ok(nodes(&data["repository"]["pullRequests"])
            .map(parse_pull_request)
            .filter(|pr| filter.keeps(&pr.state))
            .collect())
    }

    /// PR ouvertes de plusieurs dépôts : une requête par lot de 20 dépôts (un alias chacun),
    /// trois lots à la fois. Un dépôt illisible ne fait pas échouer les autres (données
    /// partielles : il passe dans `failed`).
    pub async fn open_pull_requests(&self, account: &GitHubAccount, repos: &[RepoRef]) -> Result<RepoPullRequests> {
        let batches: Vec<&[RepoRef]> = repos.chunks(REPO_BATCH).collect();
        let mut out = RepoPullRequests::default();
        for wave in batches.chunks(PARALLEL) {
            let replies = join_all(wave.iter().map(|batch| async move {
                let query = batch_query(batch);
                (batch, self.graphql(account, &query, json!({})).await)
            }))
            .await;
            for (batch, reply) in replies {
                match reply {
                    Ok(reply) => collect_batch(account, batch, &reply, &mut out),
                    // Lot entier en échec (jeton refusé…) : l'erreur vaut pour tous.
                    Err(error) if batches.len() == 1 => return Err(error),
                    Err(error) => out.failed.extend(batch.iter().map(|repo| RepoFailure {
                        repo: repo.to_string(),
                        error: error.clone(),
                    })),
                }
            }
        }
        out.items.sort_by_key(|item| std::cmp::Reverse(item.pr.updated_at));
        out.failed.sort_by(|a, b| a.repo.cmp(&b.repo));
        Ok(out)
    }

    /// Vos PR ouvertes et celles dont la relecture vous est demandée, sur tous les dépôts du
    /// compte : deux recherches dans une seule requête (alias `mine` et `review`).
    pub async fn my_pull_requests(&self, account: &GitHubAccount) -> Result<MyPullRequests> {
        let query = format!(
            r#"query($mine: String!, $review: String!) {{
  mine: search(query: $mine, type: ISSUE, first: {LIMIT}) {{
    nodes {{ ... on PullRequest {{ repository {{ nameWithOwner }} {PR_FIELDS} }} }}
  }}
  review: search(query: $review, type: ISSUE, first: {LIMIT}) {{
    nodes {{ ... on PullRequest {{ repository {{ nameWithOwner }} {PR_FIELDS} }} }}
  }}
}}"#
        );
        let variables = json!({
            "mine": "is:pr is:open author:@me archived:false sort:updated-desc",
            "review": "is:pr is:open review-requested:@me archived:false sort:updated-desc",
        });
        let data = self.graphql_data(account, &query, variables, None).await?;
        Ok(MyPullRequests {
            authored: search_list(&data["mine"]),
            review_requested: search_list(&data["review"]),
        })
    }

    /// Listes de PR ouvertes : les miennes, à relire, assignées et celles des dépôts des
    /// propriétaires suivis (`owners`, [`MAX_PR_OWNERS`] au plus). Une recherche par liste,
    /// toutes dans une seule requête GraphQL ; jamais une requête par PR.
    pub async fn pull_request_lists(&self, account: &GitHubAccount, owners: &[String]) -> Result<PullRequestLists> {
        let watched = watched_query(owners);
        let search = |alias: &str, var: &str| {
            format!(
                "{alias}: search(query: ${var}, type: ISSUE, first: {LIMIT}) {{
    issueCount
    nodes {{ ... on PullRequest {{ repository {{ nameWithOwner }} {PR_FIELDS} }} }}
  }}"
            )
        };
        let mut parts = vec![
            search("mine", "mine"),
            search("review", "review"),
            search("assigned", "assigned"),
        ];
        let mut params = vec!["$mine: String!", "$review: String!", "$assigned: String!"];
        if watched.is_some() {
            parts.push(search("watched", "watched"));
            params.push("$watched: String!");
        }
        let query = format!("query({}) {{\n  {}\n}}", params.join(", "), parts.join("\n  "));
        let mut variables = json!({
            "mine": "is:pr is:open author:@me archived:false sort:updated-desc",
            "review": "is:pr is:open review-requested:@me archived:false sort:updated-desc",
            "assigned": "is:pr is:open assignee:@me archived:false sort:updated-desc",
        });
        if let Some(watched) = &watched {
            variables["watched"] = json!(watched);
        }
        let data = self.graphql_data(account, &query, variables, None).await?;
        let count = |alias: &str| data[alias]["issueCount"].as_u64().unwrap_or(0);
        Ok(PullRequestLists {
            authored: search_list(&data["mine"]),
            review_requested: search_list(&data["review"]),
            assigned: search_list(&data["assigned"]),
            watched: search_list(&data["watched"]),
            totals: PullRequestTotals {
                authored: count("mine"),
                review_requested: count("review"),
                assigned: count("assigned"),
                watched: count("watched"),
            },
        })
    }

    /// Pull request qui a apporté `sha` (celle fusionnée d'abord, sinon la première) ; `None`
    /// s'il n'y en a pas.
    pub async fn commit_pull_request(
        &self,
        account: &GitHubAccount,
        repo: &RepoRef,
        sha: &str,
    ) -> Result<Option<CommitPullRequest>> {
        if !is_sha(sha) {
            return Err(Error::invalid_input("sha").detail(sha));
        }
        let list = self
            .get(account, &format!("{}/commits/{sha}/pulls", repo.path()), &[])
            .await?;
        let items = list.as_array().cloned().unwrap_or_default();
        let pick = items.iter().find(|p| !p["merged_at"].is_null()).or(items.first());
        Ok(pick.map(|p| CommitPullRequest {
            number: p["number"].as_u64().unwrap_or_default(),
            title: text(&p["title"]).unwrap_or_default(),
            url: text(&p["html_url"]).unwrap_or_default(),
            state: if p["merged_at"].is_null() {
                text(&p["state"]).unwrap_or_else(|| "open".into())
            } else {
                "merged".into()
            },
        }))
    }
}

/// Empreinte de commit, abrégée (7 caractères au moins) ou complète (40 ou 64).
pub fn is_sha(sha: &str) -> bool {
    (7..=64).contains(&sha.len()) && sha.chars().all(|c| c.is_ascii_hexdigit())
}

/// Reporte un lot : PR de chaque alias, ou l'erreur de l'alias (dépôt introuvable…).
fn collect_batch(account: &GitHubAccount, batch: &[RepoRef], reply: &Graphql, out: &mut RepoPullRequests) {
    for (i, repo) in batch.iter().enumerate() {
        let alias = format!("r{i}");
        let node = &reply.data[&alias];
        if node.is_null() {
            let errors: Vec<_> = reply.error_of(&alias).cloned().into_iter().collect();
            let error = graphql_error(account, &errors, None)
                .unwrap_or_else(|| err!(NotFound, repo.to_string()))
                .subject(repo.to_string());
            out.failed.push(RepoFailure {
                repo: repo.to_string(),
                error,
            });
            continue;
        }
        out.items.extend(nodes(&node["pullRequests"]).map(|n| RepoPullRequest {
            repo: repo.to_string(),
            pr: parse_pull_request(n),
        }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pull_request_graphql() {
        let node = json!({
            "id": "PR_1", "number": 42, "title": "Ajoute le graphe", "url": "https://github.com/a/b/pull/42",
            "isDraft": false, "state": "OPEN", "createdAt": "2026-10-01T10:00:00Z",
            "updatedAt": "2026-10-02T10:00:00Z", "additions": 120, "deletions": 8,
            "headRefName": "feature/graphe", "baseRefName": "main", "reviewDecision": "CHANGES_REQUESTED",
            "author": { "login": "alice", "avatarUrl": "https://avatars/alice" },
            "comments": { "totalCount": 3 },
            "latestReviews": { "nodes": [
                { "state": "CHANGES_REQUESTED", "author": { "login": "bob", "avatarUrl": null } }
            ] },
            "reviewRequests": { "nodes": [
                { "requestedReviewer": { "login": "carole", "avatarUrl": null } },
                { "requestedReviewer": { "name": "equipe-web" } }
            ] },
            "commits": { "nodes": [ { "commit": { "statusCheckRollup": {
                "state": "FAILURE",
                "contexts": { "nodes": [
                    { "__typename": "CheckRun", "name": "build", "conclusion": "SUCCESS", "status": "COMPLETED", "detailsUrl": "u1" },
                    { "__typename": "CheckRun", "name": "tests", "conclusion": null, "status": "IN_PROGRESS", "detailsUrl": null },
                    { "__typename": "CheckRun", "name": "lint", "conclusion": "FAILURE", "status": "COMPLETED", "detailsUrl": null },
                    { "__typename": "StatusContext", "context": "ci/legacy", "state": "SUCCESS", "targetUrl": "u2" }
                ] }
            } } } ] }
        });
        let pr = parse_pull_request(&node);
        assert_eq!(pr.number, 42);
        assert_eq!(pr.review, ReviewState::ChangesRequested);
        assert_eq!(pr.checks, CheckState::Failure);
        assert_eq!(pr.reviewers.len(), 3);
        assert_eq!(pr.reviewers[1].state, ReviewState::ReviewRequired);
        assert_eq!(pr.reviewers[2].name, "equipe-web");
        let states: Vec<CheckState> = pr.check_runs.iter().map(|c| c.state).collect();
        assert_eq!(
            states,
            [
                CheckState::Success,
                CheckState::Pending,
                CheckState::Failure,
                CheckState::Success
            ]
        );
        assert_eq!(pr.created_at, 1_790_848_800);
        let v = serde_json::to_value(&pr).unwrap();
        assert_eq!(v["review"], "changes-requested");
        assert_eq!(v["checkRuns"][0]["state"], "success");
        assert_eq!(v["sourceBranch"], "feature/graphe");
    }

    #[test]
    fn requete_groupee() {
        let repos = [RepoRef::parse("a/x").unwrap(), RepoRef::parse("b/y.z").unwrap()];
        let query = batch_query(&repos);
        assert!(query.starts_with("query {"));
        assert!(query.contains("r0: repository(owner: \"a\", name: \"x\")"));
        assert!(query.contains("r1: repository(owner: \"b\", name: \"y.z\")"));
    }

    #[test]
    fn empreintes() {
        assert!(is_sha("ae9906a"));
        assert!(is_sha(&"a".repeat(40)));
        assert!(!is_sha("ae990"));
        assert!(!is_sha("ae9906g"));
    }

    #[test]
    fn listes_de_pr_etiquettes_et_conflits() {
        assert_eq!(watched_query(&[]), None);
        assert_eq!(
            watched_query(&["acme".into(), "x y".into(), "moi".into()]).as_deref(),
            Some("is:pr is:open archived:false user:acme user:moi sort:updated-desc")
        );
        let many: Vec<String> = (0..8).map(|i| format!("o{i}")).collect();
        assert_eq!(watched_query(&many).unwrap().matches("user:").count(), MAX_PR_OWNERS);
        let pr = parse_pull_request(&json!({
            "number": 3, "mergeable": "CONFLICTING",
            "labels": { "nodes": [{ "name": "bug", "color": "d73a4a", "description": null }] }
        }));
        assert_eq!(pr.conflicts, Some(true));
        assert_eq!(pr.labels[0].name, "bug");
        assert_eq!(parse_pull_request(&json!({ "mergeable": "UNKNOWN" })).conflicts, None);
        assert_eq!(
            parse_pull_request(&json!({ "mergeable": "MERGEABLE" })).conflicts,
            Some(false)
        );
    }
}
