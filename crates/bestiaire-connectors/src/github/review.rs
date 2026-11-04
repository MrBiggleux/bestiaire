//! Revue de pull requests : détail (GraphQL pour la conversation, les fils et l'état « vu »
//! des fichiers ; REST pour les fichiers et leurs patchs ; les deux en parallèle) et actions
//! (fichier vu, revue envoyée d'un bloc, réponse et résolution d'un fil, commentaire).
//!
//! Repris de Gitsune ae9906a (`providers/review.rs` : types ; `github_review.rs`). Écarts :
//! sans les champs d'Azure DevOps et GitLab (`missingCommits`, `otherLine`), erreurs codées
//! du kit (`pullRequestNotFound`, `ownPullRequest`).

use std::collections::HashMap;

use bestiaire_net::reqwest::Method;
use futures_util::future::{join, try_join_all};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::GitHubApi;
use super::account::GitHubAccount;
use super::http::{api_message, checked, not_found_as};
use super::pulls::{ReviewState, Reviewer, parse_pull_request};
use super::repos::RepoRef;
use super::util::{UnixTime, nodes, parse_time, text};
use crate::atlassian::endpoint;
use crate::error::err;
use crate::{Error, ErrorCode, Result};

/// Pages de 100 fichiers lues au plus (1 000 fichiers) ; au-delà, détail signalé tronqué.
const FILE_PAGES: u32 = 10;

/// Côté du diff visé par un commentaire de ligne.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "kebab-case")]
pub enum DiffSide {
    Left,
    #[default]
    Right,
}

/// Fichier marqué « vu » par le relecteur, ou modifié depuis (`Dismissed`).
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum FileViewed {
    Viewed,
    Unviewed,
    Dismissed,
}

/// Fichier modifié par la PR, avec son patch unifié (absent : binaire ou trop gros).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PrFile {
    pub path: String,
    pub previous_path: Option<String>,
    /// « added », « modified », « removed », « renamed »…
    pub status: String,
    pub additions: u64,
    pub deletions: u64,
    pub patch: Option<String>,
    pub viewed: Option<FileViewed>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PrComment {
    pub id: String,
    pub author: String,
    pub author_avatar: Option<String>,
    pub body: String,
    pub created_at: UnixTime,
    pub url: Option<String>,
}

/// Fil de discussion attaché à une ligne (ou une plage) d'un fichier.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PrThread {
    pub id: String,
    pub path: String,
    /// Ligne visée dans le diff actuel (`None` : fil obsolète, le code a changé).
    pub line: Option<u64>,
    pub start_line: Option<u64>,
    /// Ligne d'origine, quand le fil est obsolète.
    pub original_line: Option<u64>,
    pub side: DiffSide,
    pub outdated: bool,
    pub resolved: bool,
    pub can_resolve: bool,
    pub can_reply: bool,
    pub comments: Vec<PrComment>,
}

/// Événement de la conversation : commentaire général ou revue (avec sa décision).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PrEvent {
    pub id: String,
    /// « comment » ou « review ».
    pub kind: String,
    pub author: String,
    pub author_avatar: Option<String>,
    pub body: String,
    pub state: Option<ReviewState>,
    pub created_at: UnixTime,
    pub url: Option<String>,
}

/// Ce que le compte peut faire sur cette PR (l'interface masque le reste).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ReviewFeatures {
    pub line_comments: bool,
    pub approve: bool,
    pub request_changes: bool,
    pub resolve_threads: bool,
    /// L'état « vu » des fichiers est tenu par GitHub.
    pub viewed_sync: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PrDetail {
    pub id: String,
    pub number: u64,
    pub title: String,
    pub body: String,
    pub url: String,
    pub author: String,
    pub author_avatar: Option<String>,
    /// « open », « merged », « closed ».
    pub state: String,
    pub draft: bool,
    pub source_branch: String,
    pub target_branch: String,
    /// Commit relu : les commentaires de ligne s'y rattachent.
    pub head_sha: String,
    /// Commit de la branche visée d'où part le diff.
    pub base_sha: String,
    /// Compte connecté, et s'il est l'auteur (pas d'approbation de sa propre PR).
    pub viewer: String,
    pub viewer_is_author: bool,
    pub review: ReviewState,
    pub reviewers: Vec<Reviewer>,
    pub files: Vec<PrFile>,
    /// Liste des fichiers ou des fils incomplète (très grosse PR).
    pub truncated: bool,
    pub events: Vec<PrEvent>,
    pub threads: Vec<PrThread>,
    pub features: ReviewFeatures,
}

/// Commentaire de ligne d'une revue (`start_line` : début d'une plage).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct NewReviewComment {
    pub path: String,
    pub line: u64,
    #[serde(default)]
    pub start_line: Option<u64>,
    #[serde(default)]
    pub side: DiffSide,
    pub body: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum ReviewEvent {
    Comment,
    Approve,
    RequestChanges,
}

/// Revue envoyée d'un bloc : décision, synthèse et commentaires de ligne.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ReviewSubmission {
    pub event: ReviewEvent,
    #[serde(default)]
    pub body: String,
    /// Commit relu (`headSha` du détail) : refusé par GitHub s'il a changé entre-temps.
    pub commit_id: String,
    #[serde(default)]
    pub comments: Vec<NewReviewComment>,
}

const DETAIL_QUERY: &str = r#"
query($owner: String!, $name: String!, $number: Int!) {
  viewer { login }
  repository(owner: $owner, name: $name) {
    pullRequest(number: $number) {
      id number title body url isDraft state createdAt updatedAt additions deletions
      changedFiles headRefName baseRefName headRefOid baseRefOid reviewDecision viewerDidAuthor
      author { login avatarUrl }
      comments(last: 100) { nodes { id body createdAt url author { login avatarUrl } } }
      reviews(last: 100) { nodes { id body state submittedAt url author { login avatarUrl } } }
      reviewThreads(first: 100) {
        pageInfo { hasNextPage }
        nodes {
          id isResolved isOutdated path line startLine originalLine diffSide
          viewerCanResolve viewerCanUnresolve viewerCanReply
          comments(first: 50) { nodes { id body createdAt url author { login avatarUrl } } }
        }
      }
      latestReviews(first: 20) { nodes { state author { login avatarUrl } } }
      reviewRequests(first: 20) {
        nodes { requestedReviewer { ... on User { login avatarUrl } ... on Team { name } } }
      }
      commits(last: 1) { nodes { commit { statusCheckRollup { state } } } }
      files(first: 100) {
        pageInfo { hasNextPage endCursor }
        nodes { path viewerViewedState }
      }
    }
  }
}"#;

/// Pages suivantes de l'état « vu » des fichiers (au-delà des 100 du détail).
const VIEWED_QUERY: &str = r#"
query($owner: String!, $name: String!, $number: Int!, $after: String) {
  repository(owner: $owner, name: $name) {
    pullRequest(number: $number) {
      files(first: 100, after: $after) {
        pageInfo { hasNextPage endCursor }
        nodes { path viewerViewedState }
      }
    }
  }
}"#;

/// États « vu » d'une page de fichiers (`files` de la requête GraphQL).
fn viewed_states(files: &Value) -> Vec<(String, FileViewed)> {
    nodes(files)
        .filter_map(|node| {
            let state = match node["viewerViewedState"].as_str()? {
                "VIEWED" => FileViewed::Viewed,
                "DISMISSED" => FileViewed::Dismissed,
                _ => FileViewed::Unviewed,
            };
            Some((text(&node["path"])?, state))
        })
        .collect()
}

fn author(node: &Value) -> (String, Option<String>) {
    (
        text(&node["author"]["login"]).unwrap_or_else(|| "ghost".into()),
        text(&node["author"]["avatarUrl"]),
    )
}

pub(crate) fn parse_comment(node: &Value) -> PrComment {
    let (author, author_avatar) = author(node);
    PrComment {
        id: text(&node["id"]).unwrap_or_default(),
        author,
        author_avatar,
        body: text(&node["body"]).unwrap_or_default(),
        created_at: parse_time(&node["createdAt"]),
        url: text(&node["url"]),
    }
}

pub(crate) fn parse_thread(node: &Value) -> PrThread {
    let line = node["line"].as_u64();
    PrThread {
        id: text(&node["id"]).unwrap_or_default(),
        path: text(&node["path"]).unwrap_or_default(),
        line,
        start_line: node["startLine"].as_u64(),
        original_line: node["originalLine"].as_u64(),
        side: if node["diffSide"] == "LEFT" {
            DiffSide::Left
        } else {
            DiffSide::Right
        },
        outdated: node["isOutdated"].as_bool().unwrap_or(false) || line.is_none(),
        resolved: node["isResolved"].as_bool().unwrap_or(false),
        can_resolve: node["viewerCanResolve"].as_bool().unwrap_or(false)
            || node["viewerCanUnresolve"].as_bool().unwrap_or(false),
        can_reply: node["viewerCanReply"].as_bool().unwrap_or(false),
        comments: nodes(&node["comments"]).map(parse_comment).collect(),
    }
}

/// Conversation : commentaires généraux et revues qui disent quelque chose (un texte ou une
/// décision), dans l'ordre chronologique. Les revues en attente restent privées.
pub(crate) fn parse_events(pr: &Value) -> Vec<PrEvent> {
    let mut events: Vec<PrEvent> = nodes(&pr["comments"])
        .map(|c| {
            let (author, author_avatar) = author(c);
            PrEvent {
                id: text(&c["id"]).unwrap_or_default(),
                kind: "comment".into(),
                author,
                author_avatar,
                body: text(&c["body"]).unwrap_or_default(),
                state: None,
                created_at: parse_time(&c["createdAt"]),
                url: text(&c["url"]),
            }
        })
        .collect();
    for r in nodes(&pr["reviews"]) {
        let state = r["state"].as_str().unwrap_or("");
        let body = text(&r["body"]).unwrap_or_default();
        let decision = matches!(state, "APPROVED" | "CHANGES_REQUESTED");
        if state == "PENDING" || (!decision && body.trim().is_empty()) {
            continue;
        }
        let (author, author_avatar) = author(r);
        events.push(PrEvent {
            id: text(&r["id"]).unwrap_or_default(),
            kind: "review".into(),
            author,
            author_avatar,
            body,
            state: Some(match state {
                "APPROVED" => ReviewState::Approved,
                "CHANGES_REQUESTED" => ReviewState::ChangesRequested,
                _ => ReviewState::Commented,
            }),
            created_at: parse_time(&r["submittedAt"]),
            url: text(&r["url"]),
        });
    }
    events.sort_by_key(|e| e.created_at);
    events
}

pub fn parse_file(f: &Value) -> PrFile {
    PrFile {
        path: text(&f["filename"]).unwrap_or_default(),
        previous_path: text(&f["previous_filename"]),
        status: text(&f["status"]).unwrap_or_else(|| "modified".into()),
        additions: f["additions"].as_u64().unwrap_or(0),
        deletions: f["deletions"].as_u64().unwrap_or(0),
        patch: text(&f["patch"]),
        viewed: None,
    }
}

/// Reporte des états « vu » sur les fichiers (par chemin).
fn apply_viewed(files: &mut [PrFile], states: Vec<(String, FileViewed)>) {
    let states: HashMap<String, FileViewed> = states.into_iter().collect();
    for file in files {
        if let Some(state) = states.get(&file.path) {
            file.viewed = Some(*state);
        }
    }
}

pub(crate) fn parse_detail(data: &Value, files: Vec<PrFile>, files_truncated: bool) -> PrDetail {
    let pr = &data["repository"]["pullRequest"];
    let summary = parse_pull_request(pr);
    let viewer_is_author = pr["viewerDidAuthor"].as_bool().unwrap_or(false);
    // Fichiers sans état connu (au-delà de la première page) : « non vu » d'ici la suite.
    let mut files = files;
    for file in &mut files {
        file.viewed = Some(FileViewed::Unviewed);
    }
    apply_viewed(&mut files, viewed_states(&pr["files"]));
    PrDetail {
        id: summary.id,
        number: summary.number,
        title: summary.title,
        body: text(&pr["body"]).unwrap_or_default(),
        url: summary.url,
        author: summary.author,
        author_avatar: summary.author_avatar,
        state: summary.state,
        draft: summary.draft,
        source_branch: summary.source_branch,
        target_branch: summary.target_branch,
        head_sha: text(&pr["headRefOid"]).unwrap_or_default(),
        base_sha: text(&pr["baseRefOid"]).unwrap_or_default(),
        viewer: text(&data["viewer"]["login"]).unwrap_or_default(),
        viewer_is_author,
        review: summary.review,
        reviewers: summary.reviewers,
        files,
        truncated: files_truncated || pr["reviewThreads"]["pageInfo"]["hasNextPage"].as_bool() == Some(true),
        events: parse_events(pr),
        threads: nodes(&pr["reviewThreads"]).map(parse_thread).collect(),
        features: ReviewFeatures {
            line_comments: true,
            approve: !viewer_is_author,
            request_changes: !viewer_is_author,
            resolve_threads: true,
            viewed_sync: true,
        },
    }
}

/// Corps de `POST /pulls/{n}/reviews` : décision, synthèse et commentaires de ligne.
pub fn review_body(review: &ReviewSubmission) -> Value {
    let side = |s: DiffSide| if s == DiffSide::Left { "LEFT" } else { "RIGHT" };
    let comments: Vec<Value> = review
        .comments
        .iter()
        .map(|c| {
            let mut item = json!({ "path": c.path, "body": c.body, "line": c.line, "side": side(c.side) });
            // Plage d'une seule ligne : pas de `start_line` (GitHub la refuserait).
            if let Some(start) = c.start_line.filter(|s| *s < c.line) {
                item["start_line"] = json!(start);
                item["start_side"] = json!(side(c.side));
            }
            item
        })
        .collect();
    let mut body = json!({
        "commit_id": review.commit_id,
        "event": match review.event {
            ReviewEvent::Comment => "COMMENT",
            ReviewEvent::Approve => "APPROVE",
            ReviewEvent::RequestChanges => "REQUEST_CHANGES",
        },
        "comments": comments,
    });
    if !review.body.trim().is_empty() {
        body["body"] = json!(review.body);
    }
    body
}

impl GitHubApi {
    /// Une page de 100 fichiers (REST, patchs compris).
    async fn files_page(&self, account: &GitHubAccount, repo: &RepoRef, number: u64, page: u32) -> Result<Vec<PrFile>> {
        let path = format!("{}/pulls/{number}/files", repo.path());
        let page = page.to_string();
        let items = self
            .get(account, &path, &[("per_page", "100"), ("page", &page)])
            .await?;
        Ok(items.as_array().into_iter().flatten().map(parse_file).collect())
    }

    /// Fichiers d'une PR avec leurs patchs (1 000 au plus, pages lues en parallèle), et si la
    /// liste est tronquée.
    pub async fn pull_request_files(
        &self,
        account: &GitHubAccount,
        repo: &RepoRef,
        number: u64,
    ) -> Result<(Vec<PrFile>, bool)> {
        let path = format!("{}/pulls/{number}/files", repo.path());
        let pages = self
            .list(account, &path, &[], None, FILE_PAGES as usize)
            .await
            .map_err(|e| not_found_as(e, ErrorCode::PullRequestNotFound, repo.number(number)))?;
        Ok((pages.items.iter().map(parse_file).collect(), pages.truncated))
    }

    /// États « vu » au-delà des 100 premiers fichiers : curseurs suivis un à un (GraphQL ne
    /// saute pas à une page), au plus autant de pages que de fichiers lus.
    async fn viewed_after(
        &self,
        account: &GitHubAccount,
        repo: &RepoRef,
        number: u64,
        mut page: Value,
    ) -> Result<Vec<(String, FileViewed)>> {
        let mut extra = Vec::new();
        for _ in 1..FILE_PAGES {
            if page["hasNextPage"].as_bool() != Some(true) {
                break;
            }
            let variables = json!({
                "owner": repo.owner, "name": repo.name, "number": number, "after": page["endCursor"],
            });
            let next = self.graphql_data(account, VIEWED_QUERY, variables, None).await?;
            let files = &next["repository"]["pullRequest"]["files"];
            extra.extend(viewed_states(files));
            page = files["pageInfo"].clone();
        }
        Ok(extra)
    }

    /// Détail d'une PR pour la revue : conversation, fils, fichiers et patchs, état « vu ».
    /// Détail (GraphQL) et première page de fichiers (REST) partent ensemble ; au-delà de 100
    /// fichiers, les pages restantes (nombre connu par `changedFiles`) partent en parallèle
    /// pendant que les curseurs de l'état « vu » avancent.
    pub async fn pull_request(&self, account: &GitHubAccount, repo: &RepoRef, number: u64) -> Result<PrDetail> {
        let subject = repo.number(number);
        let variables = json!({ "owner": repo.owner, "name": repo.name, "number": number });
        let (data, first) = join(
            self.graphql_data(account, DETAIL_QUERY, variables, None),
            self.files_page(account, repo, number, 1),
        )
        .await;
        let data = data.map_err(|e| not_found_as(e, ErrorCode::PullRequestNotFound, &subject))?;
        if data["repository"]["pullRequest"].is_null() {
            return Err(err!(PullRequestNotFound, subject));
        }
        let mut files = first.map_err(|e| not_found_as(e, ErrorCode::PullRequestNotFound, &subject))?;
        let changed = data["repository"]["pullRequest"]["changedFiles"]
            .as_u64()
            .unwrap_or(files.len() as u64);
        let pages = (changed.div_ceil(100) as u32).clamp(1, FILE_PAGES);
        let more_pages = files.len() == 100 && pages > 1;
        let viewed_page = data["repository"]["pullRequest"]["files"]["pageInfo"].clone();
        let (rest, extra) = join(
            async {
                if !more_pages {
                    return Ok(Vec::new());
                }
                try_join_all((2..=pages).map(|page| self.files_page(account, repo, number, page))).await
            },
            self.viewed_after(account, repo, number, viewed_page),
        )
        .await;
        files.extend(rest?.into_iter().flatten());
        let mut detail = parse_detail(&data, files, changed > u64::from(FILE_PAGES) * 100);
        apply_viewed(&mut detail.files, extra?);
        Ok(detail)
    }

    /// Marque un fichier « vu » (ou plus) pour le relecteur ; `pr_id` : `id` du détail.
    pub async fn set_file_viewed(&self, account: &GitHubAccount, pr_id: &str, path: &str, viewed: bool) -> Result<()> {
        let mutation = if viewed {
            "markFileAsViewed"
        } else {
            "unmarkFileAsViewed"
        };
        let query = format!(
            "mutation($pr: ID!, $path: String!) {{ {mutation}(input: {{pullRequestId: $pr, path: $path}}) {{ clientMutationId }} }}"
        );
        self.graphql_data(account, &query, json!({ "pr": pr_id, "path": path }), None)
            .await?;
        Ok(())
    }

    /// Envoie une revue d'un bloc. Approuver (ou refuser) sa propre PR :
    /// [`ErrorCode::OwnPullRequest`] (GitHub le dit dans `errors[]` d'un 422).
    pub async fn submit_review(
        &self,
        account: &GitHubAccount,
        repo: &RepoRef,
        number: u64,
        review: &ReviewSubmission,
    ) -> Result<()> {
        let path = format!("{}/pulls/{number}/reviews", repo.path());
        let url = endpoint(&account.api_url(), &path, &[])?;
        let reply = self
            .rest(account, Method::POST, url, Some(&review_body(review)))
            .await?;
        if reply.status.as_u16() == 422 && reply.text.contains("your own pull request") {
            return Err(Error::new(ErrorCode::OwnPullRequest).detail(api_message(&reply.text)));
        }
        checked(account, reply).map_err(|e| not_found_as(e, ErrorCode::PullRequestNotFound, repo.number(number)))?;
        Ok(())
    }

    /// Répond dans un fil de revue ; `thread_id` : `id` du fil.
    pub async fn reply_thread(&self, account: &GitHubAccount, thread_id: &str, body: &str) -> Result<PrComment> {
        if body.trim().is_empty() {
            return Err(Error::invalid_input("body"));
        }
        const Q: &str = r#"mutation($thread: ID!, $body: String!) {
  addPullRequestReviewThreadReply(input: {pullRequestReviewThreadId: $thread, body: $body}) {
    comment { id body createdAt url author { login avatarUrl } }
  }
}"#;
        let data = self
            .graphql_data(account, Q, json!({ "thread": thread_id, "body": body }), None)
            .await?;
        Ok(parse_comment(&data["addPullRequestReviewThreadReply"]["comment"]))
    }

    /// Résout (ou rouvre) un fil ; rend son nouvel état.
    pub async fn resolve_thread(&self, account: &GitHubAccount, thread_id: &str, resolved: bool) -> Result<bool> {
        let mutation = if resolved {
            "resolveReviewThread"
        } else {
            "unresolveReviewThread"
        };
        let query = format!(
            "mutation($thread: ID!) {{ {mutation}(input: {{threadId: $thread}}) {{ thread {{ isResolved }} }} }}"
        );
        let data = self
            .graphql_data(account, &query, json!({ "thread": thread_id }), None)
            .await?;
        Ok(data[mutation]["thread"]["isResolved"].as_bool().unwrap_or(resolved))
    }

    /// Commentaire général sur la conversation d'une PR.
    pub async fn comment_pull_request(
        &self,
        account: &GitHubAccount,
        repo: &RepoRef,
        number: u64,
        body: &str,
    ) -> Result<PrEvent> {
        if body.trim().is_empty() {
            return Err(Error::invalid_input("body"));
        }
        let path = format!("{}/issues/{number}/comments", repo.path());
        let c = self
            .send_json(account, Method::POST, &path, &json!({ "body": body }))
            .await
            .map_err(|e| not_found_as(e, ErrorCode::PullRequestNotFound, repo.number(number)))?;
        Ok(PrEvent {
            id: text(&c["node_id"]).unwrap_or_default(),
            kind: "comment".into(),
            author: text(&c["user"]["login"]).unwrap_or_default(),
            author_avatar: text(&c["user"]["avatar_url"]),
            body: text(&c["body"]).unwrap_or_default(),
            state: None,
            created_at: parse_time(&c["created_at"]),
            url: text(&c["html_url"]),
        })
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// Réponse GraphQL (forme réelle, abrégée) : conversation, revues et fils.
    pub(crate) fn sample() -> Value {
        serde_json::from_str(
            r#"{
            "viewer": { "login": "relecteur" },
            "repository": { "pullRequest": {
                "id": "PR_1", "number": 42, "title": "Pagination", "body": "Ajoute la pagination.",
                "url": "https://github.com/o/r/pull/42", "isDraft": false, "state": "OPEN",
                "headRefName": "feature/pages", "baseRefName": "main", "headRefOid": "abc123",
                "changedFiles": 1, "reviewDecision": "REVIEW_REQUIRED", "viewerDidAuthor": false,
                "author": { "login": "autrice", "avatarUrl": "a" },
                "comments": { "nodes": [
                    { "id": "IC_2", "body": "Merci !", "createdAt": "2026-10-20T12:00:00Z",
                      "url": "u2", "author": { "login": "relecteur" } }
                ] },
                "reviews": { "nodes": [
                    { "id": "R_1", "body": "", "state": "COMMENTED",
                      "submittedAt": "2026-10-20T10:00:00Z", "author": { "login": "x" } },
                    { "id": "R_2", "body": "", "state": "APPROVED",
                      "submittedAt": "2026-10-20T11:00:00Z", "author": { "login": "y" } },
                    { "id": "R_3", "body": "brouillon", "state": "PENDING",
                      "submittedAt": null, "author": { "login": "relecteur" } }
                ] },
                "reviewThreads": { "pageInfo": { "hasNextPage": false }, "nodes": [
                    { "id": "T_1", "isResolved": false, "isOutdated": false, "path": "src/a.ts",
                      "line": 12, "startLine": null, "originalLine": 12, "diffSide": "RIGHT",
                      "viewerCanResolve": true, "viewerCanUnresolve": false, "viewerCanReply": true,
                      "comments": { "nodes": [
                          { "id": "C_1", "body": "Et si la page est vide ?",
                            "createdAt": "2026-10-20T09:00:00Z", "author": { "login": "x" } }
                      ] } },
                    { "id": "T_2", "isResolved": true, "isOutdated": true, "path": "src/b.ts",
                      "line": null, "originalLine": 3, "diffSide": "LEFT",
                      "viewerCanResolve": false, "viewerCanUnresolve": true, "viewerCanReply": true,
                      "comments": { "nodes": [] } }
                ] },
                "latestReviews": { "nodes": [] }, "reviewRequests": { "nodes": [] },
                "commits": { "nodes": [] }
            } }
        }"#,
        )
        .unwrap()
    }

    #[test]
    fn detail_d_une_pr() {
        let files = vec![parse_file(&json!({
            "filename": "src/a.ts", "status": "modified", "additions": 3, "deletions": 1,
            "patch": "@@ -1,2 +1,4 @@\n a\n+b"
        }))];
        let detail = parse_detail(&sample(), files, false);
        assert_eq!(detail.number, 42);
        assert_eq!(detail.head_sha, "abc123");
        assert_eq!(detail.viewer, "relecteur");
        assert!(detail.features.approve);
        // Revue vide sans décision et brouillon écartés ; ordre chronologique.
        let ids: Vec<&str> = detail.events.iter().map(|e| e.id.as_str()).collect();
        assert_eq!(ids, ["R_2", "IC_2"]);
        assert_eq!(detail.events[0].state, Some(ReviewState::Approved));
        assert_eq!(detail.threads.len(), 2);
        assert!(detail.threads[0].can_resolve && !detail.threads[0].outdated);
        assert!(detail.threads[1].outdated && detail.threads[1].resolved);
        assert_eq!(detail.threads[1].side, DiffSide::Left);
        assert_eq!(detail.files[0].viewed, Some(FileViewed::Unviewed));

        // État « vu » : celui de GitHub, « non vu » à défaut ; « modifié depuis » gardé.
        let mut seen = sample();
        seen["repository"]["pullRequest"]["files"] = json!({ "nodes": [
            { "path": "src/a.ts", "viewerViewedState": "VIEWED" },
            { "path": "src/b.ts", "viewerViewedState": "DISMISSED" }
        ]});
        let files = ["src/a.ts", "src/b.ts", "src/c.ts"]
            .map(|f| parse_file(&json!({ "filename": f, "status": "modified" })))
            .to_vec();
        let states: Vec<_> = parse_detail(&seen, files, false)
            .files
            .iter()
            .map(|f| f.viewed)
            .collect();
        assert_eq!(
            states,
            [
                Some(FileViewed::Viewed),
                Some(FileViewed::Dismissed),
                Some(FileViewed::Unviewed)
            ]
        );

        // Sa propre PR : ni approbation ni demande de changements.
        let mut own = sample();
        own["repository"]["pullRequest"]["viewerDidAuthor"] = json!(true);
        let detail = parse_detail(&own, Vec::new(), false);
        assert!(!detail.features.approve && !detail.features.request_changes);
    }

    #[test]
    fn corps_de_la_revue() {
        let comment = |path: &str, line, start_line, side, body: &str| NewReviewComment {
            path: path.into(),
            line,
            start_line,
            side,
            body: body.into(),
        };
        let review = ReviewSubmission {
            event: ReviewEvent::RequestChanges,
            body: "Quelques points.".into(),
            commit_id: "abc123".into(),
            comments: vec![
                comment("src/a.ts", 14, Some(12), DiffSide::Right, "Plage"),
                comment("src/b.ts", 3, Some(3), DiffSide::Left, "Ligne supprimée"),
            ],
        };
        let body = review_body(&review);
        assert_eq!(body["event"], "REQUEST_CHANGES");
        assert_eq!(body["commit_id"], "abc123");
        assert_eq!(body["comments"][0]["start_line"], 12);
        assert_eq!(body["comments"][0]["side"], "RIGHT");
        assert!(body["comments"][1].get("start_line").is_none());
        assert_eq!(body["comments"][1]["side"], "LEFT");
        let approve = review_body(&ReviewSubmission {
            event: ReviewEvent::Approve,
            body: " ".into(),
            commit_id: "abc".into(),
            comments: Vec::new(),
        });
        assert!(approve.get("body").is_none());
    }
}
