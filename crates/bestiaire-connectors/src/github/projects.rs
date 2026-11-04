//! GitHub Projects v2 (GraphQL seulement) : projets d'un dépôt et de son propriétaire,
//! tableau d'un projet (champs, éléments par pages de 100 suivies par curseur), déplacement
//! d'un élément dans une colonne, ajout d'une issue ou d'une PR, création d'un projet.
//! Portées : `read:project` pour lire, `project` pour modifier.
//!
//! Repris de Gitsune ae9906a (`providers/issues.rs` : types ; `github_issues.rs` : projets).
//! Écarts : sans les champs d'Azure DevOps, erreurs codées du kit.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::GitHubApi;
use super::account::GitHubAccount;
use super::issues::{IssueLabel, IssueState, IssueUser, issue_state, label, user};
use super::repos::RepoRef;
use super::util::{nodes, text};
use crate::error::err;
use crate::{Error, Result};

/// Portée qui permet de lire les projets.
pub const READ_PROJECT: &str = "read:project";
/// Portée qui permet de les modifier.
pub const WRITE_PROJECT: &str = "project";
/// Pages d'éléments lues au plus (500 éléments).
const MAX_PROJECT_PAGES: usize = 5;

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ProjectSummary {
    pub id: String,
    pub number: u64,
    pub title: String,
    pub url: String,
    /// Propriétaire (utilisateur ou organisation).
    pub owner: String,
    pub description: Option<String>,
    pub closed: bool,
    /// Projet lié au dépôt (sinon : un projet de son propriétaire).
    pub linked: bool,
    pub items: u64,
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum ProjectFieldKind {
    SingleSelect,
    Iteration,
    #[default]
    Other,
}

/// Option d'un champ à choix unique, ou itération d'un champ « Itération ».
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ProjectOption {
    pub id: String,
    pub name: String,
    /// Couleur nommée de GitHub (`gray`, `blue`, `green`…), à traduire en variable du thème.
    pub color: Option<String>,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ProjectField {
    pub id: String,
    pub name: String,
    pub kind: ProjectFieldKind,
    pub options: Vec<ProjectOption>,
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum ProjectItemKind {
    Issue,
    PullRequest,
    DraftIssue,
    /// Contenu inaccessible avec ce jeton (dépôt privé…).
    #[default]
    Redacted,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ProjectItem {
    pub id: String,
    pub kind: ProjectItemKind,
    pub content_id: Option<String>,
    pub number: Option<u64>,
    pub title: String,
    pub url: Option<String>,
    /// « open », « closed », « merged », « draft » (PR brouillon) ; `None` pour un brouillon.
    pub state: Option<String>,
    /// `propriétaire/nom` du dépôt du contenu.
    pub repository: Option<String>,
    pub labels: Vec<IssueLabel>,
    pub assignees: Vec<IssueUser>,
    /// Option du champ des colonnes (identifiant), `None` : sans statut.
    pub status: Option<String>,
    /// Itération (titre), si le projet a un champ « Itération ».
    pub iteration: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ProjectBoard {
    pub project: ProjectSummary,
    /// Champ qui fait les colonnes : « Status », sinon le premier champ à choix unique.
    pub status_field: Option<ProjectField>,
    pub fields: Vec<ProjectField>,
    pub items: Vec<ProjectItem>,
    /// Le projet a plus d'éléments que ceux chargés.
    pub truncated: bool,
}

/// Place d'une issue dans un projet : l'élément et sa colonne (option du champ « Status »).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct IssueProjectItem {
    pub item_id: String,
    pub project_id: String,
    pub project_number: u64,
    pub project_title: String,
    pub project_url: String,
    pub status: Option<String>,
}

/// Déplacement d'un élément : nouvelle option du champ (`None` : retirer la valeur).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ProjectItemMove {
    pub project_id: String,
    pub item_id: String,
    pub field_id: String,
    #[serde(default)]
    pub option_id: Option<String>,
}

/* ── Conversion ───────────────────────────────────────────────────────────── */

const PROJECT_FIELDS: &str = r#"
fragment ProjectFields on ProjectV2 {
  id number title url closed shortDescription
  itemCount: items { totalCount }
  owner { ... on User { login } ... on Organization { login } }
}"#;

fn parse_project(n: &Value, linked: bool) -> ProjectSummary {
    ProjectSummary {
        id: text(&n["id"]).unwrap_or_default(),
        number: n["number"].as_u64().unwrap_or(0),
        title: text(&n["title"]).unwrap_or_default(),
        url: text(&n["url"]).unwrap_or_default(),
        owner: text(&n["owner"]["login"]).unwrap_or_default(),
        description: text(&n["shortDescription"]).filter(|d| !d.is_empty()),
        closed: n["closed"].as_bool().unwrap_or(false),
        linked,
        items: n["itemCount"]["totalCount"].as_u64().unwrap_or(0),
    }
}

/// Projets liés au dépôt, puis ceux de son propriétaire (sans doublon) ; ouverts d'abord.
pub(crate) fn parse_projects(repository: &Value) -> Vec<ProjectSummary> {
    let mut out: Vec<ProjectSummary> = nodes(&repository["projectsV2"])
        .map(|n| parse_project(n, true))
        .collect();
    for n in nodes(&repository["owner"]["projectsV2"]) {
        let project = parse_project(n, false);
        if !out.iter().any(|p| p.id == project.id) {
            out.push(project);
        }
    }
    out.retain(|p| !p.id.is_empty());
    // Tri stable : l'ordre de l'API (mise à jour récente) est gardé dans chaque groupe.
    out.sort_by_key(|p| (p.closed, !p.linked));
    out
}

pub(crate) fn parse_issue_projects(items: &Value) -> Vec<IssueProjectItem> {
    nodes(items)
        .filter(|n| n["project"]["id"].is_string())
        .map(|n| IssueProjectItem {
            item_id: text(&n["id"]).unwrap_or_default(),
            project_id: text(&n["project"]["id"]).unwrap_or_default(),
            project_number: n["project"]["number"].as_u64().unwrap_or(0),
            project_title: text(&n["project"]["title"]).unwrap_or_default(),
            project_url: text(&n["project"]["url"]).unwrap_or_default(),
            status: text(&n["fieldValueByName"]["name"]),
        })
        .collect()
}

pub(crate) fn parse_field(n: &Value) -> Option<ProjectField> {
    let id = text(&n["id"])?;
    let option = |o: &Value| ProjectOption {
        id: text(&o["id"]).unwrap_or_default(),
        name: text(&o["name"]).or_else(|| text(&o["title"])).unwrap_or_default(),
        color: text(&o["color"]).map(|c| c.to_ascii_lowercase()),
        description: text(&o["description"]).filter(|d| !d.is_empty()),
    };
    let list = |v: &Value| v.as_array().cloned().unwrap_or_default();
    let (kind, options) = match n["__typename"].as_str() {
        Some("ProjectV2SingleSelectField") => (
            ProjectFieldKind::SingleSelect,
            list(&n["options"]).iter().map(option).collect(),
        ),
        Some("ProjectV2IterationField") => {
            let config = &n["configuration"];
            let all = list(&config["iterations"])
                .into_iter()
                .chain(list(&config["completedIterations"]));
            (ProjectFieldKind::Iteration, all.map(|o| option(&o)).collect())
        }
        _ => (ProjectFieldKind::Other, Vec::new()),
    };
    Some(ProjectField {
        id,
        name: text(&n["name"]).unwrap_or_default(),
        kind,
        options,
    })
}

/// Champ des colonnes : le champ à choix unique « Status » (quelle que soit la casse), sinon
/// le premier champ à choix unique.
pub fn status_field(fields: &[ProjectField]) -> Option<ProjectField> {
    let single = || fields.iter().filter(|f| f.kind == ProjectFieldKind::SingleSelect);
    single()
        .find(|f| f.name.eq_ignore_ascii_case("status"))
        .or_else(|| single().next())
        .cloned()
}

pub(crate) fn parse_item(n: &Value, status_field: Option<&str>) -> ProjectItem {
    let content = &n["content"];
    let kind = match content["__typename"].as_str() {
        Some("Issue") => ProjectItemKind::Issue,
        Some("PullRequest") => ProjectItemKind::PullRequest,
        Some("DraftIssue") => ProjectItemKind::DraftIssue,
        _ => ProjectItemKind::Redacted,
    };
    let state = match kind {
        ProjectItemKind::Issue => Some(match issue_state(&content["issueState"]) {
            IssueState::Open => "open".to_owned(),
            IssueState::Closed => "closed".to_owned(),
        }),
        ProjectItemKind::PullRequest => Some(match content["prState"].as_str() {
            Some("MERGED") => "merged".to_owned(),
            Some("CLOSED") => "closed".to_owned(),
            _ if content["isDraft"].as_bool() == Some(true) => "draft".to_owned(),
            _ => "open".to_owned(),
        }),
        _ => None,
    };
    let mut status = None;
    let mut iteration = None;
    for value in nodes(&n["fieldValues"]) {
        match value["__typename"].as_str() {
            Some("ProjectV2ItemFieldSingleSelectValue")
                if status_field.is_some() && value["field"]["id"].as_str() == status_field =>
            {
                status = text(&value["optionId"]);
            }
            Some("ProjectV2ItemFieldIterationValue") if iteration.is_none() => {
                iteration = text(&value["title"]);
            }
            _ => {}
        }
    }
    ProjectItem {
        id: text(&n["id"]).unwrap_or_default(),
        kind,
        content_id: text(&content["id"]),
        number: content["number"].as_u64(),
        title: text(&content["title"]).unwrap_or_default(),
        url: text(&content["url"]),
        state,
        repository: text(&content["repository"]["nameWithOwner"]),
        labels: nodes(&content["labels"]).map(label).collect(),
        assignees: nodes(&content["assignees"]).filter_map(user).collect(),
        status,
        iteration,
    }
}

const BOARD_QUERY: &str = r#"
query($id: ID!, $after: String) {
  node(id: $id) {
    ... on ProjectV2 {
      ...ProjectFields
      fields(first: 50) {
        nodes {
          __typename
          ... on ProjectV2FieldCommon { id name }
          ... on ProjectV2SingleSelectField { options { id name color description } }
          ... on ProjectV2IterationField { configuration { iterations { id title } completedIterations { id title } } }
        }
      }
      items(first: 100, after: $after) {
        pageInfo { hasNextPage endCursor }
        nodes {
          id isArchived
          fieldValues(first: 30) {
            nodes {
              __typename
              ... on ProjectV2ItemFieldSingleSelectValue { optionId field { ... on ProjectV2FieldCommon { id } } }
              ... on ProjectV2ItemFieldIterationValue { title field { ... on ProjectV2FieldCommon { id } } }
            }
          }
          content {
            __typename
            ... on Issue {
              id number title url issueState: state stateReason
              repository { nameWithOwner }
              labels(first: 10) { nodes { name color description } }
              assignees(first: 5) { nodes { login avatarUrl } }
            }
            ... on PullRequest {
              id number title url prState: state isDraft
              repository { nameWithOwner }
              labels(first: 10) { nodes { name color description } }
              assignees(first: 5) { nodes { login avatarUrl } }
            }
            ... on DraftIssue { id title assignees(first: 5) { nodes { login avatarUrl } } }
          }
        }
      }
    }
  }
}"#;

impl GitHubApi {
    /// Projets liés au dépôt et ceux de son propriétaire (personne ou organisation).
    pub async fn projects(&self, account: &GitHubAccount, repo: &RepoRef) -> Result<Vec<ProjectSummary>> {
        let list =
            "projectsV2(first: 50, orderBy: {field: UPDATED_AT, direction: DESC}) { nodes { ...ProjectFields } }";
        let gql = format!(
            "query($owner: String!, $name: String!) {{
              repository(owner: $owner, name: $name) {{
                {list}
                owner {{ ... on User {{ {list} }} ... on Organization {{ {list} }} }}
              }}
            }}{PROJECT_FIELDS}"
        );
        let data = self
            .graphql_data(
                account,
                &gql,
                json!({ "owner": repo.owner, "name": repo.name }),
                Some(READ_PROJECT),
            )
            .await?;
        Ok(parse_projects(&data["repository"]))
    }

    /// Tableau d'un projet : champs, champ des colonnes et éléments non archivés (pages de
    /// 100 suivies par curseur, 500 au plus).
    pub async fn project_board(&self, account: &GitHubAccount, project_id: &str) -> Result<ProjectBoard> {
        let gql = format!("{BOARD_QUERY}{PROJECT_FIELDS}");
        let mut board = ProjectBoard::default();
        let mut after: Option<String> = None;
        for page in 0..MAX_PROJECT_PAGES {
            let variables = json!({ "id": project_id, "after": after });
            let data = self.graphql_data(account, &gql, variables, Some(READ_PROJECT)).await?;
            let node = &data["node"];
            if node["id"].is_null() {
                return Err(err!(NotFound, project_id));
            }
            if page == 0 {
                board.project = parse_project(node, false);
                board.fields = nodes(&node["fields"]).filter_map(parse_field).collect();
                board.status_field = status_field(&board.fields);
            }
            let status = board.status_field.as_ref().map(|f| f.id.as_str());
            board.items.extend(
                nodes(&node["items"])
                    .filter(|n| n["isArchived"].as_bool() != Some(true))
                    .map(|n| parse_item(n, status)),
            );
            let info = &node["items"]["pageInfo"];
            if info["hasNextPage"].as_bool() != Some(true) {
                return Ok(board);
            }
            after = text(&info["endCursor"]);
        }
        board.truncated = true;
        Ok(board)
    }

    /// Change la colonne d'un élément (option du champ), ou retire sa valeur.
    pub async fn move_project_item(&self, account: &GitHubAccount, target: &ProjectItemMove) -> Result<()> {
        let (gql, variables) = match &target.option_id {
            Some(option) => (
                r#"mutation($project: ID!, $item: ID!, $field: ID!, $option: String!) {
  updateProjectV2ItemFieldValue(input: {projectId: $project, itemId: $item, fieldId: $field, value: {singleSelectOptionId: $option}}) { projectV2Item { id } }
}"#,
                json!({ "project": target.project_id, "item": target.item_id, "field": target.field_id, "option": option }),
            ),
            None => (
                r#"mutation($project: ID!, $item: ID!, $field: ID!) {
  clearProjectV2ItemFieldValue(input: {projectId: $project, itemId: $item, fieldId: $field}) { projectV2Item { id } }
}"#,
                json!({ "project": target.project_id, "item": target.item_id, "field": target.field_id }),
            ),
        };
        self.graphql_data(account, gql, variables, Some(WRITE_PROJECT)).await?;
        Ok(())
    }

    /// Ajoute une issue ou une PR (`content_id` : son identifiant global) à un projet ; rend
    /// l'identifiant du nouvel élément.
    pub async fn add_to_project(&self, account: &GitHubAccount, project_id: &str, content_id: &str) -> Result<String> {
        const Q: &str = r#"mutation($project: ID!, $content: ID!) {
  addProjectV2ItemById(input: {projectId: $project, contentId: $content}) { item { id } }
}"#;
        let data = self
            .graphql_data(
                account,
                Q,
                json!({ "project": project_id, "content": content_id }),
                Some(WRITE_PROJECT),
            )
            .await?;
        Ok(text(&data["addProjectV2ItemById"]["item"]["id"]).unwrap_or_default())
    }

    /// Crée un projet chez le propriétaire du dépôt, lié au dépôt. GitHub lui donne d'office un
    /// champ « Status » (Todo, In Progress, Done).
    pub async fn create_project(&self, account: &GitHubAccount, repo: &RepoRef, title: &str) -> Result<ProjectSummary> {
        if title.trim().is_empty() {
            return Err(Error::invalid_input("title"));
        }
        const IDS: &str = r#"query($owner: String!, $name: String!) {
  repository(owner: $owner, name: $name) { id owner { id } }
}"#;
        let ids = self
            .graphql_data(account, IDS, json!({ "owner": repo.owner, "name": repo.name }), None)
            .await?;
        let (Some(repository), Some(owner)) = (text(&ids["repository"]["id"]), text(&ids["repository"]["owner"]["id"]))
        else {
            return Err(err!(NotFound, repo.to_string()));
        };
        let gql = format!(
            "mutation($owner: ID!, $repository: ID!, $title: String!) {{
              createProjectV2(input: {{ownerId: $owner, repositoryId: $repository, title: $title}}) {{
                projectV2 {{ ...ProjectFields }}
              }}
            }}{PROJECT_FIELDS}"
        );
        let variables = json!({ "owner": owner, "repository": repository, "title": title.trim() });
        let data = self.graphql_data(account, &gql, variables, Some(WRITE_PROJECT)).await?;
        Ok(parse_project(&data["createProjectV2"]["projectV2"], true))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn projets_lies_puis_du_proprietaire() {
        let repository = json!({
            "projectsV2": { "nodes": [{ "id": "P1", "number": 1, "title": "Feuille de route", "closed": false }] },
            "owner": { "projectsV2": { "nodes": [
                { "id": "P1", "number": 1, "title": "Feuille de route", "closed": false },
                { "id": "P2", "number": 2, "title": "Ancien", "closed": true },
                { "id": "P3", "number": 3, "title": "Équipe", "closed": false }
            ] } }
        });
        let ids: Vec<String> = parse_projects(&repository).into_iter().map(|p| p.id).collect();
        assert_eq!(ids, ["P1", "P3", "P2"]);
    }

    #[test]
    fn tableau() {
        let fields: Vec<ProjectField> = [
            json!({ "__typename": "ProjectV2Field", "id": "F0", "name": "Title" }),
            json!({ "__typename": "ProjectV2SingleSelectField", "id": "F1", "name": "Priorité",
                    "options": [{ "id": "o1", "name": "Haute", "color": "RED" }] }),
            json!({ "__typename": "ProjectV2SingleSelectField", "id": "F2", "name": "Status",
                    "options": [{ "id": "s1", "name": "Todo", "color": "GRAY", "description": "" }] }),
            json!({ "__typename": "ProjectV2IterationField", "id": "F3", "name": "Sprint",
                    "configuration": { "iterations": [{ "id": "i2", "title": "Sprint 2" }],
                                       "completedIterations": [{ "id": "i1", "title": "Sprint 1" }] } }),
        ]
        .iter()
        .filter_map(parse_field)
        .collect();
        let status = status_field(&fields).unwrap();
        assert_eq!(status.id, "F2");
        assert_eq!(status.options[0].color.as_deref(), Some("gray"));
        assert_eq!(fields[3].options.len(), 2);

        let item = parse_item(
            &json!({
                "id": "I1",
                "fieldValues": { "nodes": [
                    { "__typename": "ProjectV2ItemFieldSingleSelectValue", "optionId": "o1", "field": { "id": "F1" } },
                    { "__typename": "ProjectV2ItemFieldSingleSelectValue", "optionId": "s1", "field": { "id": "F2" } },
                    { "__typename": "ProjectV2ItemFieldIterationValue", "title": "Sprint 2", "field": { "id": "F3" } }
                ] },
                "content": { "__typename": "PullRequest", "id": "PR_1", "number": 4, "title": "x",
                             "prState": "OPEN", "isDraft": true, "repository": { "nameWithOwner": "o/r" } }
            }),
            Some("F2"),
        );
        assert_eq!(item.kind, ProjectItemKind::PullRequest);
        assert_eq!(item.state.as_deref(), Some("draft"));
        assert_eq!(item.status.as_deref(), Some("s1"));
        assert_eq!(item.iteration.as_deref(), Some("Sprint 2"));
        assert_eq!(
            parse_item(&json!({ "id": "I2", "content": null }), None).kind,
            ProjectItemKind::Redacted
        );
    }
}
