//! Tableaux Scrum et Kanban d'un projet (API Agile de Jira Software).

use serde::Serialize;
use serde_json::Value;

use super::{JiraConnector, JiraIssue, JiraSite};
use crate::Result;
use crate::error::err;

/// Tickets par page de l'API Agile (son maximum habituel).
const AGILE_PAGE: usize = 50;
/// Plafond d'un tableau affiché.
const MAX_BOARD_ISSUES: usize = 500;
/// Kanban : les tickets terminés depuis plus longtemps ne sont plus affichés, comme dans Jira.
const KANBAN_JQL: &str = "statusCategory != Done OR updated >= -14d";

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JiraBoardInfo {
    pub id: u64,
    pub name: String,
    /// `scrum`, `kanban` ou `simple`.
    pub kind: String,
    pub project: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BoardColumn {
    pub name: String,
    pub issues: Vec<JiraIssue>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Sprint {
    pub id: u64,
    pub name: String,
    pub end_date: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JiraBoard {
    pub id: u64,
    pub name: String,
    pub kind: String,
    /// Tableau Scrum : sprint actif (`None` s'il n'y en a pas).
    pub sprint: Option<Sprint>,
    /// Colonnes de la configuration du tableau, dans l'ordre de Jira.
    pub columns: Vec<BoardColumn>,
    pub truncated: bool,
}

fn board_info(json: &Value) -> Option<JiraBoardInfo> {
    Some(JiraBoardInfo {
        id: json["id"].as_u64()?,
        name: json["name"].as_str()?.to_owned(),
        kind: json["type"].as_str().unwrap_or("kanban").to_owned(),
        project: json["location"]["projectKey"]
            .as_str()
            .or_else(|| json["location"]["displayName"].as_str())
            .map(str::to_owned),
    })
}

/// Identifiants de statut de chaque colonne : un ticket va dans la colonne de son statut.
fn columns_of(config: &Value) -> Vec<(String, Vec<String>)> {
    config["columnConfig"]["columns"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|column| {
            let statuses = column["statuses"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|s| match &s["id"] {
                    Value::String(id) => Some(id.clone()),
                    Value::Number(id) => Some(id.to_string()),
                    _ => None,
                })
                .collect();
            Some((column["name"].as_str()?.to_owned(), statuses))
        })
        .collect()
}

impl JiraConnector {
    /// Tableaux d'un projet (clé ou identifiant), ou tous ceux visibles sans projet.
    pub async fn boards(&self, project: Option<&str>, site_id: Option<&str>) -> Result<Vec<JiraBoardInfo>> {
        let site = self.site(site_id)?;
        let mut params = vec![("maxResults", "50")];
        let project = project.map(str::trim).filter(|p| !p.is_empty());
        if let Some(project) = project {
            params.push(("projectKeyOrId", project));
        }
        let json = self.get(&site, "/rest/agile/1.0/board", &params).await?;
        Ok(json["values"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(board_info)
            .collect())
    }

    /// Tickets bruts d'un point d'accès Agile paginé par `startAt`.
    async fn agile_issues(&self, site: &JiraSite, path: &str, jql: Option<&str>) -> Result<(Vec<Value>, bool)> {
        let mut found: Vec<Value> = Vec::new();
        loop {
            let start_at = found.len().to_string();
            let page = AGILE_PAGE.to_string();
            let mut params = vec![
                ("startAt", start_at.as_str()),
                ("maxResults", page.as_str()),
                ("fields", super::issue::LIST_FIELDS),
            ];
            if let Some(jql) = jql {
                params.push(("jql", jql));
            }
            let body = self.get(site, path, &params).await?;
            let issues = body["issues"].as_array().cloned().unwrap_or_default();
            let received = issues.len();
            found.extend(issues);
            let total = body["total"].as_u64().unwrap_or(0) as usize;
            if received == 0 || found.len() >= total {
                return Ok((found, false));
            }
            if found.len() >= MAX_BOARD_ISSUES {
                return Ok((found, true));
            }
        }
    }

    /// Tableau : colonnes de sa configuration et tickets (du sprint actif pour Scrum).
    pub async fn board(&self, board_id: u64, site_id: Option<&str>) -> Result<JiraBoard> {
        let site = self.site(site_id)?;
        let base = format!("/rest/agile/1.0/board/{board_id}");
        let info = board_info(&self.get(&site, &base, &[]).await?)
            .ok_or_else(|| err!(UnexpectedResponse, site.name.clone()))?;
        let config = self.get(&site, &format!("{base}/configuration"), &[]).await?;
        let columns = columns_of(&config);
        let (sprint, (raw, truncated)) = if info.kind == "scrum" {
            let sprints = self
                .get(&site, &format!("{base}/sprint"), &[("state", "active")])
                .await?;
            let sprint = sprints["values"][0].as_object().and_then(|s| {
                Some(Sprint {
                    id: s.get("id")?.as_u64()?,
                    name: s.get("name")?.as_str()?.to_owned(),
                    end_date: s.get("endDate").and_then(Value::as_str).map(str::to_owned),
                })
            });
            let issues = match &sprint {
                Some(sprint) => {
                    self.agile_issues(&site, &format!("{base}/sprint/{}/issue", sprint.id), None)
                        .await?
                }
                None => (Vec::new(), false),
            };
            (sprint, issues)
        } else {
            (
                None,
                self.agile_issues(&site, &format!("{base}/issue"), Some(KANBAN_JQL))
                    .await?,
            )
        };

        let mut board_columns: Vec<BoardColumn> = columns
            .iter()
            .map(|(name, _)| BoardColumn {
                name: name.clone(),
                issues: Vec::new(),
            })
            .collect();
        for json in &raw {
            let status = match &json["fields"]["status"]["id"] {
                Value::String(id) => id.clone(),
                Value::Number(id) => id.to_string(),
                _ => continue,
            };
            // Statut absent des colonnes : Jira ne l'affiche pas non plus.
            let Some(index) = columns.iter().position(|(_, ids)| ids.contains(&status)) else {
                continue;
            };
            if let Some(issue) = JiraIssue::from_json(json, &site) {
                board_columns[index].issues.push(issue);
            }
        }
        Ok(JiraBoard {
            id: info.id,
            name: info.name,
            kind: info.kind,
            sprint,
            columns: board_columns,
            truncated,
        })
    }
}
