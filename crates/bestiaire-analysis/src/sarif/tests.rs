//! Lecture de fichiers SARIF au format de CodeQL 2.19 (`--format sarif-latest`, C# et
//! JavaScript / TypeScript, `fixtures/sarif/`) et d'un fichier malmené.

use super::*;
use crate::{ErrorCode, Severity};

fn fixture(name: &str) -> String {
    let path = format!("{}/fixtures/sarif/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path} : {e}"))
}

#[test]
fn codeql_csharp() {
    let log = SarifLog::parse(&fixture("codeql-csharp.sarif")).unwrap();
    assert_eq!(log.version, "2.1.0");
    assert_eq!(log.result_count(), 3);
    let run = &log.runs[0];
    assert_eq!(run.tool.driver.semantic_version.as_deref(), Some("2.19.3"));
    // Règles dans le pack de requêtes (`toolComponent.index`), pas dans le pilote.
    let rule = run.rule_of(&run.results[0]).unwrap();
    assert_eq!(rule.id, "cs/sql-injection");
    assert_eq!(rule.properties.security_severity, Some(8.8));
    assert_eq!(rule.properties.problem_severity.as_deref(), Some("error"));

    let report = log.report();
    assert_eq!(report.tools[0].name, "CodeQL");
    assert_eq!(report.tools[0].category.as_deref(), Some("/language:csharp/"));
    assert_eq!(report.rules.len(), 3);
    let sql = report.rule("cs/sql-injection").unwrap();
    assert_eq!(sql.tool, "codeql/csharp-queries");
    assert_eq!(sql.severity, Severity::High);
    assert_eq!(sql.level, Level::Error);
    assert_eq!(sql.kind.as_deref(), Some("path-problem"));
    assert!(sql.help_markdown.as_deref().unwrap().contains("```csharp"));
    assert!(sql.tags.contains(&"external/cwe/cwe-089".to_owned()));

    let finding = &report.findings[0];
    assert_eq!(finding.rule_id, "cs/sql-injection");
    assert_eq!(finding.level, Level::Error);
    assert_eq!(finding.severity, Severity::High);
    assert_eq!(
        finding.message,
        "This query depends on this ASP.NET Core MVC action method parameter."
    );
    let location = finding.location.as_ref().unwrap();
    assert_eq!(location.path.as_deref(), Some("Controllers/UsersController.cs"));
    assert_eq!(
        (
            location.start_line,
            location.start_column,
            location.end_line,
            location.end_column
        ),
        (Some(42), Some(47), Some(42), Some(52))
    );
    assert_eq!(finding.fingerprint.as_deref(), Some("5d1f27a9c2c4e8b1:1"));
    assert_eq!(finding.key, "cs/sql-injection|5d1f27a9c2c4e8b1:1");
    // Chemin des données : source, étape, puits.
    assert_eq!(finding.flows.len(), 1);
    let steps = &finding.flows[0].steps;
    assert_eq!(steps.len(), 3);
    assert_eq!(steps[0].message.as_deref(), Some("name : String"));
    assert_eq!(steps[0].start_line, Some(38));
    assert_eq!(steps[2].start_line, Some(42));
    assert_eq!(finding.related[0].id, Some(1));

    // Qualité (pas de security-severity) : sévérité d'après le niveau.
    let quality = &report.findings[2];
    assert_eq!(quality.level, Level::Warning);
    assert_eq!(quality.severity, Severity::Medium);
    assert_eq!(quality.security_severity, None);
    // Adresse encodée décodée.
    assert_eq!(
        quality.location.as_ref().unwrap().path.as_deref(),
        Some("Services/Report Builder.cs")
    );
    assert_eq!(report.counts(), [0, 0, 2, 1, 0]);
    assert_eq!(report.findings[1].severity, Severity::Medium);
    assert!(run.invocations[0].execution_successful.unwrap());
}

#[test]
fn codeql_javascript() {
    let log = SarifLog::parse(&fixture("codeql-javascript.sarif")).unwrap();
    let report = log.report();
    assert_eq!(report.findings.len(), 3);
    // Règles dans le pilote, sans `toolComponent`.
    let xss = &report.findings[0];
    assert_eq!(xss.rule_id, "js/xss-through-dom");
    assert_eq!(xss.level, Level::Warning);
    assert_eq!(xss.severity, Severity::Medium);
    // Adresse prise dans `run.artifacts` (`index` seul) ; extrait du code.
    let location = xss.location.as_ref().unwrap();
    assert_eq!(location.path.as_deref(), Some("src/components/Comment.ts"));
    assert_eq!(
        location.snippet.as_deref(),
        Some("    preview.innerHTML = draft.value;\n")
    );
    assert_eq!(xss.flows[0].steps.len(), 2);

    let random = &report.findings[1];
    assert_eq!(random.severity, Severity::High);
    assert_eq!(random.security_severity, Some(7.8));
    assert_eq!(
        random.message,
        "This uses a cryptographically insecure random number generated at Math.random() in a security context."
    );

    let unused = &report.findings[2];
    assert_eq!(unused.level, Level::Note);
    assert_eq!(unused.severity, Severity::Note);
    assert!(unused.suppressed);
    assert_eq!(
        unused.suppression_justification.as_deref(),
        Some("Kept for the v1 API.")
    );
    assert_eq!(report.active().count(), 2);
    assert_eq!(report.rule("js/unused-local-variable").unwrap().help_text, None);
    assert_eq!(
        report.tools[0].category.as_deref(),
        Some("/language:javascript-typescript/")
    );
}

#[test]
fn lecture_tolerante() {
    let log = SarifLog::parse(&fixture("tolerant.sarif")).unwrap();
    assert_eq!(log.runs.len(), 2);
    // Un résultat illisible est ignoré, pas le fichier.
    assert_eq!(log.result_count(), 2);
    let report = log.report();
    let first = &report.findings[0];
    // Niveau inconnu : celui de la règle (absente), donc `warning`.
    assert_eq!(first.level, Level::Warning);
    assert_eq!(
        first.message,
        "Valeur mot de passe lue depuis config.ini sans contrôle."
    );
    let location = first.location.as_ref().unwrap();
    assert_eq!(location.path.as_deref(), Some("C:/sources/app/Config Loader.cs"));
    assert_eq!(location.start_line, Some(14));
    assert_eq!(location.end_column, None);
    // Suppression en cours d'examen : pas en vigueur.
    assert!(!first.suppressed);
    assert!(first.key.starts_with("MAISON001|C:/sources/app/Config Loader.cs:14|"));
    // `kind: pass` : niveau `none`.
    let second = &report.findings[1];
    assert_eq!(second.level, Level::None);
    assert_eq!(second.message, "Contrôle **réussi** [sans lien]");
    assert_eq!(report.tools[0].version, None);
    assert_eq!(report.tools[1].name, "");
}

#[test]
fn fichiers_invalides() {
    assert_eq!(SarifLog::parse("{}").unwrap_err().code, ErrorCode::InvalidSarif);
    assert_eq!(
        SarifLog::parse("pas du json").unwrap_err().code,
        ErrorCode::InvalidSarif
    );
    assert_eq!(
        SarifLog::parse(r#"{"runs": {}}"#).unwrap_err().code,
        ErrorCode::InvalidSarif
    );
    // Comme `sarif_alerts` de Makeneko.
    let sarif = r#"{"runs":[{"results":[{},{}]},{"results":[{}]},{"tool":{}}]}"#;
    assert_eq!(count_results(sarif), Some(3));
    assert_eq!(count_results("{}"), None);
    assert_eq!(
        count_results("\u{feff}{\"runs\":[]}"),
        Some(0),
        "marque d'ordre des octets"
    );
    assert_eq!(SarifLog::from_slice(b"{\"runs\":[]}").unwrap().runs.len(), 0);
}

#[test]
fn messages_en_texte_brut() {
    let text = |t: &str| {
        plain_message(&Message {
            text: Some(t.into()),
            arguments: vec!["a".into()],
            ..Message::default()
        })
    };
    assert_eq!(
        text("voir [ce paramètre](1) et [l'autre](2)"),
        "voir ce paramètre et l'autre"
    );
    assert_eq!(text("[lien [imbriqué](3)](1)"), "lien imbriqué");
    assert_eq!(text("source [{0}](1) vers [{0}.x](2)"), "source a vers a.x");
    assert_eq!(text("tableau [0] et {0} {1}"), "tableau [0] et a {1}");
    assert_eq!(text(r"\[pas un lien\](1)"), "[pas un lien](1)");
    assert_eq!(text("crochet [ ouvert"), "crochet [ ouvert");
    assert_eq!(plain_message(&Message::default()), "");
}

#[test]
fn modele_serialise_en_camel_case() {
    let log = SarifLog::parse(&fixture("codeql-javascript.sarif")).unwrap();
    let value = serde_json::to_value(log.report()).unwrap();
    let finding = &value["findings"][0];
    assert_eq!(finding["ruleId"], "js/xss-through-dom");
    assert_eq!(finding["severity"], "medium");
    assert_eq!(finding["location"]["startLine"], 27);
    assert!(value["rules"][0]["helpMarkdown"].as_str().is_some());
}
