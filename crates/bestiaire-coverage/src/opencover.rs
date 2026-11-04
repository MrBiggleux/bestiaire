//! OpenCover : le format d'OpenCover, de coverlet (`-f opencover`, `coverage.opencover.xml`) et
//! d'AltCover.
//!
//! ```xml
//! <CoverageSession><Modules><Module><ModuleName>Calc</ModuleName>
//!   <Files><File uid="1" fullPath="/src/Calc/Calculator.cs" /></Files>
//!   <Classes><Class><Methods><Method><FileRef uid="1" />
//!     <SequencePoints><SequencePoint vc="1" sl="9" el="9" fileid="1" /></SequencePoints>
//!     <BranchPoints><BranchPoint vc="0" sl="9" fileid="1" /></BranchPoints>
//! ```
//!
//! Une instruction (`SequencePoint`) couvre ses lignes `sl` à `el` ; chaque `BranchPoint` est
//! une branche de sa ligne. Les modules ignorés (`skippedDueTo`) ne comptent pas. Les `uid` des
//! fichiers sont propres à chaque module.

use std::collections::HashMap;

use quick_xml::events::Event;

use crate::model::{CoverageReport, LineCoverage, ReportBuilder};
use crate::xml::{self, attribute, number};
use crate::{Error, Result};

/// Lignes d'une instruction au plus (une instruction sur plus de lignes est une erreur de
/// l'outil, pas une raison de remplir le fichier).
const MAX_SPAN: u64 = 500;

/// Lit un rapport OpenCover.
pub fn parse(text: &str) -> Result<CoverageReport> {
    let mut reader = xml::reader(text);
    let mut builder = ReportBuilder::default();
    let mut depth = 0usize;
    let mut skipped = false;
    let mut module: Option<String> = None;
    let mut files: HashMap<String, String> = HashMap::new();
    let mut method_file: Option<String> = None;
    let mut in_module_name = false;
    let mut text = xml::Text::default();

    loop {
        let event = xml::next(&mut reader)?;
        match &event {
            Event::Start(element) | Event::Empty(element) => {
                let name = xml::local_name(element);
                if depth == 0 && name != b"CoverageSession" {
                    let name = String::from_utf8_lossy(&name).into_owned();
                    return Err(Error::invalid(format!("<{name}> : <CoverageSession> attendu")));
                }
                match name.as_slice() {
                    b"Module" => {
                        skipped = attribute(element, "skippedDueTo").is_some();
                        module = None;
                        files.clear();
                    }
                    b"ModuleName" => in_module_name = matches!(event, Event::Start(_)),
                    b"File" => {
                        if let (Some(uid), Some(path)) = (attribute(element, "uid"), attribute(element, "fullPath")) {
                            files.insert(uid.into_owned(), path.into_owned());
                        }
                    }
                    b"Method" => method_file = None,
                    b"FileRef" => method_file = attribute(element, "uid").map(|u| u.into_owned()),
                    b"SequencePoint" | b"BranchPoint" if !skipped => {
                        let uid = attribute(element, "fileid")
                            .map(|u| u.into_owned())
                            .or_else(|| method_file.clone());
                        let path = uid.and_then(|uid| files.get(&uid));
                        let start = number(element, "sl").unwrap_or(0);
                        let visits = number(element, "vc").unwrap_or(0);
                        if let Some(path) = path
                            && start > 0
                        {
                            if name == b"SequencePoint" {
                                let end = number(element, "el").unwrap_or(start).clamp(start, start + MAX_SPAN);
                                for line in start..=end {
                                    builder.line(path, module.as_deref(), LineCoverage::new(line as u32, visits));
                                }
                            } else {
                                builder.branch(path, module.as_deref(), start as u32, visits);
                            }
                        }
                    }
                    _ => {}
                }
                if matches!(event, Event::Start(_)) {
                    depth += 1;
                }
            }
            Event::Text(t) if in_module_name => text.push(t),
            Event::GeneralRef(r) if in_module_name => text.push_ref(r),
            Event::End(element) => {
                depth = depth.saturating_sub(1);
                if in_module_name && element.local_name().as_ref() == "ModuleName" {
                    in_module_name = false;
                    let name = text.take();
                    module = (!name.is_empty()).then_some(name);
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }
    if depth != 0 {
        return Err(Error::invalid("fin du fichier avant </CoverageSession>"));
    }
    Ok(builder.finish())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{LineStatus, Totals};

    const COVERLET: &str = include_str!("../fixtures/opencover-coverlet-console.xml");

    #[test]
    fn coverlet_console() {
        let report = parse(COVERLET).unwrap();
        let [file] = report.files.as_slice() else {
            panic!("un fichier attendu : {:?}", report.files);
        };
        assert_eq!(file.path, "/home/dev/calc/Calc/Calculator.cs");
        assert_eq!(file.package.as_deref(), Some("Calc"));
        // Summary numSequencePoints="17" visitedSequencePoints="10" numBranchPoints="8"
        // visitedBranchPoints="3".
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
        assert_eq!(file.line(22).unwrap().status(), LineStatus::Uncovered);
    }

    #[test]
    fn modules_ignores_et_instructions_sur_plusieurs_lignes() {
        let text = r#"<CoverageSession><Modules>
          <Module skippedDueTo="Filter"><ModuleName>Skip</ModuleName><Files><File uid="1" fullPath="C:\s\Skip.cs" /></Files>
            <Classes><Class><Methods><Method><SequencePoints><SequencePoint vc="1" sl="1" el="1" fileid="1" /></SequencePoints></Method></Methods></Class></Classes></Module>
          <Module><ModuleName>App &amp; Co</ModuleName><Files><File uid="1" fullPath="C:\s\App.cs" /></Files>
            <Classes><Class><Methods><Method><FileRef uid="1" /><SequencePoints>
              <SequencePoint vc="2" sl="10" el="12" />
            </SequencePoints><BranchPoints><BranchPoint vc="0" sl="10" /><BranchPoint vc="4" sl="10" /></BranchPoints></Method></Methods></Class></Classes></Module>
        </Modules></CoverageSession>"#;
        let report = parse(text).unwrap();
        assert_eq!(report.files.len(), 1);
        let file = &report.files[0];
        assert_eq!(file.path, "C:/s/App.cs");
        assert_eq!(file.package.as_deref(), Some("App & Co"));
        assert_eq!(
            file.lines,
            vec![
                LineCoverage::new(10, 2).with_branches(1, 2),
                LineCoverage::new(11, 2),
                LineCoverage::new(12, 2)
            ]
        );
        assert!(parse("<coverage />").is_err());
    }
}
