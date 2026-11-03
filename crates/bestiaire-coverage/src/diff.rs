//! Couverture d'un diff : parmi les lignes modifiées (sur une branche, dans une PR), celles
//! qu'aucun test n'exécute.
//!
//! L'application donne les lignes ajoutées ou modifiées par fichier (de `git diff`, de
//! l'hébergeur…) ; une ligne que le rapport n'instrumente pas (commentaire, accolade, ligne
//! vide, fichier hors des projets couverts) ne compte pas.

use serde::{Deserialize, Serialize};

use crate::model::{CoverageReport, FileCoverage, LineStatus, normalize_path};

/// Lignes modifiées d'un fichier.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChangedLines {
    /// Absolu, ou relatif (alors comparé à la fin des chemins du rapport).
    pub path: String,
    /// Numéros des lignes (1 pour la première), dans n'importe quel ordre.
    pub lines: Vec<u32>,
}

/// Couverture des lignes modifiées d'un fichier.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiffFile {
    /// Le chemin des lignes modifiées, tel quel.
    pub path: String,
    /// Lignes modifiées instrumentées.
    pub coverable: u32,
    /// Celles qu'un test exécute.
    pub covered: u32,
    /// Lignes modifiées jamais exécutées, dans l'ordre.
    pub uncovered: Vec<u32>,
    /// Lignes modifiées exécutées dont une branche n'est jamais prise.
    pub partial: Vec<u32>,
}

/// Couverture d'un diff : les fichiers modifiés que le rapport instrumente.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiffCoverage {
    pub files: Vec<DiffFile>,
    pub coverable: u32,
    pub covered: u32,
}

impl DiffCoverage {
    /// Part des lignes modifiées couvertes (0 à 1) ; `None` sans ligne instrumentée.
    pub fn rate(&self) -> Option<f64> {
        (self.coverable > 0).then(|| f64::from(self.covered) / f64::from(self.coverable))
    }
}

/// Le fichier du rapport qui correspond à `path` : même chemin, ou chemin du rapport qui finit
/// par `/<path>` pour un chemin relatif (casse ignorée pour un chemin Windows).
fn find<'a>(report: &'a CoverageReport, path: &str) -> Option<&'a FileCoverage> {
    let wanted = normalize_path(path);
    if let Some(file) = report.file(&wanted) {
        return Some(file);
    }
    let suffix = format!("/{}", wanted.trim_start_matches('/'));
    report.files.iter().find(|f| {
        let windows = f.path.as_bytes().get(1) == Some(&b':');
        if windows {
            f.path.to_ascii_lowercase().ends_with(&suffix.to_ascii_lowercase())
        } else {
            f.path.ends_with(&suffix)
        }
    })
}

/// Lignes modifiées couvertes ou non.
pub fn diff_coverage(report: &CoverageReport, changes: &[ChangedLines]) -> DiffCoverage {
    let mut result = DiffCoverage::default();
    for change in changes {
        let Some(file) = find(report, &change.path) else {
            continue;
        };
        let mut lines = change.lines.clone();
        lines.sort_unstable();
        lines.dedup();
        let mut entry = DiffFile {
            path: change.path.clone(),
            ..DiffFile::default()
        };
        for number in lines {
            let Some(line) = file.line(number) else { continue };
            entry.coverable += 1;
            match line.status() {
                LineStatus::Uncovered => entry.uncovered.push(number),
                LineStatus::Partial => {
                    entry.covered += 1;
                    entry.partial.push(number);
                }
                LineStatus::Covered => entry.covered += 1,
            }
        }
        if entry.coverable > 0 {
            result.coverable += entry.coverable;
            result.covered += entry.covered;
            result.files.push(entry);
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lignes_modifiees_du_rapport_coverlet() {
        let mut report = crate::cobertura::parse(include_str!("../fixtures/cobertura-coverlet-collector.xml"))
            .unwrap()
            .report;
        report.resolve(&["/".to_owned()], None);
        let changes = vec![
            // 7 : signature (non instrumentée), 9 : condition à moitié prise, 10 et 11 : jamais
            // exécutées, 13 : couverte.
            ChangedLines {
                path: "Calc/Calculator.cs".into(),
                lines: vec![13, 11, 10, 9, 7, 9],
            },
            ChangedLines {
                path: "README.md".into(),
                lines: vec![1, 2],
            },
        ];
        let diff = diff_coverage(&report, &changes);
        assert_eq!(
            diff,
            DiffCoverage {
                files: vec![DiffFile {
                    path: "Calc/Calculator.cs".into(),
                    coverable: 4,
                    covered: 2,
                    uncovered: vec![10, 11],
                    partial: vec![9],
                }],
                coverable: 4,
                covered: 2,
            }
        );
        assert_eq!(diff.rate(), Some(0.5));
        assert_eq!(diff_coverage(&report, &[]).rate(), None);
        let absolute = diff_coverage(
            &report,
            &[ChangedLines {
                path: "/home/dev/calc/Calc/Calculator.cs".into(),
                lines: vec![26],
            }],
        );
        assert_eq!(absolute.files[0].uncovered, vec![26]);
    }
}
