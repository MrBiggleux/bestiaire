//! Issues : lecture par GraphQL (recherche, détail avec commentaires et PR liées, titres de
//! plusieurs numéros en une requête à alias), écriture par REST (création, modification,
//! commentaire). Portées : `repo` (ou la permission « Issues » d'un jeton à granularité fine).
//!
//! Repris de Gitsune ae9906a (`providers/issues.rs` : types ; `github_issues.rs` : requêtes et
//! conversions). Écarts : sans les champs des autres hébergeurs (`workItemType`,
//! `stateName`), erreurs codées du kit (`issueNotFound` : `owner/repo#42`).

use bestiaire_net::reqwest::Method;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::GitHubApi;
use super::account::GitHubAccount;
use super::http::not_found_as;
use super::projects::{IssueProjectItem, READ_PROJECT, parse_issue_projects};
use super::pulls::PrFilter;
use super::repos::RepoRef;
use super::util::{UnixTime, array, nodes, parse_time, text};
use crate::error::err;
use crate::{Error, ErrorCode, Result};

/// Résultats d'une recherche d'issues par défaut (les plus récemment modifiées).
pub const SEARCH_LIMIT: u32 = 50;
/// Plafond de la recherche de GitHub : au-delà, elle ne rend plus rien.
pub const MAX_SEARCH: u32 = 1_000;
/// Résultats par requête de la recherche (maximum de GitHub).
const SEARCH_PAGE: u32 = 100;
/// Numéros par requête de titres (un alias chacun).
pub const MAX_TITLES: usize = 50;

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct IssueUser {
    pub login: String,
    pub avatar_url: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct IssueLabel {
    pub name: String,
    /// Couleur de GitHub, en hexadécimal sans `#` (donnée, pas une couleur du thème).
    pub color: String,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum IssueState {
    #[default]
    Open,
    Closed,
}

/// Raison de la fermeture (ou de la réouverture) d'une issue.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum IssueStateReason {
    Completed,
    NotPlanned,
    Reopened,
    Duplicate,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Issue {
    /// Identifiant global (nœud GraphQL) : sert à l'ajout à un projet.
    pub id: String,
    pub number: u64,
    pub title: String,
    pub state: IssueState,
    pub state_reason: Option<IssueStateReason>,
    pub author: Option<IssueUser>,
    pub labels: Vec<IssueLabel>,
    pub assignees: Vec<IssueUser>,
    pub comments: u64,
    pub milestone: Option<String>,
    pub url: String,
    pub created_at: UnixTime,
    pub updated_at: UnixTime,
    pub closed_at: Option<UnixTime>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct IssueComment {
    pub id: String,
    pub author: Option<IssueUser>,
    pub body: String,
    pub url: String,
    pub created_at: UnixTime,
}

/// Pull request liée à une issue (qui la mentionne ou la fermera).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LinkedPullRequest {
    pub number: u64,
    pub title: String,
    pub url: String,
    /// « open », « merged », « closed ».
    pub state: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct IssueDetail {
    pub issue: Issue,
    pub body: String,
    pub comments: Vec<IssueComment>,
    pub linked_pull_requests: Vec<LinkedPullRequest>,
    pub projects: Vec<IssueProjectItem>,
    /// Projets illisibles (portée `read:project` absente…) : le reste du détail est là.
    pub projects_error: Option<Error>,
}

/// Issues à lister : état, étiquettes (toutes requises), filtres « moi », texte libre.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct IssueQuery {
    pub state: PrFilter,
    pub labels: Vec<String>,
    pub assigned_to_me: bool,
    pub created_by_me: bool,
    pub search: String,
    /// Personne assignée (identifiant GitHub) ; ignoré s'il n'est pas valide.
    pub assignee: Option<String>,
    /// Jalon (titre).
    pub milestone: Option<String>,
    /// Résultats voulus : [`SEARCH_LIMIT`] par défaut, [`MAX_SEARCH`] au plus (pages de 100).
    pub limit: Option<u32>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct IssueList {
    pub items: Vec<Issue>,
    /// Nombre total de résultats (la liste est limitée aux plus récents).
    pub total: u64,
    /// Identifiant du compte connecté (« Assignées à moi »).
    pub viewer: Option<String>,
}

/// Choix possibles pour les sélecteurs : étiquettes du dépôt et personnes assignables.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct IssueMeta {
    pub labels: Vec<IssueLabel>,
    pub assignees: Vec<IssueUser>,
    pub viewer: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct NewIssue {
    pub title: String,
    pub body: String,
    pub labels: Vec<String>,
    pub assignees: Vec<String>,
}

/// Modification d'une issue : seuls les champs présents changent.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct IssueUpdate {
    pub title: Option<String>,
    pub body: Option<String>,
    pub state: Option<IssueState>,
    pub state_reason: Option<IssueStateReason>,
    pub labels: Option<Vec<String>>,
    pub assignees: Option<Vec<String>>,
}

/// Titre et état d'une issue (ou d'une pull request) citée dans un texte.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct IssueTitle {
    pub number: u64,
    pub title: String,
    /// « open », « closed », « merged » (pull request fusionnée).
    pub state: String,
    /// Le numéro désigne une pull request (même numérotation que les issues).
    pub pull_request: bool,
    pub url: String,
}

/* ── Conversion ───────────────────────────────────────────────────────────── */

pub(crate) fn user(value: &Value) -> Option<IssueUser> {
    Some(IssueUser {
        login: text(&value["login"])?,
        avatar_url: text(&value["avatarUrl"]).or_else(|| text(&value["avatar_url"])),
    })
}

pub(crate) fn label(value: &Value) -> IssueLabel {
    IssueLabel {
        name: text(&value["name"]).unwrap_or_default(),
        color: text(&value["color"]).unwrap_or_else(|| "8b949e".into()),
        description: text(&value["description"]).filter(|d| !d.is_empty()),
    }
}

/// Raison d'état : GraphQL (`NOT_PLANNED`) ou REST (`not_planned`).
fn state_reason(value: &Value) -> Option<IssueStateReason> {
    match value.as_str()?.to_ascii_lowercase().as_str() {
        "completed" => Some(IssueStateReason::Completed),
        "not_planned" => Some(IssueStateReason::NotPlanned),
        "reopened" => Some(IssueStateReason::Reopened),
        "duplicate" => Some(IssueStateReason::Duplicate),
        _ => None,
    }
}

pub(crate) fn issue_state(value: &Value) -> IssueState {
    if value.as_str().is_some_and(|s| s.eq_ignore_ascii_case("closed")) {
        IssueState::Closed
    } else {
        IssueState::Open
    }
}

/// État d'une pull request GraphQL : « open », « merged », « closed ».
pub(crate) fn pr_state(value: &Value) -> String {
    match value.as_str() {
        Some("MERGED") => "merged",
        Some("CLOSED") => "closed",
        _ => "open",
    }
    .into()
}

/// Issue d'une réponse GraphQL (voir `ISSUE_FIELDS`).
pub fn parse_issue(n: &Value) -> Issue {
    Issue {
        id: text(&n["id"]).unwrap_or_default(),
        number: n["number"].as_u64().unwrap_or(0),
        title: text(&n["title"]).unwrap_or_default(),
        state: issue_state(&n["state"]),
        state_reason: state_reason(&n["stateReason"]),
        author: user(&n["author"]),
        labels: nodes(&n["labels"]).map(label).collect(),
        assignees: nodes(&n["assignees"]).filter_map(user).collect(),
        comments: n["commentCount"]["totalCount"].as_u64().unwrap_or(0),
        milestone: text(&n["milestone"]["title"]),
        url: text(&n["url"]).unwrap_or_default(),
        created_at: parse_time(&n["createdAt"]),
        updated_at: parse_time(&n["updatedAt"]),
        closed_at: Some(parse_time(&n["closedAt"])).filter(|t| *t > 0),
    }
}

/// Issue d'une réponse REST (création, modification).
pub fn parse_rest_issue(n: &Value) -> Issue {
    Issue {
        id: text(&n["node_id"]).unwrap_or_default(),
        number: n["number"].as_u64().unwrap_or(0),
        title: text(&n["title"]).unwrap_or_default(),
        state: issue_state(&n["state"]),
        state_reason: state_reason(&n["state_reason"]),
        author: user(&n["user"]),
        labels: array(&n["labels"]).map(label).collect(),
        assignees: array(&n["assignees"]).filter_map(user).collect(),
        comments: n["comments"].as_u64().unwrap_or(0),
        milestone: text(&n["milestone"]["title"]),
        url: text(&n["html_url"]).unwrap_or_default(),
        created_at: parse_time(&n["created_at"]),
        updated_at: parse_time(&n["updated_at"]),
        closed_at: Some(parse_time(&n["closed_at"])).filter(|t| *t > 0),
    }
}

fn parse_comment(n: &Value) -> IssueComment {
    IssueComment {
        id: text(&n["id"]).or_else(|| text(&n["node_id"])).unwrap_or_default(),
        author: user(&n["author"]).or_else(|| user(&n["user"])),
        body: text(&n["body"]).unwrap_or_default(),
        url: text(&n["url"]).or_else(|| text(&n["html_url"])).unwrap_or_default(),
        created_at: Some(parse_time(&n["createdAt"]))
            .filter(|t| *t > 0)
            .unwrap_or_else(|| parse_time(&n["created_at"])),
    }
}

/// PR liées d'après la chronologie (références croisées, liens « fermera »), sans doublon.
pub(crate) fn linked_pull_requests(timeline: &Value) -> Vec<LinkedPullRequest> {
    let mut out: Vec<LinkedPullRequest> = Vec::new();
    for event in nodes(timeline) {
        let pr = if event["source"]["number"].is_u64() {
            &event["source"]
        } else {
            &event["subject"]
        };
        let Some(number) = pr["number"].as_u64() else {
            continue;
        };
        if out.iter().any(|p| p.number == number) {
            continue;
        }
        out.push(LinkedPullRequest {
            number,
            title: text(&pr["title"]).unwrap_or_default(),
            url: text(&pr["url"]).unwrap_or_default(),
            state: pr_state(&pr["state"]),
        });
    }
    out
}

/// Recherche GitHub : `repo:o/n is:issue is:open label:"bug" assignee:@me … sort:updated-desc`.
pub fn search_query(repo: &RepoRef, q: &IssueQuery) -> String {
    let mut parts = vec![format!("repo:{repo}"), "is:issue".to_owned()];
    match q.state {
        PrFilter::Open => parts.push("is:open".into()),
        PrFilter::Closed => parts.push("is:closed".into()),
        PrFilter::All => {}
    }
    for name in &q.labels {
        let name = name.replace('"', "");
        if !name.trim().is_empty() {
            parts.push(format!("label:\"{name}\""));
        }
    }
    if q.assigned_to_me {
        parts.push("assignee:@me".into());
    }
    if q.created_by_me {
        parts.push("author:@me".into());
    }
    // Identifiant GitHub : lettres, chiffres et tirets seulement (rien d'autre n'entre dans la requête).
    if let Some(login) = q
        .assignee
        .as_deref()
        .map(str::trim)
        .filter(|l| !l.is_empty() && l.len() <= 39 && l.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'))
    {
        parts.push(format!("assignee:{login}"));
    }
    if let Some(milestone) = q.milestone.as_deref().map(|m| m.replace('"', "")) {
        if !milestone.trim().is_empty() {
            parts.push(format!("milestone:\"{}\"", milestone.trim()));
        }
    }
    let search = q.search.trim();
    if !search.is_empty() {
        parts.push(search.to_owned());
    }
    parts.push("sort:updated-desc".into());
    parts.join(" ")
}

/// Titres d'une réponse à alias (`i12: issueOrPullRequest(…)`), par numéro croissant.
pub(crate) fn parse_titles(repository: &Value) -> Vec<IssueTitle> {
    let Some(map) = repository.as_object() else {
        return Vec::new();
    };
    let mut titles: Vec<IssueTitle> = map
        .values()
        .filter(|n| n.is_object())
        .map(|n| IssueTitle {
            number: n["number"].as_u64().unwrap_or(0),
            title: text(&n["title"]).unwrap_or_default(),
            state: n["state"].as_str().unwrap_or("open").to_ascii_lowercase(),
            pull_request: n["__typename"].as_str() == Some("PullRequest"),
            url: text(&n["url"]).unwrap_or_default(),
        })
        .filter(|t| t.number > 0)
        .collect();
    titles.sort_by_key(|t| t.number);
    titles
}

/// Corps REST d'une modification : seuls les champs présents.
pub fn update_body(update: &IssueUpdate) -> Value {
    let mut body = serde_json::Map::new();
    if let Some(title) = &update.title {
        body.insert("title".into(), json!(title));
    }
    if let Some(text) = &update.body {
        body.insert("body".into(), json!(text));
    }
    if let Some(state) = update.state {
        let state = match state {
            IssueState::Open => "open",
            IssueState::Closed => "closed",
        };
        body.insert("state".into(), json!(state));
    }
    if let Some(reason) = update.state_reason {
        let reason = match reason {
            IssueStateReason::Completed => "completed",
            IssueStateReason::NotPlanned => "not_planned",
            IssueStateReason::Reopened => "reopened",
            IssueStateReason::Duplicate => "duplicate",
        };
        body.insert("state_reason".into(), json!(reason));
    }
    if let Some(labels) = &update.labels {
        body.insert("labels".into(), json!(labels));
    }
    if let Some(assignees) = &update.assignees {
        body.insert("assignees".into(), json!(assignees));
    }
    Value::Object(body)
}

/* ── Requêtes ─────────────────────────────────────────────────────────────── */

const ISSUE_FIELDS: &str = r#"
fragment IssueFields on Issue {
  id number title url state stateReason createdAt updatedAt closedAt
  author { login avatarUrl }
  labels(first: 20) { nodes { name color description } }
  assignees(first: 10) { nodes { login avatarUrl } }
  commentCount: comments { totalCount }
  milestone { title }
}"#;

impl GitHubApi {
    /// Issues d'un dépôt selon `q` (recherche GitHub, les plus récemment modifiées d'abord), avec
    /// le nombre total de résultats et le compte connecté. `q.limit` : [`SEARCH_LIMIT`] par
    /// défaut, jusqu'à [`MAX_SEARCH`] par pages de 100 (curseur), jamais une requête par issue.
    pub async fn issues(&self, account: &GitHubAccount, repo: &RepoRef, q: &IssueQuery) -> Result<IssueList> {
        let limit = q.limit.unwrap_or(SEARCH_LIMIT).clamp(1, MAX_SEARCH) as usize;
        let query = search_query(repo, q);
        let mut list = IssueList::default();
        let mut after: Option<String> = None;
        loop {
            let first = (limit - list.items.len()).min(SEARCH_PAGE as usize);
            let gql = format!(
                "query($q: String!, $after: String) {{
                  viewer {{ login }}
                  search(type: ISSUE, query: $q, first: {first}, after: $after) {{
                    issueCount
                    pageInfo {{ hasNextPage endCursor }}
                    nodes {{ ... on Issue {{ ...IssueFields }} }}
                  }}
                }}{ISSUE_FIELDS}"
            );
            let data = self
                .graphql_data(account, &gql, json!({ "q": query, "after": after }), None)
                .await?;
            let search = &data["search"];
            list.total = search["issueCount"].as_u64().unwrap_or(0);
            if list.viewer.is_none() {
                list.viewer = text(&data["viewer"]["login"]);
            }
            list.items
                .extend(nodes(search).filter(|n| n["number"].is_u64()).map(parse_issue));
            after = text(&search["pageInfo"]["endCursor"]);
            if search["pageInfo"]["hasNextPage"].as_bool() != Some(true) || after.is_none() || list.items.len() >= limit
            {
                break;
            }
        }
        list.items.truncate(limit);
        Ok(list)
    }

    /// Titres d'issues ou de pull requests : une seule requête, un alias par numéro (au plus
    /// [`MAX_TITLES`]). Un numéro inconnu donne une erreur `NOT_FOUND` pour son alias
    /// seulement : les autres restent lus (données partielles).
    pub async fn issue_titles(
        &self,
        account: &GitHubAccount,
        repo: &RepoRef,
        numbers: &[u64],
    ) -> Result<Vec<IssueTitle>> {
        let mut numbers: Vec<u64> = numbers.iter().copied().filter(|n| *n > 0).collect();
        numbers.sort_unstable();
        numbers.dedup();
        numbers.truncate(MAX_TITLES);
        if numbers.is_empty() {
            return Ok(Vec::new());
        }
        let fields: String = numbers
            .iter()
            .map(|n| {
                format!(
                    "i{n}: issueOrPullRequest(number: {n}) {{ __typename \
                     ... on Issue {{ number title url state }} \
                     ... on PullRequest {{ number title url state }} }} "
                )
            })
            .collect();
        let gql = format!(
            "query($owner: String!, $name: String!) {{ repository(owner: $owner, name: $name) {{ {fields}}} }}"
        );
        let reply = self
            .graphql(account, &gql, json!({ "owner": repo.owner, "name": repo.name }))
            .await?;
        let repository = &reply.data["repository"];
        if repository.is_null() {
            let error = super::http::graphql_error(account, &reply.errors, None)
                .unwrap_or_else(|| err!(NotFound, account.label()));
            return Err(not_found_as(error, ErrorCode::NotFound, repo.to_string()));
        }
        Ok(parse_titles(repository))
    }

    /// Détail d'une issue : corps, 100 derniers commentaires, PR liées, et ses projets (lus à
    /// part : sans la portée `read:project`, le reste du détail reste lisible).
    pub async fn issue(&self, account: &GitHubAccount, repo: &RepoRef, number: u64) -> Result<IssueDetail> {
        let gql = format!(
            "query($owner: String!, $name: String!, $number: Int!) {{
              repository(owner: $owner, name: $name) {{
                issue(number: $number) {{
                  ...IssueFields
                  body
                  comments(last: 100) {{ nodes {{ id body url createdAt author {{ login avatarUrl }} }} }}
                  timelineItems(first: 50, itemTypes: [CROSS_REFERENCED_EVENT, CONNECTED_EVENT]) {{
                    nodes {{
                      ... on CrossReferencedEvent {{ source {{ ... on PullRequest {{ number title url state }} }} }}
                      ... on ConnectedEvent {{ subject {{ ... on PullRequest {{ number title url state }} }} }}
                    }}
                  }}
                }}
              }}
            }}{ISSUE_FIELDS}"
        );
        let variables = json!({ "owner": repo.owner, "name": repo.name, "number": number });
        let data = self
            .graphql_data(account, &gql, variables, None)
            .await
            .map_err(|e| not_found_as(e, ErrorCode::IssueNotFound, repo.number(number)))?;
        let n = &data["repository"]["issue"];
        if n.is_null() {
            return Err(err!(IssueNotFound, repo.number(number)));
        }
        let mut detail = IssueDetail {
            issue: parse_issue(n),
            body: text(&n["body"]).unwrap_or_default(),
            comments: nodes(&n["comments"]).map(parse_comment).collect(),
            linked_pull_requests: linked_pull_requests(&n["timelineItems"]),
            ..Default::default()
        };
        match self.issue_projects(account, &detail.issue.id).await {
            Ok(projects) => detail.projects = projects,
            Err(error) => detail.projects_error = Some(error),
        }
        Ok(detail)
    }

    async fn issue_projects(&self, account: &GitHubAccount, id: &str) -> Result<Vec<IssueProjectItem>> {
        const Q: &str = r#"
query($id: ID!) {
  node(id: $id) {
    ... on Issue {
      projectItems(first: 20) {
        nodes {
          id
          project { id number title url }
          fieldValueByName(name: "Status") { ... on ProjectV2ItemFieldSingleSelectValue { name } }
        }
      }
    }
  }
}"#;
        let data = self
            .graphql_data(account, Q, json!({ "id": id }), Some(READ_PROJECT))
            .await?;
        Ok(parse_issue_projects(&data["node"]["projectItems"]))
    }

    /// Étiquettes du dépôt et personnes assignables (sélecteurs d'une issue).
    pub async fn issue_meta(&self, account: &GitHubAccount, repo: &RepoRef) -> Result<IssueMeta> {
        const Q: &str = r#"
query($owner: String!, $name: String!) {
  viewer { login }
  repository(owner: $owner, name: $name) {
    labels(first: 100, orderBy: {field: NAME, direction: ASC}) { nodes { name color description } }
    assignableUsers(first: 100) { nodes { login avatarUrl } }
  }
}"#;
        let data = self
            .graphql_data(account, Q, json!({ "owner": repo.owner, "name": repo.name }), None)
            .await?;
        let repository = &data["repository"];
        Ok(IssueMeta {
            labels: nodes(&repository["labels"]).map(label).collect(),
            assignees: nodes(&repository["assignableUsers"]).filter_map(user).collect(),
            viewer: text(&data["viewer"]["login"]),
        })
    }

    pub async fn create_issue(&self, account: &GitHubAccount, repo: &RepoRef, issue: &NewIssue) -> Result<Issue> {
        if issue.title.trim().is_empty() {
            return Err(Error::invalid_input("title"));
        }
        let body = json!({
            "title": issue.title.trim(),
            "body": issue.body,
            "labels": issue.labels,
            "assignees": issue.assignees,
        });
        let created = self
            .send_json(account, Method::POST, &format!("{}/issues", repo.path()), &body)
            .await?;
        Ok(parse_rest_issue(&created))
    }

    pub async fn update_issue(
        &self,
        account: &GitHubAccount,
        repo: &RepoRef,
        number: u64,
        update: &IssueUpdate,
    ) -> Result<Issue> {
        let path = format!("{}/issues/{number}", repo.path());
        let updated = self
            .send_json(account, Method::PATCH, &path, &update_body(update))
            .await
            .map_err(|e| not_found_as(e, ErrorCode::IssueNotFound, repo.number(number)))?;
        Ok(parse_rest_issue(&updated))
    }

    /// Commentaire sur une issue (ou sur la conversation d'une pull request : même API).
    pub async fn comment_issue(
        &self,
        account: &GitHubAccount,
        repo: &RepoRef,
        number: u64,
        body: &str,
    ) -> Result<IssueComment> {
        if body.trim().is_empty() {
            return Err(Error::invalid_input("body"));
        }
        let path = format!("{}/issues/{number}/comments", repo.path());
        let created = self
            .send_json(account, Method::POST, &path, &json!({ "body": body }))
            .await
            .map_err(|e| not_found_as(e, ErrorCode::IssueNotFound, repo.number(number)))?;
        Ok(parse_comment(&created))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recherche() {
        let repo = RepoRef::parse("o/r").unwrap();
        let q = IssueQuery {
            state: PrFilter::Open,
            labels: vec!["bug".into(), "a \"b\"".into(), " ".into()],
            assigned_to_me: true,
            search: " plantage ".into(),
            ..Default::default()
        };
        assert_eq!(
            search_query(&repo, &q),
            "repo:o/r is:issue is:open label:\"bug\" label:\"a b\" assignee:@me plantage sort:updated-desc"
        );
        // Personne et jalon ; un identifiant invalide n'entre pas dans la requête.
        let q = IssueQuery {
            state: PrFilter::All,
            assignee: Some("zoe-dev".into()),
            milestone: Some("v1 \"bêta\"".into()),
            ..Default::default()
        };
        assert_eq!(
            search_query(&repo, &q),
            "repo:o/r is:issue assignee:zoe-dev milestone:\"v1 bêta\" sort:updated-desc"
        );
        let q = IssueQuery {
            assignee: Some("x repo:autre/depot".into()),
            ..Default::default()
        };
        assert!(!search_query(&repo, &q).contains("autre"));
    }

    #[test]
    fn issues_rest_et_graphql() {
        let rest = parse_rest_issue(&json!({
            "node_id": "I_1", "number": 7, "title": "Plantage", "state": "closed",
            "state_reason": "not_planned", "user": { "login": "alice", "avatar_url": "a" },
            "labels": [{ "name": "bug", "color": "d73a4a" }], "assignees": [], "comments": 2,
            "html_url": "https://github.com/o/r/issues/7", "created_at": "2026-10-01T10:00:00Z",
            "closed_at": "2026-10-02T10:00:00Z"
        }));
        assert_eq!(rest.state, IssueState::Closed);
        assert_eq!(rest.state_reason, Some(IssueStateReason::NotPlanned));
        assert_eq!(rest.created_at, 1_790_848_800);
        assert_eq!(rest.labels[0].color, "d73a4a");
        let value = serde_json::to_value(&rest).unwrap();
        assert_eq!(value["stateReason"], "not-planned");
        assert_eq!(value["author"]["avatarUrl"], "a");

        let timeline = json!({ "nodes": [
            { "source": { "number": 9, "title": "Corrige", "url": "u", "state": "MERGED" } },
            { "subject": { "number": 9, "title": "Corrige", "url": "u", "state": "MERGED" } },
            { "source": {} }
        ]});
        let linked = linked_pull_requests(&timeline);
        assert_eq!(linked.len(), 1);
        assert_eq!(linked[0].state, "merged");
    }

    #[test]
    fn modification_partielle() {
        let body = update_body(&IssueUpdate {
            state: Some(IssueState::Closed),
            state_reason: Some(IssueStateReason::Completed),
            labels: Some(vec![]),
            ..Default::default()
        });
        assert_eq!(
            body,
            json!({ "state": "closed", "state_reason": "completed", "labels": [] })
        );
    }
}
