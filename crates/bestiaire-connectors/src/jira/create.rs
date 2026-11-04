//! Projets, types de tickets, création d'un ticket ou d'une sous-tâche, et temps passé
//! (« Log work ») : des écritures toujours demandées par l'utilisateur.
//!
//! - `projects` → projets visibles (`/rest/api/2/project`, commun à Cloud et à l'auto-hébergé) ;
//! - `issue_types` → types de tickets d'un projet (`subtask` : type de sous-tâche) ;
//! - `create_issue` : résumé, description en Markdown (ADF sur Cloud, balisage wiki en
//!   auto-hébergé), ticket parent pour une sous-tâche ; un `POST`, jamais répété, puis le
//!   ticket créé relu. Un champ obligatoire de l'écran de création est signalé
//!   (`invalidInput` de sujet `fields`, détail : les champs), jamais rempli ;
//! - `log_work` : temps passé (`timeSpent` au format de Jira, `1h 30m`, ou `timeSpentSeconds`),
//!   commentaire en Markdown, début facultatif (`started`, sinon maintenant pour Jira).

use bestiaire_net::reqwest::{Method, StatusCode};
use serde::Serialize;
use serde_json::{Value, json};

use super::detail::api;
use super::issue::{Person, person, text};
use super::{Deployment, JiraConnector, JiraIssue, JiraSite, parse_key};
use crate::atlassian::http_error;
use crate::error::err;
use crate::markup::{markdown_to_adf, markdown_to_wiki};
use crate::{Error, Result};

/// Longueur maximale d'un résumé selon Jira.
const SUMMARY_LENGTH: usize = 255;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JiraProject {
    pub id: String,
    pub key: String,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JiraIssueType {
    pub id: String,
    pub name: String,
    /// Type de sous-tâche : le ticket créé exige un parent.
    pub subtask: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JiraWorklog {
    pub id: String,
    pub time_spent_seconds: u64,
    /// Durée telle que Jira l'affiche (`1h 30m`).
    pub time_spent: Option<String>,
    pub started: Option<String>,
    pub author: Option<Person>,
}

/// Ticket à créer.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct NewJiraIssue {
    /// Clé du projet.
    pub project: String,
    pub issue_type_id: String,
    pub summary: String,
    /// Description en Markdown.
    pub description: Option<String>,
    /// Clé du ticket parent (sous-tâche).
    pub parent: Option<String>,
    pub labels: Vec<String>,
}

fn id_of(value: &Value) -> Option<String> {
    match value {
        Value::String(id) => Some(id.clone()),
        Value::Number(id) => Some(id.to_string()),
        _ => None,
    }
}

/// Clé de projet : lettres, chiffres et `_`, commençant par une lettre.
fn project_key(raw: &str) -> Result<String> {
    let key = raw.trim().to_ascii_uppercase();
    let valid = key.chars().next().is_some_and(|c| c.is_ascii_alphabetic())
        && key.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    if valid {
        Ok(key)
    } else {
        Err(Error::invalid_input("project").detail(raw))
    }
}

/// Durée au format de Jira : `2d 4h 30m`, `1.5h`, `45m` (semaines, jours, heures, minutes).
pub fn is_jira_duration(text: &str) -> bool {
    let parts: Vec<&str> = text.split_whitespace().collect();
    !parts.is_empty()
        && parts.iter().all(|part| {
            let Some((number, unit)) = part.split_at_checked(part.len().saturating_sub(1)) else {
                return false;
            };
            matches!(unit, "w" | "d" | "h" | "m")
                && !number.is_empty()
                && number.parse::<f64>().is_ok_and(|n| n > 0.0 && n.is_finite())
        })
}

/// Champs refusés par Jira (`errors` d'un 400) : obligatoires ou invalides.
fn refused_fields(body: &Value) -> Option<Error> {
    let fields: Vec<&str> = body["errors"]
        .as_object()
        .map(|errors| errors.keys().map(String::as_str).collect())
        .unwrap_or_default();
    (!fields.is_empty()).then(|| Error::invalid_input("fields").detail(fields.join(", ")))
}

impl JiraConnector {
    /// Projets visibles par ce compte, triés par clé.
    pub async fn projects(&self, site_id: Option<&str>) -> Result<Vec<JiraProject>> {
        let site = self.site(site_id)?;
        let json = self.get(&site, "/rest/api/2/project", &[]).await?;
        let mut projects: Vec<JiraProject> = json
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|p| {
                Some(JiraProject {
                    id: id_of(&p["id"])?,
                    key: text(&p["key"])?,
                    name: text(&p["name"]).unwrap_or_default(),
                })
            })
            .collect();
        projects.sort_by(|a, b| a.key.cmp(&b.key));
        Ok(projects)
    }

    /// Types de tickets d'un projet (sous-tâches comprises, `subtask`).
    pub async fn issue_types(&self, project: &str, site_id: Option<&str>) -> Result<Vec<JiraIssueType>> {
        let site = self.site(site_id)?;
        let key = project_key(project)?;
        let json = self.get(&site, &format!("/rest/api/2/project/{key}"), &[]).await?;
        Ok(json["issueTypes"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|t| {
                Some(JiraIssueType {
                    id: id_of(&t["id"])?,
                    name: text(&t["name"])?,
                    subtask: t["subtask"] == true,
                })
            })
            .collect())
    }

    fn rich_text(site: &JiraSite, markdown: &str) -> Value {
        match site.deployment {
            Deployment::Cloud => markdown_to_adf(markdown),
            Deployment::Server => Value::String(markdown_to_wiki(markdown)),
        }
    }

    /// Crée un ticket (ou une sous-tâche d'un parent) et rend le ticket créé.
    pub async fn create_issue(&self, new: &NewJiraIssue, site_id: Option<&str>) -> Result<JiraIssue> {
        let site = self.writable(site_id)?;
        let project = project_key(&new.project)?;
        let summary = new.summary.trim().replace(['\r', '\n'], " ");
        if summary.is_empty() || summary.chars().count() > SUMMARY_LENGTH {
            return Err(Error::invalid_input("summary"));
        }
        let type_id = new.issue_type_id.trim();
        if type_id.is_empty() || !type_id.chars().all(|c| c.is_ascii_digit()) {
            return Err(Error::invalid_input("issueTypeId").detail(type_id));
        }
        let mut fields = json!({
            "project": { "key": project },
            "issuetype": { "id": type_id },
            "summary": summary,
        });
        if let Some(markdown) = new.description.as_deref().filter(|d| !d.trim().is_empty()) {
            fields["description"] = Self::rich_text(&site, markdown);
        }
        if let Some(parent) = &new.parent {
            let parent = parse_key(parent).ok_or_else(|| Error::invalid_input("parent").detail(parent))?;
            fields["parent"] = json!({ "key": parent });
        }
        let labels: Vec<&str> = new
            .labels
            .iter()
            .map(|l| l.trim())
            .filter(|l| !l.is_empty() && !l.contains(char::is_whitespace))
            .collect();
        if !labels.is_empty() {
            fields["labels"] = json!(labels);
        }
        let path = format!("{}/issue", api(&site));
        let reply = self
            .write(Method::POST, &site, &path, &json!({ "fields": fields }))
            .await?;
        if reply.status == StatusCode::BAD_REQUEST {
            if let Some(error) = refused_fields(&reply.body) {
                return Err(error);
            }
        }
        if !reply.is_success() {
            return Err(http_error(&site, &reply));
        }
        let key = text(&reply.body["key"]).ok_or_else(|| err!(UnexpectedResponse, site.name.clone()))?;
        self.issue(&site, &key).await
    }

    /// Ajoute du temps passé sur un ticket ; rend l'entrée enregistrée.
    pub async fn log_work(
        &self,
        key: &str,
        spent: &Value,
        comment: Option<&str>,
        started: Option<&str>,
        site_id: Option<&str>,
    ) -> Result<JiraWorklog> {
        let site = self.writable(site_id)?;
        let key = self.key(key)?;
        let mut body = match spent {
            Value::Number(n) => match n.as_u64().filter(|s| *s >= 60) {
                Some(seconds) => json!({ "timeSpentSeconds": seconds }),
                None => return Err(Error::invalid_input("timeSpentSeconds").detail(n)),
            },
            Value::String(text) if is_jira_duration(text.trim()) => json!({ "timeSpent": text.trim() }),
            Value::String(text) => return Err(Error::invalid_input("timeSpent").detail(text)),
            _ => return Err(Error::invalid_input("timeSpent")),
        };
        if let Some(markdown) = comment.filter(|c| !c.trim().is_empty()) {
            body["comment"] = Self::rich_text(&site, markdown);
        }
        if let Some(started) = started.map(str::trim).filter(|s| !s.is_empty()) {
            // `2026-11-03T09:30:00.000+0000` : le seul format accepté par Jira.
            let valid =
                started.len() == 28 && started.as_bytes()[10] == b'T' && matches!(started.as_bytes()[23], b'+' | b'-');
            if !valid {
                return Err(Error::invalid_input("started").detail(started));
            }
            body["started"] = json!(started);
        }
        let path = format!("{}/issue/{key}/worklog", api(&site));
        let reply = self.write(Method::POST, &site, &path, &body).await?;
        if reply.status == StatusCode::NOT_FOUND {
            return Err(err!(IssueNotFound, key));
        }
        if reply.status == StatusCode::BAD_REQUEST {
            if let Some(error) = refused_fields(&reply.body) {
                return Err(error);
            }
        }
        if !reply.is_success() {
            return Err(http_error(&site, &reply));
        }
        let json = &reply.body;
        Ok(JiraWorklog {
            id: id_of(&json["id"]).ok_or_else(|| err!(UnexpectedResponse, site.name.clone()))?,
            time_spent_seconds: json["timeSpentSeconds"].as_u64().unwrap_or_default(),
            time_spent: text(&json["timeSpent"]),
            started: text(&json["started"]),
            author: person(&json["author"]),
        })
    }
}

/// Ticket à créer lu dans l'entrée d'une action.
pub(super) fn new_issue_input(input: &Value) -> Result<NewJiraIssue> {
    let string = |name: &str| input[name].as_str().map(str::to_owned);
    Ok(NewJiraIssue {
        project: string("project").ok_or_else(|| Error::invalid_input("project"))?,
        issue_type_id: match &input["issueTypeId"] {
            Value::String(id) => id.clone(),
            Value::Number(id) => id.to_string(),
            _ => return Err(Error::invalid_input("issueTypeId")),
        },
        summary: string("summary").ok_or_else(|| Error::invalid_input("summary"))?,
        description: string("description"),
        parent: string("parent").filter(|p| !p.trim().is_empty()),
        labels: input["labels"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|l| l.as_str().map(str::to_owned))
            .collect(),
    })
}
