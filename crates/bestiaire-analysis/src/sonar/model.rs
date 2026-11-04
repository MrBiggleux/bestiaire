//! Types des réponses de l'API Web de SonarQube / SonarCloud, lus de façon tolérante (champs
//! anciens et nouveaux : `severity` / `impacts`, `status` / `issueStatus`) et sérialisés en
//! camelCase pour l'interface. Dates telles que les donne le serveur
//! (`2026-10-01T10:00:00+0200`).

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::Severity;

fn text(value: &Value) -> Option<String> {
    value.as_str().map(str::to_owned).filter(|s| !s.is_empty())
}

fn texts(value: &Value) -> Vec<String> {
    value.as_array().into_iter().flatten().filter_map(text).collect()
}

fn number(value: &Value) -> Option<u64> {
    value.as_u64().or_else(|| value.as_str()?.parse().ok())
}

/// Zone d'un fichier (lignes à partir de 1, décalages en caractères dans la ligne).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TextRange {
    pub start_line: u64,
    pub end_line: u64,
    pub start_offset: Option<u64>,
    pub end_offset: Option<u64>,
}

impl TextRange {
    fn parse(value: &Value) -> Option<Self> {
        let start_line = number(&value["startLine"])?;
        Some(Self {
            start_line,
            end_line: number(&value["endLine"]).unwrap_or(start_line),
            start_offset: number(&value["startOffset"]),
            end_offset: number(&value["endOffset"]),
        })
    }
}

/// Impact d'une issue (SonarQube 10.2 et plus) : qualité touchée et sévérité.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Impact {
    /// `SECURITY`, `RELIABILITY`, `MAINTAINABILITY`.
    pub software_quality: String,
    /// `BLOCKER`, `HIGH`, `MEDIUM`, `LOW`, `INFO`.
    pub severity: String,
}

fn impacts(value: &Value) -> Vec<Impact> {
    value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|i| {
            Some(Impact {
                software_quality: text(&i["softwareQuality"])?,
                severity: text(&i["severity"])?,
            })
        })
        .collect()
}

/// Emplacement secondaire d'une issue (étape d'un flux).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IssueLocation {
    pub component: String,
    pub path: Option<String>,
    pub text_range: Option<TextRange>,
    pub message: Option<String>,
}

/// Flux d'une issue : emplacements liés, ou chemin des données (`DATA`) / d'exécution.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IssueFlow {
    pub kind: Option<String>,
    pub description: Option<String>,
    pub locations: Vec<IssueLocation>,
}

/// Composants d'une réponse : clé → chemin dans le projet.
pub(crate) type Paths = HashMap<String, String>;

pub(crate) fn paths(body: &Value) -> Paths {
    body["components"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|c| Some((text(&c["key"])?, text(&c["path"])?)))
        .collect()
}

/// Chemin d'un composant : celui de la liste `components`, sinon la clé sans le projet
/// (`acme:api:src/Program.cs` → `src/Program.cs`).
fn path_of(component: &str, project: Option<&str>, paths: &Paths) -> Option<String> {
    if let Some(path) = paths.get(component) {
        return Some(path.clone());
    }
    match project {
        Some(project) => component.strip_prefix(&format!("{project}:")).map(str::to_owned),
        None => component.rsplit_once(':').map(|(_, path)| path.to_owned()),
    }
    .filter(|p| !p.is_empty())
}

fn flows(value: &Value, project: Option<&str>, paths: &Paths) -> Vec<IssueFlow> {
    value
        .as_array()
        .into_iter()
        .flatten()
        .map(|flow| IssueFlow {
            kind: text(&flow["type"]),
            description: text(&flow["description"]),
            locations: flow["locations"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|l| {
                    let component = text(&l["component"]).unwrap_or_default();
                    IssueLocation {
                        path: path_of(&component, project, paths),
                        component,
                        text_range: TextRange::parse(&l["textRange"]),
                        message: text(&l["msg"]),
                    }
                })
                .collect(),
        })
        .collect()
}

/// Issue (bug, vulnérabilité, mauvaise pratique).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Issue {
    pub key: String,
    /// Règle (`csharpsquid:S2077`).
    pub rule: String,
    /// Sévérité commune : la plus forte des impacts, sinon l'ancienne sévérité.
    pub level: Severity,
    /// Ancienne sévérité (`BLOCKER` … `INFO`), si le serveur la donne.
    pub severity: Option<String>,
    /// `BUG`, `VULNERABILITY`, `CODE_SMELL`.
    #[serde(rename = "type")]
    pub kind: Option<String>,
    pub component: String,
    pub path: Option<String>,
    pub project: Option<String>,
    pub line: Option<u64>,
    pub text_range: Option<TextRange>,
    pub message: String,
    /// `OPEN`, `CONFIRMED`, `REOPENED`, `RESOLVED`, `CLOSED`…
    pub status: Option<String>,
    /// `FALSE-POSITIVE`, `WONTFIX`, `FIXED`, `REMOVED`.
    pub resolution: Option<String>,
    /// État simplifié (10.4 et plus) : `OPEN`, `CONFIRMED`, `ACCEPTED`, `FALSE_POSITIVE`,
    /// `FIXED`.
    pub issue_status: Option<String>,
    pub author: Option<String>,
    pub assignee: Option<String>,
    pub tags: Vec<String>,
    pub effort: Option<String>,
    pub creation_date: Option<String>,
    pub update_date: Option<String>,
    pub impacts: Vec<Impact>,
    pub clean_code_attribute: Option<String>,
    pub flows: Vec<IssueFlow>,
    /// Transitions permises à ce jeton (`accept`, `falsepositive`, `confirm`, `reopen`…).
    pub transitions: Vec<String>,
    /// Actions permises (`assign`, `set_tags`, `comment`…).
    pub actions: Vec<String>,
}

impl Issue {
    pub(crate) fn parse(value: &Value, paths: &Paths) -> Self {
        let project = text(&value["project"]);
        let component = text(&value["component"]).unwrap_or_default();
        let impacts = impacts(&value["impacts"]);
        let severity = text(&value["severity"]);
        let level = impacts
            .iter()
            .map(|i| Severity::from_sonar(&i.severity))
            .max()
            .or_else(|| severity.as_deref().map(Severity::from_sonar))
            .unwrap_or_default();
        Self {
            key: text(&value["key"]).unwrap_or_default(),
            rule: text(&value["rule"]).unwrap_or_default(),
            level,
            severity,
            kind: text(&value["type"]),
            path: path_of(&component, project.as_deref(), paths),
            line: number(&value["line"]),
            text_range: TextRange::parse(&value["textRange"]),
            message: text(&value["message"]).unwrap_or_default(),
            status: text(&value["status"]),
            resolution: text(&value["resolution"]),
            issue_status: text(&value["issueStatus"]),
            author: text(&value["author"]),
            assignee: text(&value["assignee"]),
            tags: texts(&value["tags"]),
            effort: text(&value["effort"]).or_else(|| text(&value["debt"])),
            creation_date: text(&value["creationDate"]),
            update_date: text(&value["updateDate"]),
            impacts,
            clean_code_attribute: text(&value["cleanCodeAttribute"]),
            flows: flows(&value["flows"], project.as_deref(), paths),
            transitions: texts(&value["transitions"]),
            actions: texts(&value["actions"]),
            component,
            project,
        }
    }
}

/// Règle citée par une liste d'issues.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuleSummary {
    pub key: String,
    pub name: Option<String>,
    pub lang: Option<String>,
    pub lang_name: Option<String>,
}

impl RuleSummary {
    pub(crate) fn parse(value: &Value) -> Option<Self> {
        Some(Self {
            key: text(&value["key"])?,
            name: text(&value["name"]),
            lang: text(&value["lang"]),
            lang_name: text(&value["langName"]),
        })
    }
}

/// Issues d'un projet, total annoncé, troncature et règles citées.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IssueList {
    pub items: Vec<Issue>,
    pub total: u64,
    /// Il en restait au-delà de la limite (ou des 10 000 que l'API sait rendre).
    pub truncated: bool,
    pub rules: Vec<RuleSummary>,
}

/// Filtre des issues (`api/issues/search`). Par défaut : issues non résolues, 10 000 au plus.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct IssueQuery {
    /// `false` : seulement les issues ouvertes ; `None` : toutes.
    pub resolved: Option<bool>,
    /// Anciens états (`OPEN`, `CONFIRMED`…).
    pub statuses: Vec<String>,
    /// États simplifiés (10.4 et plus : `OPEN`, `ACCEPTED`, `FALSE_POSITIVE`…).
    pub issue_statuses: Vec<String>,
    /// `BUG`, `VULNERABILITY`, `CODE_SMELL`.
    pub types: Vec<String>,
    /// Anciennes sévérités.
    pub severities: Vec<String>,
    /// Sévérités d'impact (10.2 et plus).
    pub impact_severities: Vec<String>,
    pub rules: Vec<String>,
    pub tags: Vec<String>,
    /// Seulement le nouveau code (période de référence du projet).
    pub in_new_code_period: bool,
    /// Nombre maximal d'issues (10 000 au plus, limite de l'API).
    pub limit: Option<usize>,
}

impl Default for IssueQuery {
    fn default() -> Self {
        Self {
            resolved: Some(false),
            statuses: Vec::new(),
            issue_statuses: Vec::new(),
            types: Vec::new(),
            severities: Vec::new(),
            impact_severities: Vec::new(),
            rules: Vec::new(),
            tags: Vec::new(),
            in_new_code_period: false,
            limit: None,
        }
    }
}

/// Hotspot de sécurité : code sensible à relire.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Hotspot {
    pub key: String,
    pub rule_key: Option<String>,
    pub component: String,
    pub path: Option<String>,
    pub project: Option<String>,
    /// `sql-injection`, `weak-cryptography`…
    pub security_category: Option<String>,
    /// `HIGH`, `MEDIUM`, `LOW`.
    pub vulnerability_probability: Option<String>,
    /// Sévérité commune d'après la probabilité.
    pub level: Severity,
    /// `TO_REVIEW`, `REVIEWED`.
    pub status: Option<String>,
    /// `FIXED`, `SAFE`, `ACKNOWLEDGED`.
    pub resolution: Option<String>,
    pub line: Option<u64>,
    pub text_range: Option<TextRange>,
    pub message: String,
    pub author: Option<String>,
    pub assignee: Option<String>,
    pub creation_date: Option<String>,
    pub update_date: Option<String>,
    pub flows: Vec<IssueFlow>,
}

impl Hotspot {
    pub(crate) fn parse(value: &Value, paths: &Paths) -> Self {
        let project = text(&value["project"]);
        let component = text(&value["component"]).unwrap_or_default();
        let probability = text(&value["vulnerabilityProbability"]);
        Self {
            key: text(&value["key"]).unwrap_or_default(),
            rule_key: text(&value["ruleKey"]).or_else(|| text(&value["rule"]["key"])),
            path: path_of(&component, project.as_deref(), paths),
            security_category: text(&value["securityCategory"]),
            level: probability.as_deref().map(Severity::from_sonar).unwrap_or_default(),
            vulnerability_probability: probability,
            status: text(&value["status"]),
            resolution: text(&value["resolution"]),
            line: number(&value["line"]),
            text_range: TextRange::parse(&value["textRange"]),
            message: text(&value["message"]).unwrap_or_default(),
            author: text(&value["author"]),
            assignee: text(&value["assignee"]),
            creation_date: text(&value["creationDate"]),
            update_date: text(&value["updateDate"]),
            flows: flows(&value["flows"], project.as_deref(), paths),
            component,
            project,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HotspotList {
    pub items: Vec<Hotspot>,
    pub total: u64,
    pub truncated: bool,
}

/// Filtre des hotspots (`api/hotspots/search`). Par défaut : à relire, 10 000 au plus.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct HotspotQuery {
    /// `TO_REVIEW` (par défaut) ou `REVIEWED` ; vide : tous.
    pub status: Option<String>,
    /// Avec `REVIEWED` : `FIXED`, `SAFE`, `ACKNOWLEDGED`.
    pub resolution: Option<String>,
    pub in_new_code_period: bool,
    pub limit: Option<usize>,
}

impl Default for HotspotQuery {
    fn default() -> Self {
        Self {
            status: Some("TO_REVIEW".into()),
            resolution: None,
            in_new_code_period: false,
            limit: None,
        }
    }
}

/// État d'une quality gate ou d'une de ses conditions.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GateStatus {
    Ok,
    Warn,
    Error,
    /// Pas encore calculée (aucune analyse, pas de gate).
    #[default]
    None,
}

impl GateStatus {
    pub(crate) fn parse(value: &Value) -> Self {
        match value.as_str().unwrap_or_default().to_ascii_uppercase().as_str() {
            "OK" => Self::Ok,
            "WARN" => Self::Warn,
            "ERROR" => Self::Error,
            _ => Self::None,
        }
    }
}

/// Condition d'une quality gate.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Condition {
    pub status: GateStatus,
    /// `new_coverage`, `new_reliability_rating`, `new_security_hotspots_reviewed`…
    pub metric_key: String,
    /// `LT`, `GT`.
    pub comparator: Option<String>,
    pub error_threshold: Option<String>,
    pub actual_value: Option<String>,
}

/// Quality gate d'un projet (branche ou PR).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QualityGate {
    pub status: GateStatus,
    pub conditions: Vec<Condition>,
    /// Conditions ignorées (peu de lignes nouvelles).
    pub ignored_conditions: bool,
}

impl QualityGate {
    pub(crate) fn parse(body: &Value) -> Self {
        let gate = &body["projectStatus"];
        Self {
            status: GateStatus::parse(&gate["status"]),
            conditions: gate["conditions"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|c| Condition {
                    status: GateStatus::parse(&c["status"]),
                    metric_key: text(&c["metricKey"]).unwrap_or_default(),
                    comparator: text(&c["comparator"]),
                    error_threshold: text(&c["errorThreshold"]),
                    actual_value: text(&c["actualValue"]),
                })
                .collect(),
            ignored_conditions: gate["ignoredConditions"].as_bool().unwrap_or(false),
        }
    }

    pub fn passed(&self) -> bool {
        matches!(self.status, GateStatus::Ok | GateStatus::Warn)
    }
}

/// État d'une tâche d'analyse du serveur.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum TaskStatus {
    #[default]
    Pending,
    InProgress,
    Success,
    Failed,
    Canceled,
}

impl TaskStatus {
    fn parse(value: &Value) -> Self {
        match value.as_str().unwrap_or_default() {
            "IN_PROGRESS" => Self::InProgress,
            "SUCCESS" => Self::Success,
            "FAILED" => Self::Failed,
            "CANCELED" | "CANCELLED" => Self::Canceled,
            _ => Self::Pending,
        }
    }

    /// Terminée, réussie ou non.
    pub fn is_done(self) -> bool {
        matches!(self, Self::Success | Self::Failed | Self::Canceled)
    }
}

/// Tâche d'analyse (`api/ce/task`) : le rapport envoyé par le scanner, traité par le serveur.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CeTask {
    pub id: String,
    /// `REPORT`…
    pub kind: Option<String>,
    pub component_key: Option<String>,
    pub status: TaskStatus,
    /// Analyse produite (quality gate par `analysisId`).
    pub analysis_id: Option<String>,
    pub error_message: Option<String>,
    pub branch: Option<String>,
    pub pull_request: Option<String>,
    pub submitted_at: Option<String>,
    pub started_at: Option<String>,
    pub executed_at: Option<String>,
    pub execution_time_ms: Option<u64>,
    pub warnings: Vec<String>,
}

impl CeTask {
    pub(crate) fn parse(body: &Value) -> Self {
        let task = &body["task"];
        Self {
            id: text(&task["id"]).unwrap_or_default(),
            kind: text(&task["type"]),
            component_key: text(&task["componentKey"]),
            status: TaskStatus::parse(&task["status"]),
            analysis_id: text(&task["analysisId"]),
            error_message: text(&task["errorMessage"]),
            branch: text(&task["branch"]),
            pull_request: text(&task["pullRequest"]),
            submitted_at: text(&task["submittedAt"]),
            started_at: text(&task["startedAt"]),
            executed_at: text(&task["executedAt"]),
            execution_time_ms: number(&task["executionTimeMs"]),
            warnings: texts(&task["warnings"]),
        }
    }
}

/// Section de la description d'une règle (`root_cause`, `how_to_fix`, `resources`…).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuleSection {
    pub key: String,
    /// HTML.
    pub content: String,
    /// Contexte (cadriciel : `ASP.NET Core`, `Entity Framework`…).
    pub context: Option<String>,
}

/// Règle (`api/rules/show`) : nom, description et sévérité.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuleDetail {
    pub key: String,
    pub repo: Option<String>,
    pub name: String,
    pub lang: Option<String>,
    pub lang_name: Option<String>,
    pub severity: Option<String>,
    #[serde(rename = "type")]
    pub kind: Option<String>,
    /// Description HTML entière (anciens serveurs), sinon celle des sections mises bout à bout.
    pub html_desc: Option<String>,
    pub md_desc: Option<String>,
    pub description_sections: Vec<RuleSection>,
    pub impacts: Vec<Impact>,
    pub clean_code_attribute: Option<String>,
    pub tags: Vec<String>,
}

impl RuleDetail {
    pub(crate) fn parse(body: &Value) -> Option<Self> {
        let rule = &body["rule"];
        let sections: Vec<RuleSection> = rule["descriptionSections"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|s| {
                Some(RuleSection {
                    key: text(&s["key"])?,
                    content: text(&s["content"]).unwrap_or_default(),
                    context: text(&s["context"]["displayName"]),
                })
            })
            .collect();
        let html = text(&rule["htmlDesc"]).or_else(|| {
            (!sections.is_empty()).then(|| {
                sections
                    .iter()
                    .map(|s| s.content.as_str())
                    .collect::<Vec<_>>()
                    .join("\n")
            })
        });
        let mut tags = texts(&rule["sysTags"]);
        tags.extend(texts(&rule["tags"]));
        Some(Self {
            key: text(&rule["key"])?,
            repo: text(&rule["repo"]),
            name: text(&rule["name"]).unwrap_or_default(),
            lang: text(&rule["lang"]),
            lang_name: text(&rule["langName"]),
            severity: text(&rule["severity"]),
            kind: text(&rule["type"]),
            html_desc: html,
            md_desc: text(&rule["mdDesc"]),
            description_sections: sections,
            impacts: impacts(&rule["impacts"]),
            clean_code_attribute: text(&rule["cleanCodeAttribute"]),
            tags,
        })
    }
}
