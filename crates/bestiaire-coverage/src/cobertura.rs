//! Cobertura : le format de coverlet (`coverage.cobertura.xml`, collecteur « XPlat Code
//! Coverage », coverlet.console, coverlet.MTP), de Microsoft.CodeCoverage
//! (`Format=cobertura`) et de bien d'autres outils (Istanbul `cobertura`, gcovr…).
//!
//! ```xml
//! <coverage …><sources><source>/src/</source></sources>
//!   <packages><package name="Calc"><classes>
//!     <class name="Calc.Calculator" filename="Calc/Calculator.cs">
//!       <methods><method …><lines><line number="9" hits="1" branch="True"
//!         condition-coverage="50% (1/2)"/>…</lines></method></methods>
//!       <lines><line number="9" …/>…</lines>
//! ```
//!
//! Lecture en flux : seules les lignes de la classe comptent (celles des méthodes les répètent),
//! sauf pour une classe qui n'a que celles de ses méthodes. Les chemins (`filename`) sont
//! relatifs aux `sources` (coverlet) ou absolus (Microsoft) : voir
//! [`crate::CoverageReport::resolve`].

use std::fmt::Write as _;

use quick_xml::events::Event;

use crate::model::{CoverageReport, FileCoverage, LineCoverage, ReportBuilder};
use crate::xml::{self, attribute, number};
use crate::{Error, Result};

/// Un rapport Cobertura lu : ses fichiers (chemins tels quels) et ses dossiers `sources`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Document {
    pub report: CoverageReport,
    pub sources: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tag {
    Coverage,
    Source,
    Package,
    Class,
    Method,
    Lines,
    Line,
    Other,
}

fn tag(name: &[u8]) -> Tag {
    match name {
        b"coverage" => Tag::Coverage,
        b"source" => Tag::Source,
        b"package" => Tag::Package,
        b"class" => Tag::Class,
        b"method" => Tag::Method,
        b"lines" => Tag::Lines,
        b"line" => Tag::Line,
        _ => Tag::Other,
    }
}

/// `50% (1/2)` → `(1, 2)`.
fn condition_coverage(text: &str) -> Option<(u32, u32)> {
    let inside = text.split_once('(')?.1.split_once(')')?.0;
    let (covered, total) = inside.split_once('/')?;
    Some((covered.trim().parse().ok()?, total.trim().parse().ok()?))
}

/// Lit un rapport Cobertura.
pub fn parse(text: &str) -> Result<Document> {
    let mut reader = xml::reader(text);
    let mut builder = ReportBuilder::default();
    let mut sources = Vec::new();
    let mut stack: Vec<Tag> = Vec::new();
    let mut text = xml::Text::default();
    let mut package: Option<String> = None;
    let mut class: Option<String> = None;
    let mut class_lines: Vec<LineCoverage> = Vec::new();
    let mut method_lines: Vec<LineCoverage> = Vec::new();

    loop {
        let event = xml::next(&mut reader)?;
        match &event {
            Event::Start(element) | Event::Empty(element) => {
                let current = tag(&xml::local_name(element));
                if stack.is_empty() && current != Tag::Coverage {
                    let name = String::from_utf8_lossy(&xml::local_name(element)).into_owned();
                    return Err(Error::invalid(format!("<{name}> : <coverage> attendu")));
                }
                match current {
                    Tag::Package => package = attribute(element, "name").map(|n| n.into_owned()),
                    Tag::Class => {
                        class = attribute(element, "filename").map(|f| f.into_owned());
                        class_lines.clear();
                        method_lines.clear();
                    }
                    Tag::Line if stack.last() == Some(&Tag::Lines) => {
                        let owner = stack.len().checked_sub(2).map(|i| stack[i]);
                        let number = number(element, "number").unwrap_or(0) as u32;
                        if number > 0 {
                            let mut line = LineCoverage::new(number, number_hits(element));
                            let branch = attribute(element, "branch").is_some_and(|b| b.eq_ignore_ascii_case("true"));
                            if branch
                                && let Some((covered, total)) =
                                    attribute(element, "condition-coverage").and_then(|c| condition_coverage(&c))
                            {
                                line = line.with_branches(covered, total);
                            }
                            match owner {
                                Some(Tag::Class) => class_lines.push(line),
                                Some(Tag::Method) => method_lines.push(line),
                                _ => {}
                            }
                        }
                    }
                    _ => {}
                }
                if matches!(event, Event::Start(_)) {
                    stack.push(current);
                } else if current == Tag::Class {
                    end_class(
                        &mut builder,
                        &mut class,
                        package.as_deref(),
                        &mut class_lines,
                        &mut method_lines,
                    );
                }
            }
            Event::Text(t) if stack.last() == Some(&Tag::Source) => text.push(t),
            Event::GeneralRef(r) if stack.last() == Some(&Tag::Source) => text.push_ref(r),
            Event::End(_) => match stack.pop() {
                Some(Tag::Source) => {
                    let source = text.take();
                    if !source.is_empty() {
                        sources.push(source);
                    }
                }
                Some(Tag::Class) => {
                    end_class(
                        &mut builder,
                        &mut class,
                        package.as_deref(),
                        &mut class_lines,
                        &mut method_lines,
                    );
                }
                Some(Tag::Package) => package = None,
                _ => {}
            },
            Event::Eof => break,
            _ => {}
        }
    }
    if !stack.is_empty() {
        return Err(Error::invalid("fin du fichier avant </coverage>"));
    }
    Ok(Document {
        report: builder.finish(),
        sources,
    })
}

/// Fin d'une classe : ses lignes, ou celles de ses méthodes si elle n'en a pas.
fn end_class(
    builder: &mut ReportBuilder,
    class: &mut Option<String>,
    package: Option<&str>,
    class_lines: &mut Vec<LineCoverage>,
    method_lines: &mut Vec<LineCoverage>,
) {
    if let Some(file) = class.take() {
        let lines = if class_lines.is_empty() {
            &mut *method_lines
        } else {
            &mut *class_lines
        };
        for line in lines.drain(..) {
            builder.line(&file, package, line);
        }
    }
    class_lines.clear();
    method_lines.clear();
}

fn number_hits(element: &quick_xml::events::BytesStart<'_>) -> u64 {
    number(element, "hits").unwrap_or(0)
}

/// Écrit un rapport en Cobertura 1.9 (le format que lisent SonarQube, Azure DevOps, GitLab,
/// ReportGenerator…) : un `package` par paquet (`default` sans paquet), une `class` par
/// fichier. `source` : dossier des chemins relatifs, s'il y en a ; `timestamp` : secondes Unix.
pub fn write(report: &CoverageReport, source: Option<&str>, timestamp: u64) -> String {
    let rate = |covered: u64, total: u64| {
        if total == 0 {
            "1".to_owned()
        } else {
            format_rate(covered as f64 / total as f64)
        }
    };
    let totals = report.totals();
    let mut out = String::new();
    out.push_str("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n");
    let _ = writeln!(
        out,
        "<coverage line-rate=\"{}\" branch-rate=\"{}\" version=\"1.9\" timestamp=\"{timestamp}\" \
         lines-covered=\"{}\" lines-valid=\"{}\" branches-covered=\"{}\" branches-valid=\"{}\">",
        rate(totals.covered_lines, totals.lines),
        rate(totals.covered_branches, totals.branches),
        totals.covered_lines,
        totals.lines,
        totals.covered_branches,
        totals.branches,
    );
    out.push_str("  <sources>\n");
    if let Some(source) = source.filter(|s| !s.is_empty()) {
        let _ = writeln!(out, "    <source>{}</source>", xml::escape(source));
    }
    out.push_str("  </sources>\n  <packages>\n");
    let mut packages: Vec<(&str, Vec<&FileCoverage>)> = Vec::new();
    for file in &report.files {
        let name = file.package.as_deref().unwrap_or("default");
        match packages.iter_mut().find(|(p, _)| *p == name) {
            Some((_, files)) => files.push(file),
            None => packages.push((name, vec![file])),
        }
    }
    packages.sort_by(|a, b| a.0.cmp(b.0));
    for (name, files) in packages {
        let mut package_totals = crate::Totals::default();
        for file in &files {
            package_totals.add(file.totals());
        }
        let _ = writeln!(
            out,
            "    <package name=\"{}\" line-rate=\"{}\" branch-rate=\"{}\" complexity=\"0\">\n      <classes>",
            xml::escape(name),
            rate(package_totals.covered_lines, package_totals.lines),
            rate(package_totals.covered_branches, package_totals.branches),
        );
        for file in files {
            let t = file.totals();
            let class = file.path.rsplit('/').next().unwrap_or(&file.path);
            let class = class.rsplit_once('.').map_or(class, |(stem, _)| stem);
            let _ = writeln!(
                out,
                "        <class name=\"{}\" filename=\"{}\" line-rate=\"{}\" branch-rate=\"{}\" complexity=\"0\">\n          <methods />\n          <lines>",
                xml::escape(class),
                xml::escape(&file.path),
                rate(t.covered_lines, t.lines),
                rate(t.covered_branches, t.branches),
            );
            for line in &file.lines {
                if line.branches > 0 {
                    let percent = (u64::from(line.covered_branches) * 100) / u64::from(line.branches);
                    let _ = writeln!(
                        out,
                        "            <line number=\"{}\" hits=\"{}\" branch=\"True\" condition-coverage=\"{percent}% ({}/{})\" />",
                        line.line, line.hits, line.covered_branches, line.branches
                    );
                } else {
                    let _ = writeln!(
                        out,
                        "            <line number=\"{}\" hits=\"{}\" branch=\"False\" />",
                        line.line, line.hits
                    );
                }
            }
            out.push_str("          </lines>\n        </class>\n");
        }
        out.push_str("      </classes>\n    </package>\n");
    }
    out.push_str("  </packages>\n</coverage>\n");
    out
}

/// Taux à quatre décimales au plus, sans zéros inutiles (`0.5882`, `1`).
fn format_rate(rate: f64) -> String {
    let text = format!("{rate:.4}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    if text.is_empty() {
        "0".to_owned()
    } else {
        text.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{LineStatus, Totals};

    const COVERLET: &str = include_str!("../fixtures/cobertura-coverlet-collector.xml");
    const MICROSOFT: &str = include_str!("../fixtures/cobertura-microsoft.xml");

    #[test]
    fn coverlet_collector() {
        let document = parse(COVERLET).unwrap();
        assert_eq!(document.sources, vec!["/".to_owned()]);
        let [file] = document.report.files.as_slice() else {
            panic!("un fichier attendu : {:?}", document.report.files);
        };
        assert_eq!(file.path, "home/dev/calc/Calc/Calculator.cs");
        assert_eq!(file.package.as_deref(), Some("Calc"));
        // Mêmes totaux que l'en-tête du rapport : lines-covered="10" lines-valid="17"
        // branches-covered="3" branches-valid="8".
        assert_eq!(
            file.totals(),
            Totals {
                lines: 17,
                covered_lines: 10,
                branches: 8,
                covered_branches: 3
            }
        );
        assert_eq!(file.line(9).unwrap().status(), LineStatus::Partial);
        assert_eq!(file.line(5).unwrap().status(), LineStatus::Covered);
        assert_eq!(file.line(22).unwrap().status(), LineStatus::Uncovered);
        assert_eq!(file.line(18).unwrap().branches, 4);
        assert!(file.line(15).is_none());

        let mut report = document.report;
        report.resolve(&document.sources, None);
        assert_eq!(report.files[0].path, "/home/dev/calc/Calc/Calculator.cs");
    }

    #[test]
    fn microsoft_code_coverage() {
        // BOM, chemins absolus, pas de <sources>, l'assembly de test comprise.
        let document = parse(MICROSOFT).unwrap();
        assert!(document.sources.is_empty());
        let calc = document
            .report
            .file("/home/dev/calc/Calc/Calculator.cs")
            .expect("Calculator.cs");
        assert_eq!(
            calc.totals(),
            Totals {
                lines: 17,
                covered_lines: 10,
                branches: 8,
                covered_branches: 3
            }
        );
        // lines-covered="13" lines-valid="20" en tout, avec les tests eux-mêmes.
        let totals = document.report.totals();
        assert_eq!((totals.covered_lines, totals.lines), (13, 20));
        assert_eq!(document.report.files.len(), 2);
    }

    #[test]
    fn classe_sans_lignes_propres_et_xml_invalide() {
        let text = r#"<coverage><sources><source>C:\src\a&amp;b</source></sources><packages><package name="P"><classes>
            <class name="A" filename="A.cs"><methods><method name="M"><lines>
              <line number="3" hits="2.0" branch="true" condition-coverage="100% (2/2)"><conditions /></line>
              <line number="4" hits="0" />
            </lines></method></methods></class>
            <class name="B" filename="B.cs" />
          </classes></package></packages></coverage>"#;
        let document = parse(text).unwrap();
        assert_eq!(document.sources, vec![r"C:\src\a&b".to_owned()]);
        let file = document.report.file("A.cs").unwrap();
        assert_eq!(
            file.lines,
            vec![LineCoverage::new(3, 2).with_branches(2, 2), LineCoverage::new(4, 0)]
        );
        assert_eq!(document.report.files.len(), 1);

        let error = parse("<CoverageSession />").unwrap_err();
        assert!(error.is(crate::ErrorCode::InvalidReport), "{error}");
        let error = parse("<coverage><packages>").unwrap_err();
        assert!(error.is(crate::ErrorCode::InvalidReport), "{error}");
    }

    #[test]
    fn ecriture_puis_relecture() {
        let mut report = parse(COVERLET).unwrap().report;
        report.merge(parse(MICROSOFT).unwrap().report);
        let text = write(&report, Some("/"), 1_793_731_429);
        assert!(text.contains("version=\"1.9\""), "{text}");
        assert!(text.contains("condition-coverage=\"50% (1/2)\""), "{text}");
        let again = parse(&text).unwrap();
        assert_eq!(again.sources, vec!["/".to_owned()]);
        assert_eq!(again.report, report);
        assert_eq!(format_rate(10.0 / 17.0), "0.5882");
        assert_eq!(format_rate(1.0), "1");
        assert_eq!(format_rate(0.0), "0");
    }

    /// Même rapport et même texte que `packages/coverage/src/export.test.ts` (`toCobertura`).
    #[test]
    fn texte_exact_partage_avec_le_paquet() {
        let mut builder = ReportBuilder::default();
        builder.line("/src/App/A.cs", Some("App"), LineCoverage::new(1, 1));
        builder.line(
            "/src/App/A.cs",
            Some("App"),
            LineCoverage::new(2, 3).with_branches(1, 2),
        );
        builder.line("/src/App/A.cs", Some("App"), LineCoverage::new(3, 0));
        builder.line("/web/b&c.ts", None, LineCoverage::new(7, 2));
        let expected = r#"<?xml version="1.0" encoding="utf-8"?>
<coverage line-rate="0.75" branch-rate="0.5" version="1.9" timestamp="1793731429" lines-covered="3" lines-valid="4" branches-covered="1" branches-valid="2">
  <sources>
    <source>/</source>
  </sources>
  <packages>
    <package name="App" line-rate="0.6667" branch-rate="0.5" complexity="0">
      <classes>
        <class name="A" filename="/src/App/A.cs" line-rate="0.6667" branch-rate="0.5" complexity="0">
          <methods />
          <lines>
            <line number="1" hits="1" branch="False" />
            <line number="2" hits="3" branch="True" condition-coverage="50% (1/2)" />
            <line number="3" hits="0" branch="False" />
          </lines>
        </class>
      </classes>
    </package>
    <package name="default" line-rate="1" branch-rate="1" complexity="0">
      <classes>
        <class name="b&amp;c" filename="/web/b&amp;c.ts" line-rate="1" branch-rate="1" complexity="0">
          <methods />
          <lines>
            <line number="7" hits="2" branch="False" />
          </lines>
        </class>
      </classes>
    </package>
  </packages>
</coverage>
"#;
        assert_eq!(write(&builder.finish(), Some("/"), 1_793_731_429), expected);
    }
}
