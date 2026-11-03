//! SARIF 2.1.0 (OASIS) : le modèle des parties utiles à une application (outil, règles et leur
//! aide, résultats, emplacements, chemins de données, empreintes, suppressions) et une lecture
//! tolérante : un champ du mauvais type prend sa valeur par défaut, un résultat illisible est
//! ignoré, les champs inconnus sont ignorés. Seule l'absence de la liste `runs` rend le fichier
//! invalide ([`crate::ErrorCode::InvalidSarif`]).
//!
//! [`SarifLog::report`] en donne une vue à plat pour une interface : règles dédoublonnées et
//! résultats avec leur niveau, leur sévérité, leur emplacement et leurs étapes
//! ([`SarifReport`]).
//!
//! Écrit d'après la spécification et des fichiers produits par CodeQL 2.x (`--format
//! sarif-latest`) : règles dans `tool.driver.rules` ou dans `tool.extensions[n].rules` (packs
//! de requêtes, désignés par `rule.toolComponent.index`), `security-severity` en texte,
//! `partialFingerprints.primaryLocationLineHash`.

mod report;

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

pub use report::{Finding, Flow, Place, Rule, SarifReport, ToolInfo, plain_message};

use crate::error::err;
use crate::lenient;
use crate::{Error, Result};

/// Fichier SARIF.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SarifLog {
    #[serde(default, deserialize_with = "lenient::value")]
    pub version: String,
    #[serde(rename = "$schema", default, deserialize_with = "lenient::value")]
    pub schema: Option<String>,
    #[serde(deserialize_with = "lenient::list")]
    pub runs: Vec<Run>,
}

/// Une analyse : un outil, ses règles et ses résultats.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Run {
    #[serde(deserialize_with = "lenient::value")]
    pub tool: Tool,
    #[serde(deserialize_with = "lenient::list")]
    pub results: Vec<SarifResult>,
    #[serde(deserialize_with = "lenient::list")]
    pub artifacts: Vec<Artifact>,
    /// Catégorie de l'analyse (`--sarif-category` de CodeQL : `/language:csharp`…).
    #[serde(deserialize_with = "lenient::value")]
    pub automation_details: Option<AutomationDetails>,
    /// Racines des adresses relatives (`%SRCROOT%` → `file:///home/…/`).
    #[serde(deserialize_with = "lenient::value")]
    pub original_uri_base_ids: BTreeMap<String, ArtifactLocation>,
    #[serde(deserialize_with = "lenient::list")]
    pub invocations: Vec<Invocation>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Tool {
    #[serde(deserialize_with = "lenient::value")]
    pub driver: ToolComponent,
    /// Packs de requêtes (CodeQL) ou greffons, avec leurs propres règles.
    #[serde(deserialize_with = "lenient::list")]
    pub extensions: Vec<ToolComponent>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ToolComponent {
    #[serde(deserialize_with = "lenient::value")]
    pub name: String,
    #[serde(deserialize_with = "lenient::value")]
    pub organization: Option<String>,
    #[serde(deserialize_with = "lenient::value")]
    pub version: Option<String>,
    #[serde(deserialize_with = "lenient::value")]
    pub semantic_version: Option<String>,
    #[serde(deserialize_with = "lenient::value")]
    pub information_uri: Option<String>,
    #[serde(deserialize_with = "lenient::list")]
    pub rules: Vec<ReportingDescriptor>,
}

/// Règle (requête CodeQL…).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ReportingDescriptor {
    #[serde(deserialize_with = "lenient::value")]
    pub id: String,
    #[serde(deserialize_with = "lenient::value")]
    pub name: Option<String>,
    #[serde(deserialize_with = "lenient::value")]
    pub short_description: Option<Message>,
    #[serde(deserialize_with = "lenient::value")]
    pub full_description: Option<Message>,
    /// Aide de la règle, en texte et en Markdown (CodeQL : le fichier `.qhelp` rendu).
    #[serde(deserialize_with = "lenient::value")]
    pub help: Option<Message>,
    #[serde(deserialize_with = "lenient::value")]
    pub help_uri: Option<String>,
    #[serde(deserialize_with = "lenient::value")]
    pub default_configuration: Option<Configuration>,
    #[serde(deserialize_with = "lenient::value")]
    pub properties: RuleProperties,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Configuration {
    #[serde(deserialize_with = "lenient::value")]
    pub level: Option<Level>,
    #[serde(deserialize_with = "lenient::value")]
    pub enabled: Option<bool>,
}

/// Propriétés d'une règle lues par GitHub et CodeQL.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RuleProperties {
    #[serde(deserialize_with = "lenient::list")]
    pub tags: Vec<String>,
    /// `very-high`, `high`, `medium`, `low`.
    #[serde(deserialize_with = "lenient::value")]
    pub precision: Option<String>,
    /// Score CVSS de 0 à 10 (texte dans CodeQL : `"7.8"`).
    #[serde(rename = "security-severity", deserialize_with = "lenient::number")]
    pub security_severity: Option<f64>,
    /// `error`, `warning`, `recommendation` (CodeQL).
    #[serde(rename = "problem.severity", deserialize_with = "lenient::value")]
    pub problem_severity: Option<String>,
    /// `problem`, `path-problem`…
    #[serde(deserialize_with = "lenient::value")]
    pub kind: Option<String>,
}

/// Niveau SARIF d'un résultat.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    None,
    Note,
    #[default]
    Warning,
    Error,
}

impl Level {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Note => "note",
            Self::Warning => "warning",
            Self::Error => "error",
        }
    }
}

/// Message : texte brut (avec des liens `[texte](id)` vers les emplacements liés et des
/// paramètres `{0}`), Markdown, ou message d'un catalogue (`id`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Message {
    #[serde(deserialize_with = "lenient::value")]
    pub text: Option<String>,
    #[serde(deserialize_with = "lenient::value")]
    pub markdown: Option<String>,
    #[serde(deserialize_with = "lenient::value")]
    pub id: Option<String>,
    #[serde(deserialize_with = "lenient::list")]
    pub arguments: Vec<String>,
}

/// Résultat (alerte).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SarifResult {
    #[serde(deserialize_with = "lenient::value")]
    pub rule_id: Option<String>,
    #[serde(deserialize_with = "lenient::value")]
    pub rule_index: Option<usize>,
    #[serde(deserialize_with = "lenient::value")]
    pub rule: Option<RuleReference>,
    /// `fail` (par défaut), `pass`, `review`, `open`, `notApplicable`, `informational`.
    #[serde(deserialize_with = "lenient::value")]
    pub kind: Option<String>,
    #[serde(deserialize_with = "lenient::value")]
    pub level: Option<Level>,
    #[serde(deserialize_with = "lenient::value")]
    pub message: Message,
    #[serde(deserialize_with = "lenient::list")]
    pub locations: Vec<Location>,
    /// Emplacements cités par le message (`[valeur fournie par l'utilisateur](1)`).
    #[serde(deserialize_with = "lenient::list")]
    pub related_locations: Vec<Location>,
    #[serde(deserialize_with = "lenient::list")]
    pub code_flows: Vec<CodeFlow>,
    /// Empreintes partielles (`primaryLocationLineHash` de CodeQL) : suivre une alerte d'une
    /// analyse à l'autre malgré les lignes déplacées.
    #[serde(deserialize_with = "lenient::value")]
    pub partial_fingerprints: BTreeMap<String, String>,
    #[serde(deserialize_with = "lenient::value")]
    pub fingerprints: BTreeMap<String, String>,
    #[serde(deserialize_with = "lenient::list")]
    pub suppressions: Vec<Suppression>,
    /// `new`, `unchanged`, `updated`, `absent`.
    #[serde(deserialize_with = "lenient::value")]
    pub baseline_state: Option<String>,
}

/// Règle désignée par un résultat : identifiant, rang dans la liste et composant (pilote ou
/// extension).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct RuleReference {
    #[serde(deserialize_with = "lenient::value")]
    pub id: Option<String>,
    #[serde(deserialize_with = "lenient::value")]
    pub index: Option<usize>,
    #[serde(deserialize_with = "lenient::value")]
    pub tool_component: Option<ToolComponentReference>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ToolComponentReference {
    #[serde(deserialize_with = "lenient::value")]
    pub name: Option<String>,
    #[serde(deserialize_with = "lenient::value")]
    pub index: Option<usize>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Location {
    /// Identifiant cité par les liens des messages.
    #[serde(deserialize_with = "lenient::value")]
    pub id: Option<i64>,
    #[serde(deserialize_with = "lenient::value")]
    pub physical_location: Option<PhysicalLocation>,
    #[serde(deserialize_with = "lenient::list")]
    pub logical_locations: Vec<LogicalLocation>,
    #[serde(deserialize_with = "lenient::value")]
    pub message: Option<Message>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PhysicalLocation {
    #[serde(deserialize_with = "lenient::value")]
    pub artifact_location: Option<ArtifactLocation>,
    #[serde(deserialize_with = "lenient::value")]
    pub region: Option<Region>,
    #[serde(deserialize_with = "lenient::value")]
    pub context_region: Option<Region>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ArtifactLocation {
    /// Adresse relative (`src/Program.cs`) ou absolue (`file:///…`), encodée en pourcentage.
    #[serde(deserialize_with = "lenient::value")]
    pub uri: Option<String>,
    /// Racine de l'adresse relative (`%SRCROOT%`).
    #[serde(deserialize_with = "lenient::value")]
    pub uri_base_id: Option<String>,
    /// Rang dans `run.artifacts`, quand `uri` manque.
    #[serde(deserialize_with = "lenient::value")]
    pub index: Option<usize>,
}

/// Zone d'un fichier : lignes et colonnes à partir de 1, colonne de fin exclue.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Region {
    #[serde(deserialize_with = "lenient::unsigned")]
    pub start_line: Option<u64>,
    #[serde(deserialize_with = "lenient::unsigned")]
    pub start_column: Option<u64>,
    #[serde(deserialize_with = "lenient::unsigned")]
    pub end_line: Option<u64>,
    #[serde(deserialize_with = "lenient::unsigned")]
    pub end_column: Option<u64>,
    #[serde(deserialize_with = "lenient::value")]
    pub snippet: Option<ArtifactContent>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ArtifactContent {
    #[serde(deserialize_with = "lenient::value")]
    pub text: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct LogicalLocation {
    #[serde(deserialize_with = "lenient::value")]
    pub name: Option<String>,
    #[serde(deserialize_with = "lenient::value")]
    pub fully_qualified_name: Option<String>,
    #[serde(deserialize_with = "lenient::value")]
    pub kind: Option<String>,
}

/// Chemin des données (requêtes `path-problem` : de la source au puits).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CodeFlow {
    #[serde(deserialize_with = "lenient::value")]
    pub message: Option<Message>,
    #[serde(deserialize_with = "lenient::list")]
    pub thread_flows: Vec<ThreadFlow>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ThreadFlow {
    #[serde(deserialize_with = "lenient::value")]
    pub id: Option<String>,
    #[serde(deserialize_with = "lenient::value")]
    pub message: Option<Message>,
    #[serde(deserialize_with = "lenient::list")]
    pub locations: Vec<ThreadFlowLocation>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ThreadFlowLocation {
    #[serde(deserialize_with = "lenient::value")]
    pub location: Option<Location>,
    #[serde(deserialize_with = "lenient::value")]
    pub nesting_level: Option<i64>,
    #[serde(deserialize_with = "lenient::value")]
    pub execution_order: Option<i64>,
    /// `essential`, `important`, `unimportant`.
    #[serde(deserialize_with = "lenient::value")]
    pub importance: Option<String>,
    #[serde(deserialize_with = "lenient::list")]
    pub kinds: Vec<String>,
}

/// Suppression d'un résultat : dans le code (`inSource` : `#pragma warning disable`,
/// `// lgtm`…) ou à part (`external` : alerte écartée sur GitHub…).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Suppression {
    #[serde(deserialize_with = "lenient::value")]
    pub kind: Option<String>,
    /// `accepted` (par défaut), `underReview`, `rejected`.
    #[serde(deserialize_with = "lenient::value")]
    pub status: Option<String>,
    #[serde(deserialize_with = "lenient::value")]
    pub justification: Option<String>,
}

impl Suppression {
    /// Suppression en vigueur : acceptée, ou sans statut (acceptée par défaut).
    pub fn is_active(&self) -> bool {
        matches!(self.status.as_deref(), None | Some("accepted"))
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Artifact {
    #[serde(deserialize_with = "lenient::value")]
    pub location: Option<ArtifactLocation>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AutomationDetails {
    #[serde(deserialize_with = "lenient::value")]
    pub id: Option<String>,
}

/// Exécution de l'outil : réussite et notifications (fichiers non extraits…).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Invocation {
    #[serde(deserialize_with = "lenient::value")]
    pub execution_successful: Option<bool>,
    #[serde(deserialize_with = "lenient::list")]
    pub tool_execution_notifications: Vec<Notification>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Notification {
    #[serde(deserialize_with = "lenient::value")]
    pub level: Option<Level>,
    #[serde(deserialize_with = "lenient::value")]
    pub message: Message,
    #[serde(deserialize_with = "lenient::list")]
    pub locations: Vec<Location>,
}

impl SarifLog {
    /// Lit un fichier SARIF (marque d'ordre des octets UTF-8 tolérée).
    pub fn parse(text: &str) -> Result<SarifLog> {
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        let value: serde_json::Value =
            serde_json::from_str(text).map_err(|e| Error::new(crate::ErrorCode::InvalidSarif).detail(e))?;
        if !value.get("runs").is_some_and(serde_json::Value::is_array) {
            return Err(err!(InvalidSarif).detail("runs"));
        }
        serde_json::from_value(value).map_err(|e| err!(InvalidSarif).detail(e))
    }

    /// Comme [`Self::parse`], depuis des octets (UTF-8).
    pub fn from_slice(bytes: &[u8]) -> Result<SarifLog> {
        Self::parse(&String::from_utf8_lossy(bytes))
    }

    /// Nombre de résultats de toutes les analyses (suppressions comprises).
    pub fn result_count(&self) -> usize {
        self.runs.iter().map(|run| run.results.len()).sum()
    }
}

/// Nombre de résultats d'un fichier SARIF (somme des résultats de chaque analyse) ; `None` s'il
/// est illisible ou sans liste `runs`. Comme `sarif_alerts` de Makeneko.
pub fn count_results(text: &str) -> Option<usize> {
    SarifLog::parse(text).ok().map(|log| log.result_count())
}

impl Run {
    /// Composant d'outil désigné par un résultat : l'extension `toolComponent.index` (ou celle
    /// qui porte ce nom), sinon le pilote.
    fn component(&self, reference: Option<&ToolComponentReference>) -> &ToolComponent {
        let Some(reference) = reference else {
            return &self.tool.driver;
        };
        let name = reference.name.as_deref();
        if name == Some(self.tool.driver.name.as_str()) {
            return &self.tool.driver;
        }
        reference
            .index
            .and_then(|i| self.tool.extensions.get(i))
            .or_else(|| self.tool.extensions.iter().find(|e| Some(e.name.as_str()) == name))
            .unwrap_or(&self.tool.driver)
    }

    /// Règle d'un résultat : par son rang dans le composant désigné (si l'identifiant
    /// concorde), sinon par son identifiant dans tous les composants.
    pub fn rule_of(&self, result: &SarifResult) -> Option<&ReportingDescriptor> {
        let reference = result.rule.as_ref();
        let id = result.rule_id.as_deref().or(reference.and_then(|r| r.id.as_deref()));
        let component = self.component(reference.and_then(|r| r.tool_component.as_ref()));
        let index = reference.and_then(|r| r.index).or(result.rule_index);
        if let Some(rule) = index.and_then(|i| component.rules.get(i)) {
            if id.is_none_or(|id| id == rule.id) {
                return Some(rule);
            }
        }
        let id = id?;
        std::iter::once(&self.tool.driver)
            .chain(&self.tool.extensions)
            .flat_map(|c| &c.rules)
            .find(|rule| rule.id == id)
    }

    /// Adresse d'un emplacement : `uri`, ou celle de l'artefact désigné par `index`.
    pub fn uri_of<'a>(&'a self, location: &'a ArtifactLocation) -> Option<&'a str> {
        location.uri.as_deref().filter(|u| !u.is_empty()).or_else(|| {
            let artifact = self.artifacts.get(location.index?)?;
            artifact.location.as_ref()?.uri.as_deref()
        })
    }
}

#[cfg(test)]
mod tests;
