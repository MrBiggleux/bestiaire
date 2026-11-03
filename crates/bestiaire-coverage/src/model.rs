//! Modèle commun des rapports : fichiers → lignes → passages et branches.
//!
//! Chaque format est ramené à ce modèle par son lecteur ([`ReportBuilder`]) : une ligne
//! instrumentée a un nombre de passages (`hits`) et, si elle porte une condition, un nombre de
//! branches et de branches prises. Les méthodes, classes et colonnes des formats ne sont pas
//! gardées : une application les retrouve dans ses propres sources.

use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

/// Une ligne instrumentée d'un fichier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LineCoverage {
    /// 1 pour la première ligne.
    pub line: u32,
    /// Nombre de passages (0 : jamais exécutée).
    pub hits: u64,
    /// Branches de la condition portée par la ligne (0 : aucune).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub branches: u32,
    /// Branches prises au moins une fois (au plus `branches`).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub covered_branches: u32,
}

fn is_zero(n: &u32) -> bool {
    *n == 0
}

/// État d'une ligne, pour la gouttière d'un éditeur.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LineStatus {
    /// Exécutée, et toutes ses branches prises.
    Covered,
    /// Exécutée, mais une branche au moins jamais prise.
    Partial,
    /// Jamais exécutée.
    Uncovered,
}

impl LineCoverage {
    pub fn new(line: u32, hits: u64) -> Self {
        Self {
            line,
            hits,
            branches: 0,
            covered_branches: 0,
        }
    }

    pub fn with_branches(mut self, covered: u32, total: u32) -> Self {
        self.branches = total;
        self.covered_branches = covered.min(total);
        self
    }

    pub fn status(&self) -> LineStatus {
        if self.hits == 0 {
            LineStatus::Uncovered
        } else if self.covered_branches < self.branches {
            LineStatus::Partial
        } else {
            LineStatus::Covered
        }
    }
}

/// Totaux d'un fichier ou d'un rapport.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Totals {
    /// Lignes instrumentées.
    pub lines: u64,
    /// Lignes exécutées au moins une fois.
    pub covered_lines: u64,
    pub branches: u64,
    pub covered_branches: u64,
}

impl Totals {
    /// Part des lignes couvertes (0 à 1) ; `None` sans ligne instrumentée.
    pub fn line_rate(&self) -> Option<f64> {
        (self.lines > 0).then(|| self.covered_lines as f64 / self.lines as f64)
    }

    /// Part des branches prises (0 à 1) ; `None` sans branche.
    pub fn branch_rate(&self) -> Option<f64> {
        (self.branches > 0).then(|| self.covered_branches as f64 / self.branches as f64)
    }

    pub fn add(&mut self, other: Totals) {
        self.lines += other.lines;
        self.covered_lines += other.covered_lines;
        self.branches += other.branches;
        self.covered_branches += other.covered_branches;
    }
}

/// Couverture d'un fichier source.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileCoverage {
    /// Chemin tel que le rapport le donne, séparateurs `/` ; absolu une fois résolu
    /// ([`CoverageReport::resolve`]), sauf si rien ne permet de le situer.
    pub path: String,
    /// Assembly (Cobertura `package`, OpenCover `ModuleName`) ou projet ; absent pour LCOV et
    /// Istanbul.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub package: Option<String>,
    /// Lignes instrumentées, dans l'ordre, chacune une fois.
    pub lines: Vec<LineCoverage>,
}

impl FileCoverage {
    pub fn totals(&self) -> Totals {
        let mut totals = Totals::default();
        for line in &self.lines {
            totals.lines += 1;
            totals.covered_lines += u64::from(line.hits > 0);
            totals.branches += u64::from(line.branches);
            totals.covered_branches += u64::from(line.covered_branches);
        }
        totals
    }

    /// La ligne `line` si elle est instrumentée.
    pub fn line(&self, line: u32) -> Option<&LineCoverage> {
        self.lines
            .binary_search_by_key(&line, |l| l.line)
            .ok()
            .map(|i| &self.lines[i])
    }
}

/// Un rapport de couverture : ses fichiers, dans l'ordre des chemins, chacun une fois.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CoverageReport {
    pub files: Vec<FileCoverage>,
}

impl CoverageReport {
    pub fn is_empty(&self) -> bool {
        self.files.is_empty()
    }

    pub fn totals(&self) -> Totals {
        let mut totals = Totals::default();
        for file in &self.files {
            totals.add(file.totals());
        }
        totals
    }

    /// Le fichier de chemin `path` (séparateurs `\` ou `/`).
    pub fn file(&self, path: &str) -> Option<&FileCoverage> {
        let path = normalize_path(path);
        self.files
            .binary_search_by(|f| f.path.as_str().cmp(&path))
            .ok()
            .map(|i| &self.files[i])
    }

    /// Ajoute un autre rapport (une autre exécution, un autre projet de tests) : les passages
    /// s'additionnent ; pour les branches, le plus grand nombre de branches prises est gardé
    /// (borne basse : les formats ne disent pas quelles branches ont été prises).
    pub fn merge(&mut self, other: CoverageReport) {
        if self.files.is_empty() {
            self.files = other.files;
            return;
        }
        let mut builder = ReportBuilder::from_report(std::mem::take(self));
        for file in other.files {
            let entry = builder.file(&file.path, file.package.as_deref());
            for line in file.lines {
                entry
                    .entry(line.line)
                    .and_modify(|l| {
                        l.hits = l.hits.saturating_add(line.hits);
                        l.branches = l.branches.max(line.branches);
                        l.covered_branches = l.covered_branches.max(line.covered_branches).min(l.branches);
                    })
                    .or_insert(line);
            }
        }
        *self = builder.finish();
    }

    /// Situe les chemins relatifs : contre chaque dossier `sources` (Cobertura), le premier dont
    /// le fichier existe, sinon le premier ; à défaut contre `base` (dossier où les tests ont
    /// tourné : LCOV de Vitest, OpenCover relatif). Les chemins sont normalisés (`/`, ni `.`
    /// ni `..`) et deux chemins qui désignent le même fichier sont réunis.
    pub fn resolve(&mut self, sources: &[String], base: Option<&Path>) {
        let base = base.map(|b| b.to_string_lossy().into_owned());
        let mut builder = ReportBuilder::default();
        for file in std::mem::take(&mut self.files) {
            let path = if is_absolute(&file.path) {
                normalize_path(&file.path)
            } else {
                let candidates: Vec<String> = sources.iter().map(|s| join_path(s, &file.path)).collect();
                candidates
                    .iter()
                    .find(|c| Path::new(c.as_str()).is_file())
                    .or(candidates.first())
                    .cloned()
                    .or_else(|| base.as_deref().map(|b| join_path(b, &file.path)))
                    .unwrap_or_else(|| normalize_path(&file.path))
            };
            let entry = builder.file(&path, file.package.as_deref());
            for line in file.lines {
                merge_same_run(entry, line);
            }
        }
        *self = builder.finish();
    }

    /// Chemins relatifs à `root` pour les fichiers qu'il contient (les autres restent tels
    /// quels) ; Windows : sans tenir compte de la casse.
    pub fn relative_to(&mut self, root: &str) {
        let root = normalize_path(root);
        let root = root.trim_end_matches('/');
        let mut builder = ReportBuilder::default();
        for file in std::mem::take(&mut self.files) {
            let path = strip_root(&file.path, root).unwrap_or(file.path);
            let entry = builder.file(&path, file.package.as_deref());
            for line in file.lines {
                merge_same_run(entry, line);
            }
        }
        *self = builder.finish();
    }
}

/// Deux mentions d'une même ligne dans un même rapport (classes imbriquées ou générées du même
/// fichier, plusieurs instructions sur la ligne) : le plus grand des passages et des branches.
fn merge_same_run(lines: &mut BTreeMap<u32, LineCoverage>, line: LineCoverage) {
    lines
        .entry(line.line)
        .and_modify(|l| {
            l.hits = l.hits.max(line.hits);
            l.branches = l.branches.max(line.branches);
            l.covered_branches = l.covered_branches.max(line.covered_branches).min(l.branches);
        })
        .or_insert(line);
}

/// Construction d'un rapport par un lecteur : fichiers et lignes dans n'importe quel ordre.
#[derive(Debug, Default)]
pub struct ReportBuilder {
    files: BTreeMap<String, (Option<String>, BTreeMap<u32, LineCoverage>)>,
}

impl ReportBuilder {
    fn from_report(report: CoverageReport) -> Self {
        let mut builder = Self::default();
        for file in report.files {
            let lines = file.lines.into_iter().map(|l| (l.line, l)).collect();
            builder.files.insert(file.path, (file.package, lines));
        }
        builder
    }

    /// Lignes du fichier `path` (normalisé), créé au besoin avec son paquet.
    pub fn file(&mut self, path: &str, package: Option<&str>) -> &mut BTreeMap<u32, LineCoverage> {
        let (known, lines) = self
            .files
            .entry(normalize_path(path))
            .or_insert_with(|| (None, BTreeMap::new()));
        if known.is_none() {
            *known = package.filter(|p| !p.is_empty()).map(str::to_owned);
        }
        lines
    }

    /// Une ligne vue une fois de plus dans le même rapport (voir [`merge_same_run`]).
    pub fn line(&mut self, path: &str, package: Option<&str>, line: LineCoverage) {
        if line.line == 0 {
            return;
        }
        merge_same_run(self.file(path, package), line);
    }

    /// Une branche de la ligne `line` (LCOV `BRDA`, OpenCover `BranchPoint`, Istanbul), prise
    /// `taken` fois : elle s'ajoute aux branches de la ligne.
    pub fn branch(&mut self, path: &str, package: Option<&str>, line: u32, taken: u64) {
        if line == 0 {
            return;
        }
        let entry = self
            .file(path, package)
            .entry(line)
            .or_insert_with(|| LineCoverage::new(line, 0));
        entry.branches = entry.branches.saturating_add(1);
        if taken > 0 {
            entry.covered_branches = entry.covered_branches.saturating_add(1);
            // Une branche prise exécute sa ligne, même sans instruction notée dessus.
            entry.hits = entry.hits.max(1);
        }
    }

    pub fn finish(self) -> CoverageReport {
        CoverageReport {
            files: self
                .files
                .into_iter()
                .filter(|(_, (_, lines))| !lines.is_empty())
                .map(|(path, (package, lines))| FileCoverage {
                    path,
                    package,
                    lines: lines.into_values().collect(),
                })
                .collect(),
        }
    }
}

/// Chemin absolu : `/…`, `C:/…` ou `C:\…`, `\\serveur\…`.
pub fn is_absolute(path: &str) -> bool {
    let bytes = path.as_bytes();
    path.starts_with('/')
        || path.starts_with('\\')
        || (bytes.len() >= 3 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' && matches!(bytes[2], b'/' | b'\\'))
}

/// Séparateurs `/`, sans segment `.` ni `..` (résolus sur le texte), sans `/` final.
pub fn normalize_path(path: &str) -> String {
    let path = path.trim().replace('\\', "/");
    let unc = path.starts_with("//");
    let absolute = path.starts_with('/');
    let mut parts: Vec<&str> = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." if parts.last().is_some_and(|p| *p != ".." && !p.ends_with(':')) => {
                parts.pop();
            }
            ".." if absolute || parts.last().is_some_and(|p| p.ends_with(':')) => {}
            _ => parts.push(part),
        }
    }
    let joined = parts.join("/");
    if unc {
        format!("//{joined}")
    } else if absolute {
        format!("/{joined}")
    } else {
        joined
    }
}

/// `relative` sous `base` (normalisé) ; `relative` s'il est absolu.
pub fn join_path(base: &str, relative: &str) -> String {
    if is_absolute(relative) || base.trim().is_empty() {
        return normalize_path(relative);
    }
    normalize_path(&format!("{}/{relative}", base.trim_end_matches(['/', '\\'])))
}

/// `path` relatif à `root` (normalisés tous deux) s'il est dessous.
fn strip_root(path: &str, root: &str) -> Option<String> {
    if root.is_empty() {
        return None;
    }
    let windows = root.as_bytes().get(1) == Some(&b':');
    let head = path.get(..root.len())?;
    let same = if windows {
        head.eq_ignore_ascii_case(root)
    } else {
        head == root
    };
    let rest = path.get(root.len()..)?;
    (same && rest.starts_with('/')).then(|| rest[1..].to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chemins() {
        assert_eq!(normalize_path(r"C:\src\app\.\Calc\..\Calc.cs"), "C:/src/app/Calc.cs");
        assert_eq!(normalize_path("/home/dev/./a/../b.cs"), "/home/dev/b.cs");
        assert_eq!(normalize_path("src/math.ts"), "src/math.ts");
        assert_eq!(normalize_path(r"\\serveur\partage\a.cs"), "//serveur/partage/a.cs");
        assert_eq!(join_path("/", "home/dev/a.cs"), "/home/dev/a.cs");
        assert_eq!(join_path(r"C:\src\", r"App\A.cs"), "C:/src/App/A.cs");
        assert_eq!(join_path("/base", "/abs/a.cs"), "/abs/a.cs");
        assert!(is_absolute("D:/x") && is_absolute("/x") && !is_absolute("x/y"));
        assert_eq!(strip_root("C:/Src/App/A.cs", "c:/src"), Some("App/A.cs".into()));
        assert_eq!(strip_root("/home/devx/a.cs", "/home/dev"), None);
    }

    #[test]
    fn etat_des_lignes() {
        assert_eq!(LineCoverage::new(1, 0).status(), LineStatus::Uncovered);
        assert_eq!(LineCoverage::new(1, 3).status(), LineStatus::Covered);
        assert_eq!(
            LineCoverage::new(1, 3).with_branches(1, 2).status(),
            LineStatus::Partial
        );
        assert_eq!(
            LineCoverage::new(1, 3).with_branches(2, 2).status(),
            LineStatus::Covered
        );
        assert_eq!(
            serde_json::to_value(LineCoverage::new(4, 2).with_branches(1, 2)).unwrap(),
            serde_json::json!({ "line": 4, "hits": 2, "branches": 2, "coveredBranches": 1 })
        );
        assert_eq!(
            serde_json::to_value(LineCoverage::new(4, 0)).unwrap(),
            serde_json::json!({ "line": 4, "hits": 0 })
        );
    }

    fn report(path: &str, lines: &[LineCoverage]) -> CoverageReport {
        let mut builder = ReportBuilder::default();
        for line in lines {
            builder.line(path, Some("App"), *line);
        }
        builder.finish()
    }

    #[test]
    fn fusion_de_deux_executions() {
        let mut a = report(
            "/src/a.cs",
            &[LineCoverage::new(1, 1), LineCoverage::new(2, 0).with_branches(0, 2)],
        );
        let b = report(
            "/src/a.cs",
            &[LineCoverage::new(2, 3).with_branches(1, 2), LineCoverage::new(3, 0)],
        );
        a.merge(b);
        a.merge(report("/src/b.cs", &[LineCoverage::new(7, 1)]));
        let file = a.file(r"\src\a.cs").unwrap();
        assert_eq!(file.package.as_deref(), Some("App"));
        assert_eq!(
            file.lines,
            vec![
                LineCoverage::new(1, 1),
                LineCoverage::new(2, 3).with_branches(1, 2),
                LineCoverage::new(3, 0)
            ]
        );
        assert_eq!(
            a.totals(),
            Totals {
                lines: 4,
                covered_lines: 3,
                branches: 2,
                covered_branches: 1
            }
        );
        assert_eq!(a.totals().line_rate(), Some(0.75));
        assert_eq!(Totals::default().branch_rate(), None);
    }

    #[test]
    fn chemins_resolus_puis_relatifs() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().to_string_lossy().replace('\\', "/");
        std::fs::create_dir_all(dir.path().join("b/App")).unwrap();
        std::fs::write(dir.path().join("b/App/A.cs"), "").unwrap();
        let mut found = report("App/A.cs", &[LineCoverage::new(1, 1)]);
        found.resolve(&[format!("{root}/a/"), format!("{root}/b/")], None);
        assert_eq!(found.files[0].path, format!("{root}/b/App/A.cs"));
        let mut relative = report("src/math.ts", &[LineCoverage::new(1, 1)]);
        relative.resolve(&[], Some(Path::new("/home/dev/web")));
        assert_eq!(relative.files[0].path, "/home/dev/web/src/math.ts");
        relative.relative_to("/home/dev/web/");
        assert_eq!(relative.files[0].path, "src/math.ts");
    }
}
