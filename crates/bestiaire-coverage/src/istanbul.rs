//! Istanbul (`coverage-final.json`) : le format de `@vitest/coverage-v8` et
//! `@vitest/coverage-istanbul` (`reporter: 'json'`), de Jest (`--coverageReporters=json`), de nyc
//! et de c8.
//!
//! ```json
//! { "/src/math.ts": { "path": "/src/math.ts",
//!     "statementMap": { "0": { "start": { "line": 2, "column": 2 }, "end": { … } } },
//!     "s": { "0": 1 },
//!     "branchMap": { "0": { "loc": { "start": { "line": 2 } }, "locations": [ … ], "line": 2 } },
//!     "b": { "0": [1, 0] },
//!     "fnMap": { … }, "f": { … } } }
//! ```
//!
//! Comme `istanbul-lib-coverage` : une ligne prend le plus grand nombre de passages des
//! instructions qui y commencent ; chaque emplacement d'une branche est une branche de sa
//! ligne. Les anciennes versions de nyc enveloppent chaque fichier dans `data`.

use serde_json::Value;

use crate::model::{CoverageReport, LineCoverage, ReportBuilder};
use crate::{Error, Result};

fn line_of(location: &Value) -> Option<u32> {
    location
        .get("start")?
        .get("line")?
        .as_u64()
        .and_then(|l| u32::try_from(l).ok())
}

fn count(value: Option<&Value>) -> u64 {
    value
        .and_then(|v| v.as_u64().or_else(|| v.as_f64().map(|f| f.max(0.0) as u64)))
        .unwrap_or(0)
}

/// Lit un rapport Istanbul.
pub fn parse(text: &str) -> Result<CoverageReport> {
    let json: Value = serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(Error::invalid)?;
    let Value::Object(entries) = json else {
        return Err(Error::invalid("objet JSON attendu"));
    };
    let mut builder = ReportBuilder::default();
    for (key, entry) in &entries {
        let entry = entry.get("data").filter(|d| d.is_object()).unwrap_or(entry);
        let (Some(statements), Some(hits)) = (
            entry.get("statementMap").and_then(Value::as_object),
            entry.get("s").and_then(Value::as_object),
        ) else {
            return Err(Error::invalid(format!("{key} : statementMap et s attendus")));
        };
        let path = entry.get("path").and_then(Value::as_str).unwrap_or(key);
        for (id, location) in statements {
            if let Some(line) = line_of(location) {
                builder.line(path, None, LineCoverage::new(line, count(hits.get(id))));
            }
        }
        let branches = entry.get("branchMap").and_then(Value::as_object);
        let taken = entry.get("b").and_then(Value::as_object);
        if let (Some(branches), Some(taken)) = (branches, taken) {
            for (id, branch) in branches {
                let line = branch
                    .get("line")
                    .and_then(Value::as_u64)
                    .and_then(|l| u32::try_from(l).ok())
                    .or_else(|| branch.get("loc").and_then(line_of))
                    .or_else(|| branch.get("locations")?.get(0).and_then(line_of));
                let (Some(line), Some(counts)) = (line, taken.get(id).and_then(Value::as_array)) else {
                    continue;
                };
                for value in counts {
                    builder.branch(path, None, line, count(Some(value)));
                }
            }
        }
    }
    Ok(builder.finish())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Totals;

    #[test]
    fn vitest_v8() {
        let report = parse(include_str!("../fixtures/istanbul-vitest-v8.json")).unwrap();
        let file = report.file("/home/dev/web/src/math.ts").unwrap();
        // Comme le LCOV de la même exécution : LF:8 LH:3 BRF:8 BRH:2.
        assert_eq!(
            file.totals(),
            Totals {
                lines: 8,
                covered_lines: 3,
                branches: 8,
                covered_branches: 2
            }
        );
        let lcov = crate::lcov::parse(include_str!("../fixtures/lcov-vitest-v8.info")).unwrap();
        assert_eq!(file.lines, lcov.files[0].lines);
    }

    #[test]
    fn enveloppe_data_et_erreurs() {
        let text = r#"{ "a.js": { "data": { "path": "/w/a.js",
            "statementMap": { "0": { "start": { "line": 1, "column": 0 }, "end": { "line": 1, "column": null } } },
            "s": { "0": 3 }, "branchMap": { "0": { "loc": { "start": { "line": 1 } }, "locations": [] } },
            "b": { "0": [3, 0] } } } }"#;
        let report = parse(text).unwrap();
        assert_eq!(report.files[0].path, "/w/a.js");
        assert_eq!(report.files[0].lines, vec![LineCoverage::new(1, 3).with_branches(1, 2)]);
        assert!(parse("[]").is_err());
        assert!(parse("{ \"a.js\": {} }").is_err());
        assert!(parse("{").is_err());
    }
}
