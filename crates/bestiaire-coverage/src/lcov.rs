//! LCOV (`lcov.info`, `coverage.info`) : le format de lcov / gcov, d'Istanbul (`lcov`,
//! `lcovonly`), de c8 et de coverlet (`-f lcov`).
//!
//! ```text
//! TN:
//! SF:src/math.ts
//! DA:2,1
//! BRDA:2,0,0,1
//! BRDA:2,0,1,-
//! end_of_record
//! ```
//!
//! `DA:<ligne>,<passages>[,<somme>]` ; `BRDA:<ligne>,<bloc>,<branche>,<prises>` (`-` : jamais
//! évaluée). Les fonctions (`FN`, `FNDA`) et les totaux (`LF`, `LH`, `BRF`, `BRH`) sont
//! ignorés : ils se déduisent des lignes. Les chemins (`SF`) d'Istanbul et de c8 sont souvent
//! relatifs au dossier du projet.

use crate::model::{CoverageReport, LineCoverage, ReportBuilder};
use crate::{Error, Result};

/// Lit un rapport LCOV.
pub fn parse(text: &str) -> Result<CoverageReport> {
    let mut builder = ReportBuilder::default();
    let mut file: Option<String> = None;
    let mut records = 0usize;
    for (index, raw) in text.trim_start_matches('\u{feff}').lines().enumerate() {
        let line = raw.trim();
        let Some((key, value)) = line.split_once(':') else {
            if line == "end_of_record" {
                file = None;
            }
            continue;
        };
        let bad = || Error::invalid(format!("ligne {} : {line}", index + 1));
        match key {
            "SF" => {
                file = Some(value.trim().to_owned());
                records += 1;
            }
            "DA" => {
                let Some(path) = &file else { return Err(bad()) };
                let mut parts = value.split(',');
                let number = parts
                    .next()
                    .and_then(|n| n.trim().parse::<u32>().ok())
                    .ok_or_else(bad)?;
                let hits = parts.next().map(str::trim).ok_or_else(bad)?;
                // Certains outils écrivent des passages négatifs ou décimaux.
                let hits = hits
                    .parse::<u64>()
                    .ok()
                    .or_else(|| hits.parse::<f64>().ok().map(|h| h.max(0.0) as u64))
                    .ok_or_else(bad)?;
                builder.line(path, None, LineCoverage::new(number, hits));
            }
            "BRDA" => {
                let Some(path) = &file else { return Err(bad()) };
                let parts: Vec<&str> = value.split(',').map(str::trim).collect();
                let [number, _, _, taken] = parts.as_slice() else {
                    return Err(bad());
                };
                let number = number.parse::<u32>().map_err(|_| bad())?;
                let taken = if *taken == "-" {
                    0
                } else {
                    taken.parse::<u64>().unwrap_or(0)
                };
                builder.branch(path, None, number, taken);
            }
            _ => {}
        }
    }
    if records == 0 && !text.trim().is_empty() {
        return Err(Error::invalid("aucun enregistrement SF:"));
    }
    Ok(builder.finish())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{LineStatus, Totals};

    #[test]
    fn coverlet_console() {
        let report = parse(include_str!("../fixtures/lcov-coverlet-console.info")).unwrap();
        let file = report.file("/home/dev/calc/Calc/Calculator.cs").unwrap();
        // LF:17 LH:10 BRF:8 BRH:3
        assert_eq!(
            file.totals(),
            Totals {
                lines: 17,
                covered_lines: 10,
                branches: 8,
                covered_branches: 3
            }
        );
        assert_eq!(file.line(18).unwrap().status(), LineStatus::Partial);
    }

    #[test]
    fn vitest_v8() {
        let report = parse(include_str!("../fixtures/lcov-vitest-v8.info")).unwrap();
        let file = report.file("src/math.ts").unwrap();
        // LF:8 LH:3 BRF:8 BRH:2
        assert_eq!(
            file.totals(),
            Totals {
                lines: 8,
                covered_lines: 3,
                branches: 8,
                covered_branches: 2
            }
        );
        assert_eq!(file.line(12).unwrap(), &LineCoverage::new(12, 1).with_branches(1, 4));
    }

    #[test]
    fn erreurs() {
        assert!(parse("DA:1,1\n").is_err());
        assert!(parse("SF:a.js\nDA:x,1\n").is_err());
        assert!(parse("bonjour\n").is_err());
        assert!(parse("").unwrap().is_empty());
        let report = parse("SF:a.js\nDA:1,-2\nBRDA:1,0,0,-\nend_of_record\n").unwrap();
        assert_eq!(report.files[0].lines, vec![LineCoverage::new(1, 0).with_branches(0, 1)]);
    }
}
