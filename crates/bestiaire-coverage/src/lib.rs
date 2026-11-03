//! Couverture de code de la suite Bestiaire, sans Tauri et sans texte traduit :
//!
//! - lecteurs des rapports des outils que les projets ont déjà : [`cobertura`] (coverlet,
//!   Microsoft.CodeCoverage, et l'écriture d'un rapport), [`opencover`] (coverlet, OpenCover),
//!   [`lcov`] (Istanbul, c8, coverlet) et [`istanbul`] (`coverage-final.json` de Vitest, Jest,
//!   nyc) ; [`detect`] reconnaît le format d'un texte ;
//! - un modèle commun ([`CoverageReport`] → [`FileCoverage`] → [`LineCoverage`] : passages et
//!   branches), ses totaux ([`Totals`]), la fusion de plusieurs rapports
//!   ([`CoverageReport::merge`]) et les chemins situés dans l'espace de travail
//!   ([`CoverageReport::resolve`], [`CoverageReport::relative_to`]) ;
//! - les rapports d'un dossier ([`find_reports`], [`read_dir`]) et d'un fichier ([`read_file`]) ;
//! - la couverture des lignes modifiées d'un diff ([`diff::diff_coverage`]) ;
//! - [`Error`] : erreurs codées `{ code, subject?, detail? }` ([`ErrorCode`]).
//!
//! Aucun outil n'est fourni ni lancé : l'application pilote le collecteur du projet et lit ses
//! rapports ici. Décision : ADR 0014 de Baku (`docs/adr/0014-code-coverage.md`). Corriger ici,
//! puis monter le sous-module dans chaque application (docs/KIT.md).

pub mod cobertura;
pub mod diff;
mod error;
pub mod istanbul;
pub mod lcov;
mod model;
pub mod opencover;
mod xml;

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

pub use diff::{ChangedLines, DiffCoverage, DiffFile, diff_coverage};
pub use error::{Error, ErrorCode, Result};
pub use model::{
    CoverageReport, FileCoverage, LineCoverage, LineStatus, ReportBuilder, Totals, is_absolute, join_path,
    normalize_path,
};

/// Format d'un rapport.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Format {
    Cobertura,
    OpenCover,
    Lcov,
    Istanbul,
}

/// Format d'un texte d'après son début ; `None` s'il n'en a aucun connu.
pub fn detect(text: &str) -> Option<Format> {
    let text = text.trim_start_matches('\u{feff}').trim_start();
    if text.starts_with('{') {
        return Some(Format::Istanbul);
    }
    if text.starts_with('<') {
        // L'élément racine, après la déclaration XML, les commentaires et le DOCTYPE.
        let mut rest = text;
        while let Some(after) = rest.strip_prefix('<') {
            if after.starts_with('?') || after.starts_with('!') {
                let end = if after.starts_with("!--") {
                    after.find("-->").map(|i| i + 3)
                } else {
                    after.find('>').map(|i| i + 1)
                };
                rest = after[end?..].trim_start();
                continue;
            }
            let name: String = after
                .chars()
                .take_while(|c| !c.is_whitespace() && *c != '>' && *c != '/')
                .collect();
            let local = name.rsplit(':').next().unwrap_or(&name);
            return match local {
                "coverage" => Some(Format::Cobertura),
                "CoverageSession" => Some(Format::OpenCover),
                _ => None,
            };
        }
        return None;
    }
    let lcov = text
        .lines()
        .take(50)
        .any(|l| l.starts_with("SF:") || l.starts_with("TN:"));
    lcov.then_some(Format::Lcov)
}

/// Lit un texte d'un format donné ; les chemins restent ceux du rapport (Cobertura : voir
/// [`cobertura::parse`] pour ses `sources`).
pub fn parse_as(format: Format, text: &str) -> Result<CoverageReport> {
    match format {
        Format::Cobertura => cobertura::parse(text).map(|d| d.report),
        Format::OpenCover => opencover::parse(text),
        Format::Lcov => lcov::parse(text),
        Format::Istanbul => istanbul::parse(text),
    }
}

/// Lit un texte d'un format reconnu et situe ses chemins : `sources` de Cobertura, sinon
/// `base` (le dossier où les tests ont tourné).
pub fn parse(text: &str, base: Option<&Path>) -> Result<(Format, CoverageReport)> {
    let format = detect(text).ok_or_else(|| Error::new(ErrorCode::UnknownFormat))?;
    let (mut report, sources) = match format {
        Format::Cobertura => {
            let document = cobertura::parse(text)?;
            (document.report, document.sources)
        }
        _ => (parse_as(format, text)?, Vec::new()),
    };
    report.resolve(&sources, base);
    Ok((format, report))
}

/// Lit un fichier de rapport (voir [`parse`]) ; les erreurs ont le fichier pour sujet.
pub fn read_file(path: &Path, base: Option<&Path>) -> Result<(Format, CoverageReport)> {
    let subject = path.to_string_lossy().into_owned();
    let text = std::fs::read_to_string(path).map_err(|e| Error::new(ErrorCode::Io).subject(&subject).detail(e))?;
    parse(&text, base).map_err(|e| e.subject(subject))
}

/// Profondeur de recherche des rapports dans un dossier (coverlet et Microsoft écrivent dans
/// `<dossier>/<guid>/`).
const MAX_DEPTH: usize = 4;

/// Nom d'un fichier de rapport connu : `*.cobertura.xml`, `cobertura.xml`, `*.opencover.xml`,
/// `lcov.info`, `*.lcov`, `coverage.info`, `coverage-final.json`.
pub fn is_report_name(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    name.ends_with(".cobertura.xml")
        || name == "cobertura.xml"
        || name == "cobertura-coverage.xml"
        || name.ends_with(".opencover.xml")
        || name == "lcov.info"
        || name.ends_with(".lcov")
        || name == "coverage.info"
        || name == "coverage-final.json"
}

/// Fichiers de rapport d'un dossier et de ses sous-dossiers, dans l'ordre des chemins.
pub fn find_reports(dir: &Path) -> Vec<PathBuf> {
    fn walk(dir: &Path, depth: usize, found: &mut Vec<PathBuf>) {
        let Ok(entries) = std::fs::read_dir(dir) else { return };
        for entry in entries.flatten() {
            let path = entry.path();
            let Ok(kind) = entry.file_type() else { continue };
            if kind.is_dir() && depth < MAX_DEPTH {
                walk(&path, depth + 1, found);
            } else if kind.is_file() && is_report_name(&entry.file_name().to_string_lossy()) {
                found.push(path);
            }
        }
    }
    let mut found = Vec::new();
    walk(dir, 0, &mut found);
    found.sort();
    found
}

/// Tous les rapports d'un dossier, réunis ([`CoverageReport::merge`]) ; `None` s'il n'y en a
/// aucun. Un rapport illisible est une erreur : l'application la montre plutôt qu'une
/// couverture incomplète.
pub fn read_dir(dir: &Path, base: Option<&Path>) -> Result<Option<CoverageReport>> {
    let mut merged: Option<CoverageReport> = None;
    for path in find_reports(dir) {
        let (_, report) = read_file(&path, base)?;
        match &mut merged {
            Some(all) => all.merge(report),
            None => merged = Some(report),
        }
    }
    Ok(merged)
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURES: &[(&str, Format)] = &[
        ("cobertura-coverlet-collector.xml", Format::Cobertura),
        ("cobertura-microsoft.xml", Format::Cobertura),
        ("opencover-coverlet-console.xml", Format::OpenCover),
        ("lcov-coverlet-console.info", Format::Lcov),
        ("lcov-vitest-v8.info", Format::Lcov),
        ("istanbul-vitest-v8.json", Format::Istanbul),
    ];

    fn fixture(name: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures").join(name)
    }

    #[test]
    fn formats_reconnus() {
        for (name, format) in FIXTURES {
            let text = std::fs::read_to_string(fixture(name)).unwrap();
            assert_eq!(detect(&text), Some(*format), "{name}");
        }
        assert_eq!(
            detect("<?xml version=\"1.0\"?>\n<!-- x -->\n<!DOCTYPE coverage SYSTEM \"x.dtd\">\n<coverage>"),
            Some(Format::Cobertura)
        );
        assert_eq!(detect("<html>"), None);
        assert_eq!(detect("bonjour"), None);
        assert_eq!(detect("<?xml"), None);
    }

    #[test]
    fn memes_totaux_pour_tous_les_formats_de_coverlet() {
        let base = Path::new("/home/dev/calc");
        let totals: Vec<Totals> = [
            "cobertura-coverlet-collector.xml",
            "opencover-coverlet-console.xml",
            "lcov-coverlet-console.info",
        ]
        .iter()
        .map(|name| {
            let (_, report) = read_file(&fixture(name), Some(base)).unwrap();
            assert_eq!(report.files[0].path, "/home/dev/calc/Calc/Calculator.cs", "{name}");
            report.totals()
        })
        .collect();
        assert!(totals.windows(2).all(|w| w[0] == w[1]), "{totals:?}");
    }

    #[test]
    fn dossier_de_rapports() {
        let dir = tempfile::tempdir().unwrap();
        let guid = dir.path().join("ac98d703");
        std::fs::create_dir_all(&guid).unwrap();
        std::fs::copy(
            fixture("cobertura-coverlet-collector.xml"),
            guid.join("coverage.cobertura.xml"),
        )
        .unwrap();
        std::fs::copy(
            fixture("istanbul-vitest-v8.json"),
            dir.path().join("coverage-final.json"),
        )
        .unwrap();
        std::fs::write(dir.path().join("results.trx"), "<TestRun />").unwrap();
        assert_eq!(find_reports(dir.path()).len(), 2);
        let report = read_dir(dir.path(), None).unwrap().unwrap();
        let paths: Vec<&str> = report.files.iter().map(|f| f.path.as_str()).collect();
        assert_eq!(
            paths,
            vec!["/home/dev/calc/Calc/Calculator.cs", "/home/dev/web/src/math.ts"]
        );
        assert_eq!(read_dir(&guid.join("vide"), None).unwrap(), None);

        std::fs::write(dir.path().join("lcov.info"), "<html>").unwrap();
        let error = read_dir(dir.path(), None).unwrap_err();
        assert!(error.is(ErrorCode::UnknownFormat), "{error}");
        assert!(error.subject.unwrap().ends_with("lcov.info"));
        let error = read_file(&dir.path().join("absent.info"), None).unwrap_err();
        assert!(error.is(ErrorCode::Io), "{error}");
    }
}
