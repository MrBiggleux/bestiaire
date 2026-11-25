//! GitHub Actions : exécutions de workflows, leurs jobs et le journal texte d'un job (pour le
//! moteur de logs de Baku, `bestiaire-logparse`). Portée : `repo` (dépôt privé) ou la
//! permission « Actions : lecture » d'un jeton à granularité fine.
//!
//! Le journal d'un job (`GET /actions/jobs/{id}/logs`) répond par une redirection vers un
//! stockage de GitHub (adresse signée, valable une minute) : `bestiaire-net` la suit (internet
//! public seulement) et reqwest y retire l'en-tête `Authorization`. Chaque ligne commence par
//! son horodatage (`2026-10-20T09:00:00.1234567Z `) ; les séquences ANSI sont gardées.
//!
//! Artefacts : liste du dépôt (avec la branche et le commit de leur exécution, pour retrouver
//! ceux d'une branche en une requête), artefacts d'une exécution, archive zip téléchargée avec
//! une limite de taille (même redirection que les journaux). Gitsune y cherche le fichier
//! SARIF produit par la CI quand GitHub Advanced Security n'est pas activé sur le dépôt.
//!
//! Nouveau dans la suite (Gitsune n'affiche que l'état des vérifications d'une PR).

use bestiaire_net::reqwest::{Method, header};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::GitHubApi;
use super::account::GitHubAccount;
use super::http::{checked, not_found_as};
use super::repos::RepoRef;
use super::util::{UnixTime, array, parse_time, text};
use crate::atlassian::endpoint;
use crate::{ErrorCode, Result};

/// Exécutions lues au plus (pages de 100).
const MAX_RUNS: usize = 1000;
/// Pages de jobs lues au plus (une matrice dépasse rarement 100 jobs).
const JOB_PAGES: usize = 5;
/// Taille maximale d'un journal gardé en mémoire : au-delà, la fin est gardée (c'est là
/// qu'est l'erreur).
pub const MAX_LOG_BYTES: usize = 32 * 1024 * 1024;

/// Exécution d'un workflow.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkflowRun {
    pub id: u64,
    /// Nom du workflow.
    pub name: String,
    /// Titre affiché par GitHub (message du commit, titre de la PR…).
    pub display_title: String,
    pub workflow_id: u64,
    pub run_number: u64,
    pub run_attempt: u64,
    /// `queued`, `in_progress`, `completed`, `waiting`, `requested`, `pending`.
    pub status: String,
    /// `success`, `failure`, `cancelled`, `skipped`, `timed_out`, `action_required`,
    /// `neutral`, `stale`, `startup_failure` ; `None` tant qu'elle n'est pas terminée.
    pub conclusion: Option<String>,
    /// Déclencheur : `push`, `pull_request`, `workflow_dispatch`, `schedule`…
    pub event: String,
    pub branch: Option<String>,
    pub head_sha: String,
    pub actor: Option<String>,
    pub url: String,
    pub created_at: UnixTime,
    pub updated_at: UnixTime,
    pub started_at: Option<UnixTime>,
}

/// Étape d'un job.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JobStep {
    pub number: u64,
    pub name: String,
    pub status: String,
    pub conclusion: Option<String>,
    pub started_at: Option<UnixTime>,
    pub completed_at: Option<UnixTime>,
}

/// Job d'une exécution.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkflowJob {
    pub id: u64,
    pub run_id: u64,
    pub name: String,
    pub status: String,
    pub conclusion: Option<String>,
    pub started_at: Option<UnixTime>,
    pub completed_at: Option<UnixTime>,
    pub url: String,
    pub runner_name: Option<String>,
    pub labels: Vec<String>,
    pub steps: Vec<JobStep>,
}

/// Filtre des exécutions (tous les champs facultatifs).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct RunFilter {
    /// Workflow : identifiant numérique ou nom de fichier (`ci.yml`).
    pub workflow: Option<String>,
    pub branch: Option<String>,
    pub event: Option<String>,
    /// Statut ou conclusion (`in_progress`, `failure`…).
    pub status: Option<String>,
    /// Utilisateur qui a déclenché l'exécution.
    pub actor: Option<String>,
    /// Commit (`head_sha`).
    pub head_sha: Option<String>,
    /// Nombre maximal d'exécutions (100 par défaut, 1 000 au plus).
    pub limit: Option<usize>,
}

/// Exécutions, nombre total et troncature.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RunList {
    pub items: Vec<WorkflowRun>,
    pub total: u64,
    pub truncated: bool,
}

/// Artefact d'une exécution (archive zip chez GitHub).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Artifact {
    pub id: u64,
    pub name: String,
    /// Taille de l'archive, en octets.
    pub size: u64,
    /// Expiré (90 jours par défaut) : il ne se télécharge plus.
    pub expired: bool,
    pub created_at: Option<UnixTime>,
    pub expires_at: Option<UnixTime>,
    /// Exécution qui l'a produit, sa branche et son commit.
    pub run_id: Option<u64>,
    pub branch: Option<String>,
    pub head_sha: Option<String>,
}

/// Artefacts et troncature (plafond de pages atteint).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArtifactList {
    pub items: Vec<Artifact>,
    pub truncated: bool,
}

/// Journal texte d'un job.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JobLog {
    pub job_id: u64,
    pub text: String,
    /// Début coupé : le journal dépassait [`MAX_LOG_BYTES`].
    pub truncated: bool,
}

fn time(value: &Value) -> Option<UnixTime> {
    Some(parse_time(value)).filter(|t| *t > 0)
}

/// Artefact tel que le rend l'API (`workflow_run` : exécution, branche et commit).
pub fn parse_artifact(a: &Value) -> Artifact {
    let run = &a["workflow_run"];
    Artifact {
        id: a["id"].as_u64().unwrap_or_default(),
        name: text(&a["name"]).unwrap_or_default(),
        size: a["size_in_bytes"].as_u64().unwrap_or_default(),
        expired: a["expired"].as_bool().unwrap_or(false),
        created_at: time(&a["created_at"]),
        expires_at: time(&a["expires_at"]),
        run_id: run["id"].as_u64(),
        branch: text(&run["head_branch"]),
        head_sha: text(&run["head_sha"]),
    }
}

pub fn parse_run(r: &Value) -> WorkflowRun {
    WorkflowRun {
        id: r["id"].as_u64().unwrap_or_default(),
        name: text(&r["name"]).unwrap_or_default(),
        display_title: text(&r["display_title"]).unwrap_or_default(),
        workflow_id: r["workflow_id"].as_u64().unwrap_or_default(),
        run_number: r["run_number"].as_u64().unwrap_or_default(),
        run_attempt: r["run_attempt"].as_u64().unwrap_or(1),
        status: text(&r["status"]).unwrap_or_default(),
        conclusion: text(&r["conclusion"]),
        event: text(&r["event"]).unwrap_or_default(),
        branch: text(&r["head_branch"]),
        head_sha: text(&r["head_sha"]).unwrap_or_default(),
        actor: text(&r["triggering_actor"]["login"]).or_else(|| text(&r["actor"]["login"])),
        url: text(&r["html_url"]).unwrap_or_default(),
        created_at: parse_time(&r["created_at"]),
        updated_at: parse_time(&r["updated_at"]),
        started_at: time(&r["run_started_at"]),
    }
}

pub fn parse_job(j: &Value) -> WorkflowJob {
    WorkflowJob {
        id: j["id"].as_u64().unwrap_or_default(),
        run_id: j["run_id"].as_u64().unwrap_or_default(),
        name: text(&j["name"]).unwrap_or_default(),
        status: text(&j["status"]).unwrap_or_default(),
        conclusion: text(&j["conclusion"]),
        started_at: time(&j["started_at"]),
        completed_at: time(&j["completed_at"]),
        url: text(&j["html_url"]).unwrap_or_default(),
        runner_name: text(&j["runner_name"]).filter(|r| !r.is_empty()),
        labels: array(&j["labels"]).filter_map(text).collect(),
        steps: array(&j["steps"])
            .map(|s| JobStep {
                number: s["number"].as_u64().unwrap_or_default(),
                name: text(&s["name"]).unwrap_or_default(),
                status: text(&s["status"]).unwrap_or_default(),
                conclusion: text(&s["conclusion"]),
                started_at: time(&s["started_at"]),
                completed_at: time(&s["completed_at"]),
            })
            .collect(),
    }
}

/// Garde la fin d'un journal trop long, coupée au début d'une ligne.
fn keep_tail(text: String, max: usize) -> (String, bool) {
    if text.len() <= max {
        return (text, false);
    }
    let mut start = text.len() - max;
    while !text.is_char_boundary(start) {
        start += 1;
    }
    let start = text[start..].find('\n').map_or(start, |i| start + i + 1);
    (text[start..].to_owned(), true)
}

impl GitHubApi {
    /// Exécutions d'un dépôt (ou d'un workflow), les plus récentes d'abord.
    pub async fn workflow_runs(&self, account: &GitHubAccount, repo: &RepoRef, filter: &RunFilter) -> Result<RunList> {
        let path = match filter.workflow.as_deref().map(str::trim).filter(|w| !w.is_empty()) {
            // Nom de fichier ou identifiant : un seul segment d'adresse.
            Some(workflow)
                if workflow
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-')) =>
            {
                format!("{}/actions/workflows/{workflow}/runs", repo.path())
            }
            Some(workflow) => return Err(crate::Error::invalid_input("workflow").detail(workflow)),
            None => format!("{}/actions/runs", repo.path()),
        };
        let mut query: Vec<(&str, &str)> = Vec::new();
        for (name, value) in [
            ("branch", &filter.branch),
            ("event", &filter.event),
            ("status", &filter.status),
            ("actor", &filter.actor),
            ("head_sha", &filter.head_sha),
        ] {
            if let Some(value) = value.as_deref().filter(|v| !v.trim().is_empty()) {
                query.push((name, value));
            }
        }
        let limit = filter.limit.unwrap_or(100).clamp(1, MAX_RUNS);
        let pages = limit.div_ceil(super::http::PER_PAGE);
        let pages = self
            .list(account, &path, &query, Some("workflow_runs"), pages)
            .await
            .map_err(|e| not_found_as(e, ErrorCode::NotFound, repo.to_string()))?;
        let items: Vec<WorkflowRun> = pages.items.iter().take(limit).map(parse_run).collect();
        let total = pages.total.unwrap_or(pages.items.len() as u64).max(items.len() as u64);
        Ok(RunList {
            truncated: pages.truncated || total > items.len() as u64,
            items,
            total,
        })
    }

    pub async fn workflow_run(&self, account: &GitHubAccount, repo: &RepoRef, run_id: u64) -> Result<WorkflowRun> {
        let body = self
            .get(account, &format!("{}/actions/runs/{run_id}", repo.path()), &[])
            .await
            .map_err(|e| not_found_as(e, ErrorCode::NotFound, format!("{repo}/actions/runs/{run_id}")))?;
        Ok(parse_run(&body))
    }

    /// Jobs d'une exécution (dernière tentative), étapes comprises.
    pub async fn run_jobs(&self, account: &GitHubAccount, repo: &RepoRef, run_id: u64) -> Result<Vec<WorkflowJob>> {
        let path = format!("{}/actions/runs/{run_id}/jobs", repo.path());
        let pages = self
            .list(account, &path, &[("filter", "latest")], Some("jobs"), JOB_PAGES)
            .await
            .map_err(|e| not_found_as(e, ErrorCode::NotFound, format!("{repo}/actions/runs/{run_id}")))?;
        Ok(pages.items.iter().map(parse_job).collect())
    }

    /// Artefacts du dépôt, les plus récents d'abord ; `name` : ce nom seulement. Chacun porte
    /// la branche de son exécution : ceux d'une branche se retrouvent sans une requête par
    /// exécution.
    pub async fn artifacts(
        &self,
        account: &GitHubAccount,
        repo: &RepoRef,
        name: Option<&str>,
        max_pages: usize,
    ) -> Result<ArtifactList> {
        let path = format!("{}/actions/artifacts", repo.path());
        let query: Vec<(&str, &str)> = name
            .filter(|n| !n.trim().is_empty())
            .map(|n| ("name", n))
            .into_iter()
            .collect();
        let pages = self
            .list(account, &path, &query, Some("artifacts"), max_pages)
            .await
            .map_err(|e| not_found_as(e, ErrorCode::NotFound, repo.to_string()))?;
        Ok(ArtifactList {
            items: pages.items.iter().map(parse_artifact).collect(),
            truncated: pages.truncated,
        })
    }

    /// Artefacts d'une exécution.
    pub async fn run_artifacts(&self, account: &GitHubAccount, repo: &RepoRef, run_id: u64) -> Result<Vec<Artifact>> {
        let path = format!("{}/actions/runs/{run_id}/artifacts", repo.path());
        let pages = self
            .list(account, &path, &[], Some("artifacts"), JOB_PAGES)
            .await
            .map_err(|e| not_found_as(e, ErrorCode::NotFound, format!("{repo}/actions/runs/{run_id}")))?;
        Ok(pages.items.iter().map(parse_artifact).collect())
    }

    /// Archive zip d'un artefact, `max_bytes` octets au plus ([`ErrorCode::TooLarge`] au-delà,
    /// sans tout lire). Un artefact expiré : erreur `api` (410) ; inconnu : `notFound`.
    pub async fn download_artifact(
        &self,
        account: &GitHubAccount,
        repo: &RepoRef,
        artifact_id: u64,
        max_bytes: usize,
    ) -> Result<Vec<u8>> {
        let path = format!("{}/actions/artifacts/{artifact_id}/zip", repo.path());
        let subject = format!("{repo}/actions/artifacts/{artifact_id}");
        self.download(account, &path, max_bytes, &subject)
            .await
            .map_err(|e| not_found_as(e, ErrorCode::NotFound, subject.clone()))
    }

    /// Journal texte d'un job (fin gardée au-delà de [`MAX_LOG_BYTES`]). Un job pas encore
    /// commencé ou dont le journal a expiré (90 jours par défaut) : `notFound`.
    pub async fn job_log(&self, account: &GitHubAccount, repo: &RepoRef, job_id: u64) -> Result<JobLog> {
        let url = endpoint(
            &account.api_url(),
            &format!("{}/actions/jobs/{job_id}/logs", repo.path()),
            &[],
        )?;
        let reply = self
            .execute(
                account,
                |client| {
                    super::http::authorize(account, client.request(Method::GET, url))
                        .header(header::ACCEPT, "application/vnd.github+json")
                        .header("X-GitHub-Api-Version", super::http::API_VERSION)
                },
                false,
            )
            .await?;
        let reply = checked(account, reply)
            .map_err(|e| not_found_as(e, ErrorCode::NotFound, format!("{repo}/actions/jobs/{job_id}")))?;
        let (text, truncated) = keep_tail(reply.text, MAX_LOG_BYTES);
        Ok(JobLog {
            job_id,
            text,
            truncated,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn executions_et_jobs() {
        let run = parse_run(&json!({
            "id": 30433642, "name": "CI", "display_title": "fix: pagination", "workflow_id": 159038,
            "run_number": 562, "run_attempt": 2, "status": "completed", "conclusion": "failure",
            "event": "pull_request", "head_branch": "feature/pages", "head_sha": "acb5820",
            "actor": { "login": "octocat" }, "triggering_actor": { "login": "relecteur" },
            "html_url": "https://github.com/o/r/actions/runs/30433642",
            "created_at": "2026-10-01T10:00:00Z", "updated_at": "2026-10-01T10:05:00Z",
            "run_started_at": "2026-10-01T10:00:00Z"
        }));
        assert_eq!(run.conclusion.as_deref(), Some("failure"));
        assert_eq!(run.actor.as_deref(), Some("relecteur"));
        assert_eq!(run.started_at, Some(1_790_848_800));
        let value = serde_json::to_value(&run).unwrap();
        assert_eq!(value["displayTitle"], "fix: pagination");

        let job = parse_job(&json!({
            "id": 399444496, "run_id": 30433642, "name": "build (ubuntu-latest)", "status": "in_progress",
            "conclusion": null, "started_at": "2026-10-01T10:00:10Z", "completed_at": null,
            "html_url": "u", "runner_name": "", "labels": ["ubuntu-latest"],
            "steps": [{ "number": 1, "name": "Set up job", "status": "completed", "conclusion": "success" }]
        }));
        assert_eq!(job.conclusion, None);
        assert_eq!(job.completed_at, None);
        assert_eq!(job.runner_name, None);
        assert_eq!(job.steps[0].conclusion.as_deref(), Some("success"));
    }

    #[test]
    fn fin_du_journal_gardee() {
        let (text, cut) = keep_tail("début\nmilieu\nfin\n".into(), 9);
        assert!(cut);
        assert_eq!(text, "fin\n");
        let (text, cut) = keep_tail("court".into(), 9);
        assert!(!cut);
        assert_eq!(text, "court");
        // Jamais au milieu d'un caractère.
        let (text, _) = keep_tail("ééé\nà".into(), 4);
        assert_eq!(text, "à");
    }
}
