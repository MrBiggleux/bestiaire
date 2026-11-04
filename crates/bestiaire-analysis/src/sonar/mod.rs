//! SonarQube et SonarCloud :
//!
//! - arguments des scanners : `dotnet sonarscanner begin` / `end` autour d'une compilation
//!   .NET (`dotnet-sonarscanner`), ou `sonar-scanner` pour le reste (JavaScript,
//!   TypeScript…) ([`scanner_arguments`], [`ScannerSettings`]) ;
//! - fichiers de réglages : `sonar-project.properties` ([`read_properties`]),
//!   `SonarQube.Analysis.xml` ([`read_analysis_xml`]), projet lié ([`ProjectBinding`]) et
//!   `report-task.txt` écrit par le scanner ([`ReportTask`] : la tâche à attendre) ;
//! - client de l'API Web ([`SonarClient`]) : issues, hotspots, quality gate, tâche d'analyse,
//!   transitions, assignation, règles.
//!
//! Le scanner et le serveur restent ceux de l'utilisateur : rien n'est fourni ni téléchargé.
//! Repris de Makeneko (`actions/quality.rs` : `sonar_arguments`, `properties`).

mod api;
mod model;

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

pub use api::{Flavor, SonarClient, SonarServer, Target, TokenScheme};
pub use model::{
    CeTask, Condition, GateStatus, Hotspot, HotspotList, HotspotQuery, Impact, Issue, IssueFlow, IssueList,
    IssueLocation, IssueQuery, QualityGate, RuleDetail, RuleSection, RuleSummary, TaskStatus, TextRange,
};

/// Scanner à lancer.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Scanner {
    /// `dotnet sonarscanner begin`, compilation, `dotnet sonarscanner end`.
    #[default]
    Dotnet,
    /// `sonar-scanner` (scanner générique).
    Cli,
}

/// Réglages communs aux deux scanners ; les valeurs vides sont ignorées.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ScannerSettings {
    pub host_url: String,
    /// Jeton : à masquer dans la sortie affichée (il passe en argument).
    pub token: String,
    pub project_key: String,
    pub project_name: String,
    /// Organisation SonarCloud.
    pub organization: String,
    /// Propriétés en plus (`sonar.exclusions`…), dans l'ordre.
    pub properties: Vec<(String, String)>,
    /// `sonar.qualitygate.wait=true` : le scanner attend la quality gate et échoue si elle
    /// n'est pas passée.
    pub wait_quality_gate: bool,
}

/// Propriétés `nom=valeur`, une par ligne (ou séparées par `;`), comme le champ « propriétés »
/// de l'action Sonar de Makeneko. Les lignes sans `=` sont ignorées.
pub fn parse_properties(text: &str) -> Vec<(String, String)> {
    text.split(['\n', ';'])
        .map(str::trim)
        .filter(|l| !l.is_empty() && l.contains('='))
        .map(|l| {
            let (k, v) = l.split_once('=').unwrap_or((l, ""));
            (k.trim().to_owned(), v.trim().to_owned())
        })
        .collect()
}

/// Arguments du scanner : `sonarscanner begin /k:… /n:… /o:… /d:clé=valeur…` (après
/// `dotnet`), ou `-Dclé=valeur…` (après `sonar-scanner`). Mêmes arguments que Makeneko.
pub fn scanner_arguments(scanner: Scanner, settings: &ScannerSettings) -> Vec<String> {
    let mut pairs: Vec<(String, String)> = Vec::new();
    let mut add = |k: &str, v: &str| {
        if !v.trim().is_empty() {
            pairs.push((k.to_owned(), v.trim().to_owned()));
        }
    };
    let dotnet = scanner == Scanner::Dotnet;
    if !dotnet {
        add("sonar.projectKey", &settings.project_key);
        add("sonar.projectName", &settings.project_name);
        add("sonar.organization", &settings.organization);
    }
    add("sonar.host.url", &settings.host_url);
    add("sonar.token", &settings.token);
    if settings.wait_quality_gate {
        add("sonar.qualitygate.wait", "true");
    }
    pairs.extend(settings.properties.iter().cloned());
    let mut args = Vec::new();
    if dotnet {
        args.extend(["sonarscanner".to_owned(), "begin".to_owned()]);
        args.push(format!("/k:{}", settings.project_key.trim()));
        if !settings.project_name.trim().is_empty() {
            args.push(format!("/n:{}", settings.project_name.trim()));
        }
        if !settings.organization.trim().is_empty() {
            args.push(format!("/o:{}", settings.organization.trim()));
        }
        args.extend(pairs.into_iter().map(|(k, v)| format!("/d:{k}={v}")));
    } else {
        args.extend(pairs.into_iter().map(|(k, v)| format!("-D{k}={v}")));
    }
    args
}

/// Arguments de fin du scanner .NET (après `dotnet`) : `sonarscanner end [/d:sonar.token=…]`.
pub fn end_arguments(token: &str) -> Vec<String> {
    let mut end = vec!["sonarscanner".to_owned(), "end".to_owned()];
    if !token.trim().is_empty() {
        end.push(format!("/d:sonar.token={}", token.trim()));
    }
    end
}

/// Fichier `.properties` (Java) : `clé=valeur`, `clé: valeur` ou `clé valeur`, commentaires
/// `#` et `!`, suite de ligne par `\` final, échappements `\n`, `\t`, `\uXXXX`, `\=`, `\:`.
/// Dans l'ordre du fichier, clés répétées comprises (la dernière l'emporte, comme en Java).
pub fn read_properties(text: &str) -> Vec<(String, String)> {
    let mut pairs = Vec::new();
    let mut logical = String::new();
    for line in text.lines() {
        let line = line.trim_start();
        if logical.is_empty() && (line.is_empty() || line.starts_with('#') || line.starts_with('!')) {
            continue;
        }
        // Nombre impair de `\` à la fin : la ligne continue.
        let trailing = line.chars().rev().take_while(|c| *c == '\\').count();
        if trailing % 2 == 1 {
            logical.push_str(&line[..line.len() - 1]);
            continue;
        }
        logical.push_str(line);
        if let Some(pair) = property(&logical) {
            pairs.push(pair);
        }
        logical.clear();
    }
    if !logical.is_empty() {
        pairs.extend(property(&logical));
    }
    pairs
}

fn property(line: &str) -> Option<(String, String)> {
    let chars: Vec<char> = line.chars().collect();
    let mut i = 0;
    let mut key = String::new();
    while i < chars.len() {
        match chars[i] {
            '\\' if i + 1 < chars.len() => {
                key.push(chars[i + 1]);
                i += 2;
                continue;
            }
            '=' | ':' => break,
            c if c.is_whitespace() => break,
            c => key.push(c),
        }
        i += 1;
    }
    // Séparateur : blancs, puis au plus un `=` ou `:`, puis blancs.
    while i < chars.len() && chars[i].is_whitespace() {
        i += 1;
    }
    if i < chars.len() && matches!(chars[i], '=' | ':') {
        i += 1;
    }
    while i < chars.len() && chars[i].is_whitespace() {
        i += 1;
    }
    let raw: String = chars[i..].iter().collect();
    (!key.is_empty()).then(|| (key, unescape(&raw)))
}

fn unescape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('n') => out.push('\n'),
            Some('t') => out.push('\t'),
            Some('r') => out.push('\r'),
            Some('u') => {
                let hex: String = chars.by_ref().take(4).collect();
                match u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32) {
                    Some(decoded) => out.push(decoded),
                    None => out.push_str(&hex),
                }
            }
            Some(other) => out.push(other),
            None => {}
        }
    }
    out
}

/// Propriétés de `SonarQube.Analysis.xml` (réglages du scanner .NET) :
/// `<Property Name="sonar.host.url">https://…</Property>`. Fichier illisible : aucune.
pub fn read_analysis_xml(text: &str) -> Vec<(String, String)> {
    let Ok(document) = roxmltree::Document::parse(text.strip_prefix('\u{feff}').unwrap_or(text)) else {
        return Vec::new();
    };
    document
        .descendants()
        .filter(|n| n.is_element() && n.tag_name().name() == "Property")
        .filter_map(|n| {
            let name = n.attribute("Name")?.trim();
            (!name.is_empty()).then(|| (name.to_owned(), n.text().unwrap_or_default().trim().to_owned()))
        })
        .collect()
}

/// Projet lié à un dossier : d'après `sonar-project.properties`, `SonarQube.Analysis.xml` ou
/// un réglage de l'application.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ProjectBinding {
    pub project_key: Option<String>,
    pub project_name: Option<String>,
    pub organization: Option<String>,
    pub host_url: Option<String>,
}

impl ProjectBinding {
    /// Lit les propriétés `sonar.projectKey`, `sonar.projectName`, `sonar.organization`,
    /// `sonar.host.url` (la dernière valeur l'emporte).
    pub fn from_properties(pairs: &[(String, String)]) -> Self {
        let map: BTreeMap<&str, &str> = pairs
            .iter()
            .map(|(k, v)| (k.as_str(), v.trim()))
            .filter(|(_, v)| !v.is_empty())
            .collect();
        let get = |key: &str| map.get(key).map(|v| (*v).to_owned());
        Self {
            project_key: get("sonar.projectKey"),
            project_name: get("sonar.projectName"),
            organization: get("sonar.organization"),
            host_url: get("sonar.host.url"),
        }
    }

    /// Complète les champs absents par ceux d'une autre source (réglage de l'application…).
    pub fn or(self, other: ProjectBinding) -> Self {
        Self {
            project_key: self.project_key.or(other.project_key),
            project_name: self.project_name.or(other.project_name),
            organization: self.organization.or(other.organization),
            host_url: self.host_url.or(other.host_url),
        }
    }
}

/// Fichiers où les scanners écrivent la tâche envoyée au serveur, relatifs au dossier de
/// l'analyse : `sonar-scanner`, puis `dotnet-sonarscanner`.
pub const REPORT_TASK_FILES: [&str; 2] = [".scannerwork/report-task.txt", ".sonarqube/out/.sonar/report-task.txt"];

/// `report-task.txt` : la tâche d'analyse à attendre sur le serveur (`api/ce/task`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ReportTask {
    pub project_key: Option<String>,
    pub server_url: Option<String>,
    pub server_version: Option<String>,
    pub dashboard_url: Option<String>,
    pub ce_task_id: Option<String>,
    pub ce_task_url: Option<String>,
    pub branch: Option<String>,
    pub pull_request: Option<String>,
}

impl ReportTask {
    pub fn parse(text: &str) -> Self {
        let pairs = read_properties(text);
        let get = |key: &str| {
            pairs
                .iter()
                .rev()
                .find(|(k, _)| k == key)
                .map(|(_, v)| v.trim().to_owned())
                .filter(|v| !v.is_empty())
        };
        Self {
            project_key: get("projectKey"),
            server_url: get("serverUrl"),
            server_version: get("serverVersion"),
            dashboard_url: get("dashboardUrl"),
            ce_task_id: get("ceTaskId"),
            ce_task_url: get("ceTaskUrl"),
            branch: get("branch"),
            pull_request: get("pullRequest"),
        }
    }
}

#[cfg(test)]
mod tests;
