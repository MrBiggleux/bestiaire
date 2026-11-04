//! Vue à plat d'un fichier SARIF pour une interface : les règles citées (aide comprise) et les
//! résultats avec leur niveau et leur sévérité résolus, leur emplacement, les emplacements
//! liés et les étapes de leurs chemins de données. Sérialisée en camelCase.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::{Level, Location, Message, ReportingDescriptor, Run, SarifLog, SarifResult};
use crate::Severity;

/// Outil d'une analyse.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolInfo {
    pub name: String,
    pub version: Option<String>,
    /// Catégorie de l'analyse (`automationDetails.id`).
    pub category: Option<String>,
}

/// Règle citée par au moins un résultat.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Rule {
    pub id: String,
    /// Outil (ou pack de requêtes) qui la définit.
    pub tool: String,
    pub name: Option<String>,
    pub short_description: Option<String>,
    pub full_description: Option<String>,
    /// Aide en texte brut.
    pub help_text: Option<String>,
    /// Aide en Markdown (à préférer quand l'interface sait l'afficher).
    pub help_markdown: Option<String>,
    pub help_uri: Option<String>,
    /// Niveau par défaut de ses résultats (`warning` si la règle n'en donne pas).
    pub level: Level,
    pub security_severity: Option<f64>,
    pub severity: Severity,
    pub precision: Option<String>,
    pub tags: Vec<String>,
    /// `problem`, `path-problem`…
    pub kind: Option<String>,
}

/// Emplacement : fichier (adresse décodée, relative à la racine des sources le plus souvent),
/// zone, message de l'étape.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Place {
    /// Identifiant cité par les liens du message du résultat (`[texte](1)`).
    pub id: Option<i64>,
    pub path: Option<String>,
    pub start_line: Option<u64>,
    pub start_column: Option<u64>,
    pub end_line: Option<u64>,
    /// Exclue (SARIF).
    pub end_column: Option<u64>,
    pub message: Option<String>,
    pub snippet: Option<String>,
}

/// Chemin des données d'un résultat : de la source au puits.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Flow {
    pub message: Option<String>,
    pub steps: Vec<Place>,
}

/// Résultat prêt à afficher.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Finding {
    /// Clé stable d'une analyse à l'autre : règle et empreinte, à défaut règle, fichier,
    /// ligne et message (pour écarter un résultat localement).
    pub key: String,
    pub rule_id: String,
    pub tool: String,
    pub category: Option<String>,
    /// Niveau résolu : celui du résultat, sinon `none` pour un résultat qui n'est pas un échec
    /// (`kind` autre que `fail`), sinon celui de la règle, sinon `warning`.
    pub level: Level,
    /// D'après `security-severity` si la règle en a un, sinon d'après le niveau.
    pub severity: Severity,
    pub security_severity: Option<f64>,
    /// Message en texte brut (liens remplacés par leur texte, paramètres remplacés).
    pub message: String,
    pub location: Option<Place>,
    pub related: Vec<Place>,
    pub flows: Vec<Flow>,
    /// `primaryLocationLineHash` (CodeQL), sinon la première empreinte.
    pub fingerprint: Option<String>,
    /// Supprimé dans le code ou à part (suppression acceptée).
    pub suppressed: bool,
    pub suppression_justification: Option<String>,
    pub baseline_state: Option<String>,
    /// Rang de l'analyse dans le fichier.
    pub run: usize,
}

/// Règles citées et résultats d'un fichier SARIF.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SarifReport {
    pub tools: Vec<ToolInfo>,
    pub rules: Vec<Rule>,
    pub findings: Vec<Finding>,
}

impl SarifReport {
    pub fn rule(&self, id: &str) -> Option<&Rule> {
        self.rules.iter().find(|r| r.id == id)
    }

    /// Résultats non supprimés.
    pub fn active(&self) -> impl Iterator<Item = &Finding> {
        self.findings.iter().filter(|f| !f.suppressed)
    }

    /// Nombre de résultats non supprimés par sévérité, de `note` à `critical`.
    pub fn counts(&self) -> [usize; 5] {
        let mut counts = [0; 5];
        for finding in self.active() {
            counts[finding.severity.rank() as usize] += 1;
        }
        counts
    }
}

impl SarifLog {
    /// Vue à plat : règles citées (une fois chacune) et résultats de toutes les analyses.
    pub fn report(&self) -> SarifReport {
        let mut report = SarifReport::default();
        let mut known: HashMap<String, usize> = HashMap::new();
        for (index, run) in self.runs.iter().enumerate() {
            let tool = &run.tool.driver;
            let category = run.automation_details.as_ref().and_then(|a| a.id.clone());
            report.tools.push(ToolInfo {
                name: tool.name.clone(),
                version: tool.semantic_version.clone().or_else(|| tool.version.clone()),
                category: category.clone(),
            });
            for result in &run.results {
                let rule = run.rule_of(result);
                let rule_id = result
                    .rule_id
                    .clone()
                    .or_else(|| result.rule.as_ref().and_then(|r| r.id.clone()))
                    .or_else(|| rule.map(|r| r.id.clone()))
                    .unwrap_or_default();
                let rule_info = match known.get(&rule_id) {
                    Some(&i) => report.rules[i].clone(),
                    None => {
                        let info = rule_info(run, rule, &rule_id);
                        known.insert(rule_id.clone(), report.rules.len());
                        report.rules.push(info.clone());
                        info
                    }
                };
                report
                    .findings
                    .push(finding(run, index, result, &rule_id, &rule_info, category.clone()));
            }
        }
        report
    }
}

fn rule_info(run: &Run, rule: Option<&ReportingDescriptor>, id: &str) -> Rule {
    let text = |m: &Option<Message>| m.as_ref().map(plain_message).filter(|t| !t.is_empty());
    let level = rule
        .and_then(|r| r.default_configuration.as_ref())
        .and_then(|c| c.level)
        .unwrap_or_default();
    let security_severity = rule.and_then(|r| r.properties.security_severity);
    let tool = rule
        .and_then(|rule| {
            std::iter::once(&run.tool.driver)
                .chain(&run.tool.extensions)
                .find(|c| c.rules.iter().any(|r| std::ptr::eq(r, rule)))
        })
        .unwrap_or(&run.tool.driver)
        .name
        .clone();
    Rule {
        id: id.to_owned(),
        tool,
        name: rule.and_then(|r| r.name.clone()),
        short_description: rule.and_then(|r| text(&r.short_description)),
        full_description: rule.and_then(|r| text(&r.full_description)),
        help_text: rule.and_then(|r| r.help.as_ref()?.text.clone()),
        help_markdown: rule.and_then(|r| r.help.as_ref()?.markdown.clone()),
        help_uri: rule.and_then(|r| r.help_uri.clone()),
        level,
        security_severity,
        severity: severity(security_severity, level),
        precision: rule.and_then(|r| r.properties.precision.clone()),
        tags: rule.map(|r| r.properties.tags.clone()).unwrap_or_default(),
        kind: rule.and_then(|r| r.properties.kind.clone()),
    }
}

fn severity(security_severity: Option<f64>, level: Level) -> Severity {
    match security_severity {
        Some(score) => Severity::from_score(score),
        None => Severity::parse(level.as_str()),
    }
}

fn finding(
    run: &Run,
    index: usize,
    result: &SarifResult,
    rule_id: &str,
    rule: &Rule,
    category: Option<String>,
) -> Finding {
    let level = result.level.unwrap_or_else(|| match result.kind.as_deref() {
        Some(kind) if kind != "fail" => Level::None,
        _ => rule.level,
    });
    let location = result.locations.first().map(|l| place(run, l));
    let fingerprint = result
        .partial_fingerprints
        .get("primaryLocationLineHash")
        .or_else(|| result.partial_fingerprints.values().next())
        .or_else(|| result.fingerprints.values().next())
        .cloned();
    let message = plain_message(&result.message);
    let key = match &fingerprint {
        Some(fingerprint) => format!("{rule_id}|{fingerprint}"),
        None => {
            let path = location.as_ref().and_then(|l| l.path.clone()).unwrap_or_default();
            let line = location.as_ref().and_then(|l| l.start_line).unwrap_or(0);
            format!("{rule_id}|{path}:{line}|{message}")
        }
    };
    let suppression = result.suppressions.iter().find(|s| s.is_active());
    Finding {
        key,
        rule_id: rule_id.to_owned(),
        tool: run.tool.driver.name.clone(),
        category,
        level,
        severity: severity(rule.security_severity, level),
        security_severity: rule.security_severity,
        message,
        location,
        related: result.related_locations.iter().map(|l| place(run, l)).collect(),
        flows: result
            .code_flows
            .iter()
            .flat_map(|flow| {
                flow.thread_flows.iter().map(move |thread| Flow {
                    message: thread
                        .message
                        .as_ref()
                        .or(flow.message.as_ref())
                        .map(plain_message)
                        .filter(|m| !m.is_empty()),
                    steps: thread
                        .locations
                        .iter()
                        .filter_map(|step| step.location.as_ref().map(|l| place(run, l)))
                        .collect(),
                })
            })
            .collect(),
        fingerprint,
        suppressed: suppression.is_some(),
        suppression_justification: suppression.and_then(|s| s.justification.clone()),
        baseline_state: result.baseline_state.clone(),
        run: index,
    }
}

fn place(run: &Run, location: &Location) -> Place {
    let physical = location.physical_location.as_ref();
    let region = physical.and_then(|p| p.region.as_ref());
    Place {
        id: location.id,
        path: physical
            .and_then(|p| p.artifact_location.as_ref())
            .and_then(|a| run.uri_of(a))
            .map(uri_to_path),
        start_line: region.and_then(|r| r.start_line),
        start_column: region.and_then(|r| r.start_column),
        // Sans ligne de fin, la zone tient sur la ligne de début (SARIF § 3.30.7).
        end_line: region.and_then(|r| r.end_line.or(r.start_line)),
        end_column: region.and_then(|r| r.end_column),
        message: location.message.as_ref().map(plain_message).filter(|m| !m.is_empty()),
        snippet: region.and_then(|r| r.snippet.as_ref()?.text.clone()),
    }
}

/// Adresse SARIF → chemin : `file://` retiré, `%20` et autres décodés ; une adresse relative
/// reste relative (à la racine des sources).
fn uri_to_path(uri: &str) -> String {
    let path = match uri.strip_prefix("file://") {
        // `file:///C:/src/a.cs` → `C:/src/a.cs`, `file:///home/a.cs` → `/home/a.cs`.
        Some(rest) => {
            let rest = rest.strip_prefix("localhost").unwrap_or(rest);
            let bytes = rest.as_bytes();
            if bytes.len() > 2 && bytes[0] == b'/' && bytes[2] == b':' {
                &rest[1..]
            } else {
                rest
            }
        }
        None => uri,
    };
    percent_decode(path)
}

fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).ok();
            if let Some(byte) = hex.and_then(|h| u8::from_str_radix(h, 16).ok()) {
                out.push(byte);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Texte brut d'un message : `text` (sinon `markdown`, sinon `id`), paramètres `{0}`
/// remplacés par `arguments`, liens `[texte](cible)` remplacés par leur texte, `\[` et `\]`
/// rendus tels quels.
pub fn plain_message(message: &Message) -> String {
    let text = message
        .text
        .as_deref()
        .or(message.markdown.as_deref())
        .or(message.id.as_deref())
        .unwrap_or_default();
    let mut out = String::with_capacity(text.len());
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        match chars[i] {
            '\\' if matches!(chars.get(i + 1), Some('[' | ']' | '\\')) => {
                out.push(chars[i + 1]);
                i += 2;
            }
            '[' => match link_end(&chars, i) {
                Some((label, next)) => {
                    // Le libellé garde les paramètres du message : `[{0}](1)`.
                    out.push_str(&plain_message(&Message {
                        text: Some(label),
                        arguments: message.arguments.clone(),
                        ..Message::default()
                    }));
                    i = next;
                }
                None => {
                    out.push('[');
                    i += 1;
                }
            },
            '{' => {
                let digits: String = chars[i + 1..].iter().take_while(|c| c.is_ascii_digit()).collect();
                let close = i + 1 + digits.len();
                match (digits.parse::<usize>(), chars.get(close)) {
                    (Ok(n), Some('}')) if n < message.arguments.len() => {
                        out.push_str(&message.arguments[n]);
                        i = close + 1;
                    }
                    _ => {
                        out.push('{');
                        i += 1;
                    }
                }
            }
            c => {
                out.push(c);
                i += 1;
            }
        }
    }
    out
}

/// `[texte](cible)` qui commence en `start` : le texte et la position qui suit la parenthèse.
fn link_end(chars: &[char], start: usize) -> Option<(String, usize)> {
    let mut depth = 0;
    let mut i = start;
    let mut label = String::new();
    loop {
        let c = *chars.get(i)?;
        match c {
            '\\' if i > start => {
                label.push(c);
                label.push(*chars.get(i + 1)?);
                i += 2;
                continue;
            }
            '[' => depth += 1,
            ']' => {
                depth -= 1;
                if depth == 0 {
                    break;
                }
            }
            _ => {}
        }
        if i > start {
            label.push(c);
        }
        i += 1;
    }
    if chars.get(i + 1) != Some(&'(') {
        return None;
    }
    let close = chars[i + 2..].iter().position(|c| *c == ')')? + i + 2;
    Some((label, close + 1))
}
