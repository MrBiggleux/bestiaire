//! GitHub Advanced Security : alertes « code scanning » (liste, détail, occurrences, état),
//! envoi d'un fichier SARIF, et résumé commun des alertes code scanning, secret scanning et
//! Dependabot (sévérité normalisée). Portée : `security_events` (dépôt privé) ou
//! `public_repo` ; jeton à granularité fine : « Code scanning alerts », « Secret scanning
//! alerts », « Dependabot alerts ».
//!
//! Une fonction désactivée sur le dépôt, ou sans analyse, répond 404 : `notFound` (sujet : le
//! dépôt), à présenter comme « non activé ».
//!
//! Dependency review : dépendances ajoutées ou retirées entre deux références
//! (`main...ma-branche`) et vulnérabilités connues des versions ajoutées, d'après le graphe
//! des dépendances (jeton à granularité fine : « Contents » en lecture). Snapshots manquants
//! d'un côté : comparaison incomplète, signalée par `snapshotWarnings`.
//!
//! Repris de Makeneko (`crates/makeneko-core/src/actions/ghas.rs` : `Alert`, `Kind`,
//! `level_of`, `alert`, `encode_sarif`, pages d'alertes, envoi SARIF). Écarts : client et
//! erreurs du kit ; nouveau : alertes typées, occurrences, changement d'état, dependency
//! review.

use std::io::Write;

use base64::Engine;
use bestiaire_net::reqwest::Method;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use super::GitHubApi;
use super::account::GitHubAccount;
use super::http::{PER_PAGE, checked, not_found_as};
use super::repos::RepoRef;
use super::util::{UnixTime, array, parse_time, text};
use crate::{Error, ErrorCode, Result};

/// Pages lues au plus par liste d'alertes (100 alertes par page), comme Makeneko.
pub const MAX_ALERT_PAGES: usize = 50;
/// Pages d'occurrences lues au plus.
const INSTANCE_PAGES: usize = 10;

/// Type d'alerte.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AlertKind {
    CodeScanning,
    SecretScanning,
    Dependabot,
}

impl AlertKind {
    /// Segment de l'adresse de l'API (`code-scanning`).
    pub fn path(self) -> &'static str {
        match self {
            Self::CodeScanning => "code-scanning",
            Self::SecretScanning => "secret-scanning",
            Self::Dependabot => "dependabot",
        }
    }

    /// Nom de la fonction chez GitHub (`code scanning`), pour les journaux.
    pub fn label(self) -> &'static str {
        match self {
            Self::CodeScanning => "code scanning",
            Self::SecretScanning => "secret scanning",
            Self::Dependabot => "Dependabot",
        }
    }
}

/// Sévérité normalisée, de `note` (informative) à `critical`. `Ord` suit la gravité.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AlertSeverity {
    #[default]
    Note,
    Low,
    Medium,
    High,
    Critical,
}

impl AlertSeverity {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Note => "note",
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
            Self::Critical => "critical",
        }
    }

    /// Rang de 0 (`note`) à 4 (`critical`).
    pub fn rank(self) -> u8 {
        self as u8
    }

    /// `critical`, `high` / `error`, `medium` / `moderate` / `warning`, `low` ; le reste :
    /// `note`.
    pub fn parse(text: &str) -> Self {
        match text.trim().to_ascii_lowercase().as_str() {
            "critical" => Self::Critical,
            "high" | "error" => Self::High,
            "medium" | "moderate" | "warning" => Self::Medium,
            "low" => Self::Low,
            _ => Self::Note,
        }
    }
}

/// Résumé d'une alerte, quel que soit son type.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SecurityAlert {
    pub kind: AlertKind,
    pub number: u64,
    /// Code scanning : sévérité de sécurité de la règle, à défaut sa gravité ; secret
    /// scanning : toujours `critical` (un secret publié) ; Dependabot : sévérité de l'avis.
    pub severity: AlertSeverity,
    /// Règle (`js/sql-injection`), type de secret, ou paquet et avis (`lodash (GHSA-…)`).
    pub title: String,
    /// `chemin:ligne` (code scanning), manifeste (Dependabot) ; vide pour un secret.
    pub location: String,
    pub state: String,
    pub url: String,
}

impl SecurityAlert {
    /// Résumé d'une alerte telle que la rend l'API, selon son type. Ne garde jamais la valeur
    /// d'un secret (`secret`).
    pub fn from_api(kind: AlertKind, value: &Value) -> Self {
        let field = |pointer: &str| {
            value
                .pointer(pointer)
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned()
        };
        let number = value["number"].as_u64().unwrap_or_default();
        let state = field("/state");
        let url = field("/html_url");
        match kind {
            AlertKind::CodeScanning => {
                let security = field("/rule/security_severity_level");
                let severity = if security.is_empty() {
                    AlertSeverity::parse(&field("/rule/severity"))
                } else {
                    AlertSeverity::parse(&security)
                };
                let location = value
                    .pointer("/most_recent_instance/location")
                    .map(|l| {
                        let path = l.get("path").and_then(Value::as_str).unwrap_or_default();
                        match l.get("start_line").and_then(Value::as_u64) {
                            Some(line) if !path.is_empty() => format!("{path}:{line}"),
                            _ => path.to_owned(),
                        }
                    })
                    .unwrap_or_default();
                let rule = field("/rule/id");
                Self {
                    kind,
                    number,
                    severity,
                    title: if rule.is_empty() {
                        field("/rule/description")
                    } else {
                        rule
                    },
                    location,
                    state,
                    url,
                }
            }
            AlertKind::SecretScanning => Self {
                kind,
                number,
                severity: AlertSeverity::Critical,
                title: match field("/secret_type_display_name") {
                    t if t.is_empty() => field("/secret_type"),
                    t => t,
                },
                location: String::new(),
                state,
                url,
            },
            AlertKind::Dependabot => {
                let severity = match field("/security_advisory/severity") {
                    s if s.is_empty() => field("/security_vulnerability/severity"),
                    s => s,
                };
                let package = field("/dependency/package/name");
                let id = match field("/security_advisory/cve_id") {
                    c if c.is_empty() => field("/security_advisory/ghsa_id"),
                    c => c,
                };
                Self {
                    kind,
                    number,
                    severity: AlertSeverity::parse(&severity),
                    title: if id.is_empty() {
                        package
                    } else {
                        format!("{package} ({id})")
                    },
                    location: field("/dependency/manifest_path"),
                    state,
                    url,
                }
            }
        }
    }
}

/// Filtre d'une liste d'alertes. Par défaut : les alertes ouvertes, 50 pages au plus.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AlertQuery {
    /// `open` (par défaut), `dismissed`, `fixed` (code scanning), `resolved` (secrets),
    /// `auto_dismissed` (Dependabot).
    pub state: Option<String>,
    /// Code scanning : référence analysée (`refs/heads/main`, `refs/pull/42/merge`).
    #[serde(rename = "ref")]
    pub reference: Option<String>,
    /// Code scanning : outil (`CodeQL`).
    pub tool_name: Option<String>,
    /// Code scanning (`critical`, `high`… `error`, `warning`, `note`) et Dependabot (`low` à
    /// `critical`).
    pub severity: Option<String>,
    /// Pages de 100 lues au plus ([`MAX_ALERT_PAGES`] par défaut).
    pub max_pages: Option<usize>,
}

/// Résumés d'alertes, et s'il en restait au-delà du plafond.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SecurityAlertList {
    pub items: Vec<SecurityAlert>,
    pub truncated: bool,
}

/// Règle d'une alerte code scanning.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AlertRule {
    pub id: String,
    pub name: Option<String>,
    pub description: Option<String>,
    pub full_description: Option<String>,
    /// `none`, `note`, `warning`, `error`.
    pub severity: Option<String>,
    /// `low`, `medium`, `high`, `critical` (règles de sécurité).
    pub security_severity_level: Option<String>,
    pub tags: Vec<String>,
    /// Aide en Markdown (détail d'une alerte seulement).
    pub help: Option<String>,
    pub help_uri: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AlertTool {
    pub name: String,
    pub version: Option<String>,
    pub guid: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AlertLocation {
    pub path: String,
    pub start_line: Option<u64>,
    pub end_line: Option<u64>,
    pub start_column: Option<u64>,
    pub end_column: Option<u64>,
}

/// Occurrence d'une alerte dans une référence (branche, PR) et une analyse.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AlertInstance {
    #[serde(rename = "ref")]
    pub reference: String,
    pub analysis_key: Option<String>,
    /// Catégorie de l'analyse (`/language:csharp`).
    pub category: Option<String>,
    pub environment: Option<String>,
    /// `open`, `dismissed`, `fixed`.
    pub state: Option<String>,
    pub commit_sha: Option<String>,
    pub message: Option<String>,
    pub location: Option<AlertLocation>,
    /// `source`, `generated`, `test`, `library`.
    pub classifications: Vec<String>,
    pub html_url: Option<String>,
}

/// Alerte code scanning.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CodeScanningAlert {
    pub number: u64,
    /// `open`, `dismissed`, `fixed`.
    pub state: String,
    pub severity: AlertSeverity,
    pub rule: AlertRule,
    pub tool: AlertTool,
    pub most_recent_instance: Option<AlertInstance>,
    pub url: String,
    pub created_at: UnixTime,
    pub updated_at: Option<UnixTime>,
    pub fixed_at: Option<UnixTime>,
    pub dismissed_at: Option<UnixTime>,
    pub dismissed_by: Option<String>,
    /// `false positive`, `won't fix`, `used in tests`.
    pub dismissed_reason: Option<String>,
    pub dismissed_comment: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CodeScanningAlertList {
    pub items: Vec<CodeScanningAlert>,
    pub truncated: bool,
}

/// Raison d'écarter une alerte code scanning.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DismissReason {
    FalsePositive,
    WontFix,
    UsedInTests,
}

impl DismissReason {
    /// Valeur attendue par l'API (`false positive`).
    pub fn as_api(self) -> &'static str {
        match self {
            Self::FalsePositive => "false positive",
            Self::WontFix => "won't fix",
            Self::UsedInTests => "used in tests",
        }
    }
}

/// Changement d'état d'une alerte code scanning : la rouvrir, ou l'écarter avec une raison.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AlertUpdate {
    /// `open` ou `dismissed`.
    pub state: String,
    #[serde(default)]
    pub dismissed_reason: Option<DismissReason>,
    #[serde(default)]
    pub dismissed_comment: Option<String>,
}

/// Fichier SARIF à envoyer vers code scanning.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SarifUpload {
    /// Commit analysé (40 caractères hexadécimaux).
    pub commit_sha: String,
    /// Référence analysée (`refs/heads/main`, `refs/pull/42/merge`).
    pub reference: String,
    /// Contenu du fichier, tel quel (compressé et encodé à l'envoi).
    pub sarif: Vec<u8>,
    /// Nom de l'outil affiché par GitHub (sinon celui du SARIF).
    pub tool_name: Option<String>,
    /// Racine des sources au moment de l'analyse (`file:///…`), pour les chemins absolus.
    pub checkout_uri: Option<String>,
    /// Début de l'analyse (RFC 3339).
    pub started_at: Option<String>,
}

/// Réponse de l'envoi : identifiant à suivre ([`GitHubApi::sarif_status`]).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SarifReceipt {
    pub id: String,
    pub url: Option<String>,
}

/// Traitement d'un envoi SARIF par GitHub.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SarifStatus {
    /// `pending`, `complete`, `failed`.
    pub processing_status: String,
    pub analyses_url: Option<String>,
    pub errors: Vec<String>,
}

/// SARIF compressé (gzip) puis encodé en base64, comme l'attend l'API (10 Mo compressés au
/// plus chez GitHub).
pub fn encode_sarif(sarif: &[u8]) -> Result<String> {
    let failed = |e: std::io::Error| Error::invalid_input("sarif").detail(e);
    let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    encoder.write_all(sarif).map_err(failed)?;
    let bytes = encoder.finish().map_err(failed)?;
    Ok(base64::engine::general_purpose::STANDARD.encode(bytes))
}

fn time(value: &Value) -> Option<UnixTime> {
    Some(parse_time(value)).filter(|t| *t > 0)
}

fn location(value: &Value) -> Option<AlertLocation> {
    let path = text(&value["path"]).filter(|p| !p.is_empty())?;
    Some(AlertLocation {
        path,
        start_line: value["start_line"].as_u64(),
        end_line: value["end_line"].as_u64(),
        start_column: value["start_column"].as_u64(),
        end_column: value["end_column"].as_u64(),
    })
}

pub fn parse_instance(value: &Value) -> AlertInstance {
    AlertInstance {
        reference: text(&value["ref"]).unwrap_or_default(),
        analysis_key: text(&value["analysis_key"]),
        category: text(&value["category"]),
        environment: text(&value["environment"]).filter(|e| !e.is_empty() && e != "{}"),
        state: text(&value["state"]),
        commit_sha: text(&value["commit_sha"]),
        message: text(&value["message"]["text"]),
        location: location(&value["location"]),
        classifications: array(&value["classifications"]).filter_map(text).collect(),
        html_url: text(&value["html_url"]),
    }
}

pub fn parse_code_scanning_alert(value: &Value) -> CodeScanningAlert {
    let rule = &value["rule"];
    let tool = &value["tool"];
    CodeScanningAlert {
        number: value["number"].as_u64().unwrap_or_default(),
        state: text(&value["state"]).unwrap_or_default(),
        severity: SecurityAlert::from_api(AlertKind::CodeScanning, value).severity,
        rule: AlertRule {
            id: text(&rule["id"]).unwrap_or_default(),
            name: text(&rule["name"]),
            description: text(&rule["description"]),
            full_description: text(&rule["full_description"]),
            severity: text(&rule["severity"]),
            security_severity_level: text(&rule["security_severity_level"]),
            tags: array(&rule["tags"]).filter_map(text).collect(),
            help: text(&rule["help"]),
            help_uri: text(&rule["help_uri"]),
        },
        tool: AlertTool {
            name: text(&tool["name"]).unwrap_or_default(),
            version: text(&tool["version"]),
            guid: text(&tool["guid"]),
        },
        most_recent_instance: value["most_recent_instance"]
            .is_object()
            .then(|| parse_instance(&value["most_recent_instance"])),
        url: text(&value["html_url"]).unwrap_or_default(),
        created_at: parse_time(&value["created_at"]),
        updated_at: time(&value["updated_at"]),
        fixed_at: time(&value["fixed_at"]),
        dismissed_at: time(&value["dismissed_at"]),
        dismissed_by: text(&value["dismissed_by"]["login"]),
        dismissed_reason: text(&value["dismissed_reason"]),
        dismissed_comment: text(&value["dismissed_comment"]),
    }
}

/// Vulnérabilité connue d'une version de dépendance (avis de sécurité de GitHub).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DependencyVulnerability {
    pub severity: AlertSeverity,
    /// `GHSA-…`.
    pub ghsa_id: String,
    pub summary: String,
    pub url: String,
}

/// Dépendance ajoutée ou retirée entre deux références.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DependencyChange {
    /// `added` ou `removed`.
    pub change_type: String,
    /// Manifeste ou fichier de verrouillage (`package-lock.json`).
    pub manifest: String,
    /// `npm`, `nuget`, `cargo`, `actions`…
    pub ecosystem: String,
    pub name: String,
    pub version: String,
    pub package_url: Option<String>,
    pub license: Option<String>,
    pub source_repository_url: Option<String>,
    /// `runtime`, `development`, `unknown`.
    pub scope: Option<String>,
    pub vulnerabilities: Vec<DependencyVulnerability>,
}

/// Comparaison des dépendances de deux références.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DependencyReview {
    pub changes: Vec<DependencyChange>,
    /// Avertissement de GitHub (`X-GitHub-Dependency-Graph-Snapshot-Warnings`) : snapshots
    /// manquants d'un côté, comparaison incomplète (à relire plus tard).
    pub snapshot_warnings: Option<String>,
}

impl DependencyReview {
    /// Dépendances ajoutées qui ont au moins une vulnérabilité connue.
    pub fn vulnerable(&self) -> impl Iterator<Item = &DependencyChange> {
        self.changes
            .iter()
            .filter(|c| c.change_type == "added" && !c.vulnerabilities.is_empty())
    }
}

/// Dépendance telle que la rend l'API de dependency review.
pub fn parse_dependency_change(value: &Value) -> DependencyChange {
    let field = |name: &str| text(&value[name]);
    DependencyChange {
        change_type: field("change_type").unwrap_or_default(),
        manifest: field("manifest").unwrap_or_default(),
        ecosystem: field("ecosystem").unwrap_or_default(),
        name: field("name").unwrap_or_default(),
        version: field("version").unwrap_or_default(),
        package_url: field("package_url"),
        license: field("license"),
        source_repository_url: field("source_repository_url"),
        scope: field("scope"),
        vulnerabilities: array(&value["vulnerabilities"])
            .map(|v| DependencyVulnerability {
                severity: AlertSeverity::parse(&text(&v["severity"]).unwrap_or_default()),
                ghsa_id: text(&v["advisory_ghsa_id"]).unwrap_or_default(),
                summary: text(&v["advisory_summary"]).unwrap_or_default(),
                url: text(&v["advisory_url"]).unwrap_or_default(),
            })
            .collect(),
    }
}

/// Segment `base...head` de l'adresse : `/` gardé (branches `feature/x`), `%`, `#`, `?` et
/// espaces échappés.
fn basehead(base: &str, head: &str) -> String {
    let escape = |r: &str| {
        r.trim()
            .replace('%', "%25")
            .replace('#', "%23")
            .replace('?', "%3F")
            .replace(' ', "%20")
    };
    format!("{}...{}", escape(base), escape(head))
}

impl GitHubApi {
    /// Dependency review : dépendances ajoutées ou retirées de `base` à `head` (branches,
    /// tags ou commits ; branches comparées depuis leur base commune), vulnérabilités
    /// comprises. Graphe des dépendances désactivé ou référence inconnue : `notFound`.
    pub async fn dependency_review(
        &self,
        account: &GitHubAccount,
        repo: &RepoRef,
        base: &str,
        head: &str,
    ) -> Result<DependencyReview> {
        if base.trim().is_empty() || head.trim().is_empty() {
            return Err(Error::invalid_input("basehead").detail(format!("{base}...{head}")));
        }
        let path = format!("{}/dependency-graph/compare/{}", repo.path(), basehead(base, head));
        let url = crate::atlassian::endpoint(&account.api_url(), &path, &[])?;
        let reply = self.rest(account, Method::GET, url, None).await?;
        let reply = checked(account, reply).map_err(|e| not_found_as(e, ErrorCode::NotFound, repo.to_string()))?;
        let snapshot_warnings = reply
            .headers
            .get("x-github-dependency-graph-snapshot-warnings")
            .and_then(|v| v.to_str().ok())
            .map(str::trim)
            .filter(|w| !w.is_empty())
            .map(str::to_owned);
        Ok(DependencyReview {
            changes: array(&reply.json()).map(parse_dependency_change).collect(),
            snapshot_warnings,
        })
    }

    /// Pages d'alertes d'un type, numérotées (`page=1`, `2`…) jusqu'à une page incomplète ou
    /// au plafond : les éléments bruts et s'il en restait.
    async fn alert_pages(
        &self,
        account: &GitHubAccount,
        repo: &RepoRef,
        kind: AlertKind,
        query: &AlertQuery,
    ) -> Result<(Vec<Value>, bool)> {
        let nonempty = |v: &Option<String>| v.as_deref().map(str::trim).filter(|v| !v.is_empty()).map(str::to_owned);
        let state = nonempty(&query.state).unwrap_or_else(|| "open".into());
        let reference = nonempty(&query.reference).filter(|_| kind == AlertKind::CodeScanning);
        let tool = nonempty(&query.tool_name).filter(|_| kind == AlertKind::CodeScanning);
        let severity = nonempty(&query.severity).filter(|_| kind != AlertKind::SecretScanning);
        let max_pages = query.max_pages.unwrap_or(MAX_ALERT_PAGES).clamp(1, MAX_ALERT_PAGES);
        let path = format!("{}/{}/alerts", repo.path(), kind.path());
        let per_page = PER_PAGE.to_string();
        let mut items = Vec::new();
        for page in 1..=max_pages {
            let number = page.to_string();
            // Ordre des paramètres gardé (celui de Makeneko).
            let mut params: Vec<(&str, &str)> = vec![("state", &state), ("per_page", &per_page), ("page", &number)];
            if let Some(reference) = &reference {
                params.push(("ref", reference));
            }
            if let Some(tool) = &tool {
                params.push(("tool_name", tool));
            }
            if let Some(severity) = &severity {
                params.push(("severity", severity));
            }
            let body = self
                .get(account, &path, &params)
                .await
                .map_err(|e| not_found_as(e, ErrorCode::NotFound, repo.to_string()))?;
            let count = body.as_array().map_or(0, Vec::len);
            items.extend(array(&body).cloned());
            if count < PER_PAGE {
                return Ok((items, false));
            }
        }
        Ok((items, true))
    }

    /// Résumés des alertes d'un type (code scanning, secret scanning, Dependabot).
    pub async fn security_alerts(
        &self,
        account: &GitHubAccount,
        repo: &RepoRef,
        kind: AlertKind,
        query: &AlertQuery,
    ) -> Result<SecurityAlertList> {
        let (items, truncated) = self.alert_pages(account, repo, kind, query).await?;
        Ok(SecurityAlertList {
            items: items.iter().map(|item| SecurityAlert::from_api(kind, item)).collect(),
            truncated,
        })
    }

    /// Alertes code scanning d'un dépôt.
    pub async fn code_scanning_alerts(
        &self,
        account: &GitHubAccount,
        repo: &RepoRef,
        query: &AlertQuery,
    ) -> Result<CodeScanningAlertList> {
        let (items, truncated) = self.alert_pages(account, repo, AlertKind::CodeScanning, query).await?;
        Ok(CodeScanningAlertList {
            items: items.iter().map(parse_code_scanning_alert).collect(),
            truncated,
        })
    }

    /// Détail d'une alerte code scanning (aide de la règle comprise).
    pub async fn code_scanning_alert(
        &self,
        account: &GitHubAccount,
        repo: &RepoRef,
        number: u64,
    ) -> Result<CodeScanningAlert> {
        let body = self
            .get(account, &format!("{}/code-scanning/alerts/{number}", repo.path()), &[])
            .await
            .map_err(|e| not_found_as(e, ErrorCode::NotFound, format!("{repo}/code-scanning/{number}")))?;
        Ok(parse_code_scanning_alert(&body))
    }

    /// Occurrences d'une alerte (branches, PR, analyses) ; `reference` : une seule référence.
    pub async fn code_scanning_instances(
        &self,
        account: &GitHubAccount,
        repo: &RepoRef,
        number: u64,
        reference: Option<&str>,
    ) -> Result<Vec<AlertInstance>> {
        let path = format!("{}/code-scanning/alerts/{number}/instances", repo.path());
        let query: Vec<(&str, &str)> = reference
            .map(str::trim)
            .filter(|r| !r.is_empty())
            .map(|r| ("ref", r))
            .into_iter()
            .collect();
        let pages = self
            .list(account, &path, &query, None, INSTANCE_PAGES)
            .await
            .map_err(|e| not_found_as(e, ErrorCode::NotFound, format!("{repo}/code-scanning/{number}")))?;
        Ok(pages.items.iter().map(parse_instance).collect())
    }

    /// Rouvre ou écarte une alerte code scanning (écriture) ; rend l'alerte à jour.
    pub async fn update_code_scanning_alert(
        &self,
        account: &GitHubAccount,
        repo: &RepoRef,
        number: u64,
        update: &AlertUpdate,
    ) -> Result<CodeScanningAlert> {
        let mut body = Map::new();
        match update.state.trim() {
            "open" => {
                body.insert("state".into(), json!("open"));
            }
            "dismissed" => {
                let reason = update
                    .dismissed_reason
                    .ok_or_else(|| Error::invalid_input("dismissedReason"))?;
                body.insert("state".into(), json!("dismissed"));
                body.insert("dismissed_reason".into(), json!(reason.as_api()));
                if let Some(comment) = update
                    .dismissed_comment
                    .as_deref()
                    .map(str::trim)
                    .filter(|c| !c.is_empty())
                {
                    body.insert("dismissed_comment".into(), json!(comment));
                }
            }
            other => return Err(Error::invalid_input("state").detail(other)),
        }
        let value = self
            .send_json(
                account,
                Method::PATCH,
                &format!("{}/code-scanning/alerts/{number}", repo.path()),
                &Value::Object(body),
            )
            .await
            .map_err(|e| not_found_as(e, ErrorCode::NotFound, format!("{repo}/code-scanning/{number}")))?;
        Ok(parse_code_scanning_alert(&value))
    }

    /// Envoie un fichier SARIF vers code scanning (écriture, jamais repris) : compressé en
    /// gzip, encodé en base64.
    pub async fn upload_sarif(
        &self,
        account: &GitHubAccount,
        repo: &RepoRef,
        upload: &SarifUpload,
    ) -> Result<SarifReceipt> {
        if upload.commit_sha.trim().is_empty() {
            return Err(Error::invalid_input("commitSha"));
        }
        if upload.reference.trim().is_empty() {
            return Err(Error::invalid_input("ref"));
        }
        let mut body = Map::new();
        body.insert("commit_sha".into(), json!(upload.commit_sha.trim()));
        body.insert("ref".into(), json!(upload.reference.trim()));
        body.insert("sarif".into(), json!(encode_sarif(&upload.sarif)?));
        for (name, value) in [
            ("tool_name", &upload.tool_name),
            ("checkout_uri", &upload.checkout_uri),
            ("started_at", &upload.started_at),
        ] {
            if let Some(value) = value.as_deref().map(str::trim).filter(|v| !v.is_empty()) {
                body.insert(name.into(), json!(value));
            }
        }
        let value = self
            .send_json(
                account,
                Method::POST,
                &format!("{}/code-scanning/sarifs", repo.path()),
                &Value::Object(body),
            )
            .await
            .map_err(|e| not_found_as(e, ErrorCode::NotFound, repo.to_string()))?;
        Ok(SarifReceipt {
            id: text(&value["id"]).unwrap_or_default(),
            url: text(&value["url"]),
        })
    }

    /// Traitement d'un envoi SARIF (`pending`, `complete`, `failed` et ses erreurs).
    pub async fn sarif_status(&self, account: &GitHubAccount, repo: &RepoRef, id: &str) -> Result<SarifStatus> {
        let body = self
            .get(
                account,
                &format!("{}/code-scanning/sarifs/{}", repo.path(), id.trim()),
                &[],
            )
            .await
            .map_err(|e| not_found_as(e, ErrorCode::NotFound, id.trim()))?;
        Ok(SarifStatus {
            processing_status: text(&body["processing_status"]).unwrap_or_default(),
            analyses_url: text(&body["analyses_url"]),
            errors: array(&body["errors"]).filter_map(text).collect(),
        })
    }
}

#[cfg(test)]
mod tests {
    use std::io::Read;

    use super::*;

    #[test]
    fn resumes_des_alertes() {
        let code = SecurityAlert::from_api(
            AlertKind::CodeScanning,
            &json!({
                "number": 7, "state": "open", "html_url": "https://github.com/o/r/security/code-scanning/7",
                "rule": {"id": "js/sql-injection", "severity": "error", "security_severity_level": "critical"},
                "most_recent_instance": {"location": {"path": "src/db.js", "start_line": 12}}
            }),
        );
        assert_eq!(code.severity, AlertSeverity::Critical);
        assert_eq!(code.title, "js/sql-injection");
        assert_eq!(code.location, "src/db.js:12");
        assert_eq!(code.number, 7);
        // Sans sévérité de sécurité : la gravité de la règle.
        let quality = SecurityAlert::from_api(
            AlertKind::CodeScanning,
            &json!({"rule": {"id": "x", "severity": "warning"}}),
        );
        assert_eq!(quality.severity, AlertSeverity::Medium);
        let secret = SecurityAlert::from_api(
            AlertKind::SecretScanning,
            &json!({"secret_type": "github_pat", "secret_type_display_name": "GitHub Personal Access Token",
                    "secret": "ghp_valeur"}),
        );
        assert_eq!(
            (secret.severity, secret.title.as_str()),
            (AlertSeverity::Critical, "GitHub Personal Access Token")
        );
        assert!(!serde_json::to_string(&secret).unwrap().contains("ghp_valeur"));
        let dependency = SecurityAlert::from_api(
            AlertKind::Dependabot,
            &json!({
                "security_advisory": {"severity": "high", "ghsa_id": "GHSA-xxxx", "cve_id": null},
                "dependency": {"package": {"name": "lodash"}, "manifest_path": "package-lock.json"}
            }),
        );
        assert_eq!(dependency.severity, AlertSeverity::High);
        assert_eq!(dependency.title, "lodash (GHSA-xxxx)");
        assert_eq!(dependency.location, "package-lock.json");
        assert_eq!(AlertSeverity::parse("moderate").rank(), 2);
        assert_eq!(
            serde_json::to_value(AlertKind::SecretScanning).unwrap(),
            "secret-scanning"
        );
    }

    #[test]
    fn sarif_encode() {
        let encoded = encode_sarif(b"{\"runs\":[]}").unwrap();
        let bytes = base64::engine::general_purpose::STANDARD.decode(encoded).unwrap();
        let mut text = String::new();
        flate2::read::GzDecoder::new(&bytes[..])
            .read_to_string(&mut text)
            .unwrap();
        assert_eq!(text, "{\"runs\":[]}");
        assert_eq!(DismissReason::WontFix.as_api(), "won't fix");
    }
}
