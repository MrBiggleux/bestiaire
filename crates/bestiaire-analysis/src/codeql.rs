//! CLI CodeQL : lignes de commande (`database create`, `database analyze`, `resolve
//! languages`, `version`), suites de requêtes et recherche de la CLI installée par
//! l'utilisateur (réglage, `codeql` du `PATH`, extension `gh codeql`). Rien n'est lancé ici :
//! l'application exécute les arguments avec son propre moteur de processus (sortie, annulation).
//!
//! Repris de Makeneko (`actions/quality.rs` : `default_suite`, arguments de l'action CodeQL),
//! mêmes arguments dans le même ordre quand les options nouvelles (`--build-mode`, threads,
//! mémoire, catégorie) sont absentes.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::Result;
use crate::error::err;

/// Mode d'extraction d'une base (`--build-mode`, CodeQL 2.16 et plus).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BuildMode {
    /// Sans compilation (C#, Java, langages interprétés) : rapide, un peu moins précis.
    None,
    /// CodeQL devine et lance la compilation.
    Autobuild,
    /// Compilation tracée : la commande donnée par `--command`.
    Manual,
}

impl BuildMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Autobuild => "autobuild",
            Self::Manual => "manual",
        }
    }
}

/// Suites de requêtes livrées avec chaque pack de langage.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Suite {
    /// Celle de GitHub code scanning par défaut (peu de faux positifs).
    #[default]
    CodeScanning,
    SecurityExtended,
    SecurityAndQuality,
}

impl Suite {
    pub const ALL: [Suite; 3] = [Self::CodeScanning, Self::SecurityExtended, Self::SecurityAndQuality];

    /// Nom du fichier de la suite, sans le langage (`code-scanning`).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::CodeScanning => "code-scanning",
            Self::SecurityExtended => "security-extended",
            Self::SecurityAndQuality => "security-and-quality",
        }
    }
}

/// Langage du pack de requêtes : les alias acceptés par `--language` (`javascript-typescript`,
/// `java-kotlin`, `c-cpp`, `c#`…) donnent le nom du pack (`javascript`, `java`, `cpp`,
/// `csharp`) ; un autre nom est rendu tel quel, en minuscules.
pub fn pack_language(language: &str) -> String {
    let language = language.trim().to_ascii_lowercase();
    match language.as_str() {
        "javascript-typescript" | "typescript" | "js" | "ts" => "javascript".into(),
        "java-kotlin" | "kotlin" => "java".into(),
        "c-cpp" | "c" | "c++" => "cpp".into(),
        "c#" | "cs" => "csharp".into(),
        "py" => "python".into(),
        "rb" => "ruby".into(),
        _ => language,
    }
}

/// Référence d'une suite : `codeql/<langage>-queries:codeql-suites/<langage>-<suite>.qls`.
pub fn suite_reference(language: &str, suite: Suite) -> String {
    let language = pack_language(language);
    format!(
        "codeql/{language}-queries:codeql-suites/{language}-{}.qls",
        suite.as_str()
    )
}

/// Requêtes par défaut : la suite « code scanning » du langage.
pub fn default_suite(language: &str) -> String {
    suite_reference(language, Suite::CodeScanning)
}

/// `codeql database create` : extraction du code dans une base.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DatabaseCreate {
    pub database: PathBuf,
    /// Langage CodeQL (`csharp`, `javascript-typescript`…) ; plusieurs : `--db-cluster` (non
    /// géré ici, une base par langage).
    pub language: String,
    pub build_mode: Option<BuildMode>,
    pub source_root: Option<PathBuf>,
    /// Commande de compilation (`--command`), pour le mode `manual` (ou sans mode).
    pub command: Option<String>,
    /// Remplacer une base existante.
    pub overwrite: bool,
    /// `--threads` (0 : un par cœur, négatif : laisser autant de cœurs libres).
    pub threads: Option<i32>,
    /// `--ram` en Mo.
    pub ram: Option<u64>,
    /// Arguments ajoutés tels quels à la fin.
    pub extra: Vec<String>,
}

impl DatabaseCreate {
    pub fn new(database: impl Into<PathBuf>, language: impl Into<String>) -> Self {
        Self {
            database: database.into(),
            language: language.into(),
            ..Self::default()
        }
    }

    pub fn build_mode(mut self, mode: BuildMode) -> Self {
        self.build_mode = Some(mode);
        self
    }

    pub fn source_root(mut self, root: impl Into<PathBuf>) -> Self {
        self.source_root = Some(root.into());
        self
    }

    /// Commande de compilation ; vide : aucune.
    pub fn command(mut self, command: impl Into<String>) -> Self {
        let command = command.into();
        self.command = Some(command.trim().to_owned()).filter(|c| !c.is_empty());
        self
    }

    pub fn overwrite(mut self, overwrite: bool) -> Self {
        self.overwrite = overwrite;
        self
    }

    pub fn threads(mut self, threads: i32) -> Self {
        self.threads = Some(threads);
        self
    }

    pub fn ram(mut self, megabytes: u64) -> Self {
        self.ram = Some(megabytes);
        self
    }

    /// Arguments après `codeql` : `database create <base> --language=… [--build-mode=…]
    /// [--source-root=…] [--overwrite] [--command=…] [--threads=…] [--ram=…]`.
    pub fn args(&self) -> Vec<String> {
        let mut args = vec![
            "database".to_owned(),
            "create".to_owned(),
            self.database.display().to_string(),
            format!("--language={}", self.language.trim()),
        ];
        if let Some(mode) = self.build_mode {
            args.push(format!("--build-mode={}", mode.as_str()));
        }
        if let Some(root) = &self.source_root {
            args.push(format!("--source-root={}", root.display()));
        }
        if self.overwrite {
            args.push("--overwrite".to_owned());
        }
        if let Some(command) = self.command.as_deref().map(str::trim).filter(|c| !c.is_empty()) {
            args.push(format!("--command={command}"));
        }
        push_tuning(&mut args, self.threads, self.ram);
        args.extend(self.extra.iter().cloned());
        args
    }
}

/// `codeql database analyze` : requêtes lancées sur une base, résultats en SARIF.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DatabaseAnalyze {
    pub database: PathBuf,
    /// Suites (`codeql/csharp-queries:codeql-suites/…`), packs (`codeql/csharp-queries`,
    /// `acme/mes-requetes@1.2.0`), fichiers `.ql` / `.qls` ou dossiers.
    pub queries: Vec<String>,
    /// `sarif-latest` par défaut.
    pub format: Option<String>,
    pub output: PathBuf,
    /// `--sarif-category` : distingue plusieurs analyses du même commit (`/language:csharp`).
    pub sarif_category: Option<String>,
    /// `--download` : télécharger les packs manquants (registre de GitHub).
    pub download: bool,
    pub threads: Option<i32>,
    pub ram: Option<u64>,
    pub extra: Vec<String>,
}

impl DatabaseAnalyze {
    pub fn new(database: impl Into<PathBuf>, output: impl Into<PathBuf>) -> Self {
        Self {
            database: database.into(),
            output: output.into(),
            ..Self::default()
        }
    }

    pub fn query(mut self, query: impl Into<String>) -> Self {
        let query = query.into();
        if !query.trim().is_empty() {
            self.queries.push(query.trim().to_owned());
        }
        self
    }

    pub fn sarif_category(mut self, category: impl Into<String>) -> Self {
        let category = category.into();
        self.sarif_category = Some(category.trim().to_owned()).filter(|c| !c.is_empty());
        self
    }

    pub fn download(mut self, download: bool) -> Self {
        self.download = download;
        self
    }

    pub fn threads(mut self, threads: i32) -> Self {
        self.threads = Some(threads);
        self
    }

    pub fn ram(mut self, megabytes: u64) -> Self {
        self.ram = Some(megabytes);
        self
    }

    /// Arguments après `codeql` : `database analyze <base> <requêtes…> --format=sarif-latest
    /// --output=… [--sarif-category=…] [--download] [--threads=…] [--ram=…]`.
    pub fn args(&self) -> Vec<String> {
        let mut args = vec![
            "database".to_owned(),
            "analyze".to_owned(),
            self.database.display().to_string(),
        ];
        args.extend(self.queries.iter().cloned());
        let format = self
            .format
            .as_deref()
            .filter(|f| !f.trim().is_empty())
            .unwrap_or("sarif-latest");
        args.push(format!("--format={format}"));
        args.push(format!("--output={}", self.output.display()));
        if let Some(category) = &self.sarif_category {
            args.push(format!("--sarif-category={category}"));
        }
        if self.download {
            args.push("--download".to_owned());
        }
        push_tuning(&mut args, self.threads, self.ram);
        args.extend(self.extra.iter().cloned());
        args
    }
}

fn push_tuning(args: &mut Vec<String>, threads: Option<i32>, ram: Option<u64>) {
    if let Some(threads) = threads {
        args.push(format!("--threads={threads}"));
    }
    if let Some(ram) = ram {
        args.push(format!("--ram={ram}"));
    }
}

/// `codeql resolve languages --format=json` : langages que la CLI sait extraire.
pub fn resolve_languages_args() -> Vec<String> {
    ["resolve", "languages", "--format=json"].map(String::from).to_vec()
}

/// Langages de `resolve languages` : JSON (`{"csharp": ["/opt/codeql/csharp"], …}`) ou texte
/// (`csharp (/opt/codeql/csharp)`, une ligne par langage), triés.
pub fn parse_languages(output: &str) -> Vec<String> {
    let mut languages: Vec<String> = match serde_json::from_str::<serde_json::Value>(output.trim()) {
        Ok(serde_json::Value::Object(map)) => map.keys().cloned().collect(),
        _ => output
            .lines()
            .filter_map(|line| line.split_whitespace().next())
            .filter(|word| word.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'))
            .map(str::to_owned)
            .collect(),
    };
    languages.sort();
    languages.dedup();
    languages
}

/// `codeql version --format=json`.
pub fn version_args() -> Vec<String> {
    ["version", "--format=json"].map(String::from).to_vec()
}

/// Version de la CLI.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CodeqlVersion {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
    /// Version telle qu'écrite (`2.19.3`).
    pub text: String,
}

impl CodeqlVersion {
    /// Au moins `major.minor` (`--build-mode` : 2.16).
    pub fn at_least(&self, major: u32, minor: u32) -> bool {
        (self.major, self.minor) >= (major, minor)
    }
}

/// Version lue dans la sortie de `codeql version` : JSON (`{"version": "2.19.3", …}`) ou texte
/// (`CodeQL command-line toolchain release 2.19.3.`, aussi derrière `gh codeql`).
pub fn parse_version(output: &str) -> Result<CodeqlVersion> {
    let json = serde_json::from_str::<serde_json::Value>(output.trim()).ok();
    let text = json
        .as_ref()
        .and_then(|v| v["version"].as_str())
        .map(str::to_owned)
        .unwrap_or_else(|| output.to_owned());
    text.split(|c: char| !(c.is_ascii_digit() || c == '.'))
        .find_map(|word| {
            let word = word.trim_matches('.');
            let mut parts = word.split('.').map(|p| p.parse::<u32>().ok());
            let (major, minor, patch) = (parts.next()??, parts.next()??, parts.next()??);
            Some(CodeqlVersion {
                major,
                minor,
                patch,
                text: word.to_owned(),
            })
        })
        .ok_or_else(|| err!(UnexpectedOutput, "codeql version").detail(output.lines().next().unwrap_or_default()))
}

/// CLI CodeQL à lancer : un programme et les arguments qui précèdent ceux de CodeQL (`gh` et
/// `codeql` pour l'extension de GitHub CLI).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CodeqlCli {
    pub program: PathBuf,
    pub prefix: Vec<String>,
}

impl CodeqlCli {
    pub fn new(program: impl Into<PathBuf>) -> Self {
        Self {
            program: program.into(),
            prefix: Vec::new(),
        }
    }

    /// `gh codeql …` (extension `github/gh-codeql`).
    pub fn gh(program: impl Into<PathBuf>) -> Self {
        Self {
            program: program.into(),
            prefix: vec!["codeql".to_owned()],
        }
    }

    pub fn is_gh(&self) -> bool {
        !self.prefix.is_empty()
    }

    /// Arguments complets du programme : le préfixe, puis ceux de CodeQL.
    pub fn args(&self, args: &[String]) -> Vec<String> {
        self.prefix.iter().chain(args).cloned().collect()
    }
}

/// Programme `name` dans les dossiers de `path` (valeur de `PATH`) ; sous Windows, avec les
/// extensions de `PATHEXT` (`.exe`, `.cmd`…). Une entrée relative (`.`, `bin`, une entrée
/// vide) est ignorée : elle se lirait depuis le dossier courant, qui peut être le dépôt
/// analysé, et un `codeql` posé là serait lancé à la place du vrai.
pub fn find_in_path(name: &str, path: Option<&OsStr>) -> Option<PathBuf> {
    let path = path?;
    let extensions: Vec<String> = if cfg!(windows) {
        std::env::var("PATHEXT")
            .unwrap_or_else(|_| ".COM;.EXE;.BAT;.CMD".into())
            .split(';')
            .filter(|e| !e.is_empty())
            .map(|e| e.to_ascii_lowercase())
            .collect()
    } else {
        Vec::new()
    };
    std::env::split_paths(path)
        .filter(|dir| dir.is_absolute())
        .find_map(|dir| executable_in(&dir, name, &extensions))
}

fn executable_in(dir: &Path, name: &str, extensions: &[String]) -> Option<PathBuf> {
    std::iter::once(dir.join(name))
        .chain(extensions.iter().map(|e| dir.join(format!("{name}{e}"))))
        .find(|candidate| candidate.is_file())
}

/// CLI possibles, dans l'ordre où les essayer : le réglage de l'utilisateur (le programme, ou
/// le dossier qui le contient, `codeql/` du paquet décompressé compris), `codeql` du `PATH`,
/// puis `gh codeql` si `gh` est dans le `PATH`. L'application confirme par `version_args()` :
/// l'extension `gh codeql` peut ne pas être installée, ou pas encore téléchargée.
pub fn candidates(setting: Option<&Path>, path: Option<&OsStr>) -> Vec<CodeqlCli> {
    let mut found = Vec::new();
    let extensions = if cfg!(windows) {
        vec![".exe".to_owned(), ".cmd".to_owned()]
    } else {
        Vec::new()
    };
    if let Some(setting) = setting.filter(|s| !s.as_os_str().is_empty()) {
        if setting.is_dir() {
            if let Some(program) = executable_in(setting, "codeql", &extensions)
                .or_else(|| executable_in(&setting.join("codeql"), "codeql", &extensions))
            {
                found.push(CodeqlCli::new(program));
            }
        } else if setting.is_file() {
            found.push(CodeqlCli::new(setting));
        }
    }
    if let Some(program) = find_in_path("codeql", path) {
        found.push(CodeqlCli::new(program));
    }
    if let Some(gh) = find_in_path("gh", path) {
        found.push(CodeqlCli::gh(gh));
    }
    found.dedup();
    found
}

/// Première CLI possible d'après le réglage et le `PATH` du processus.
pub fn locate(setting: Option<&Path>) -> Option<CodeqlCli> {
    let path = std::env::var_os("PATH");
    candidates(setting, path.as_deref()).into_iter().next()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suites() {
        assert_eq!(
            default_suite("csharp"),
            "codeql/csharp-queries:codeql-suites/csharp-code-scanning.qls"
        );
        assert_eq!(
            suite_reference("javascript-typescript", Suite::SecurityExtended),
            "codeql/javascript-queries:codeql-suites/javascript-security-extended.qls"
        );
        assert_eq!(
            suite_reference("C#", Suite::SecurityAndQuality),
            "codeql/csharp-queries:codeql-suites/csharp-security-and-quality.qls"
        );
        assert_eq!(pack_language("Python"), "python");
        assert_eq!(
            serde_json::to_value(Suite::SecurityExtended).unwrap(),
            "security-extended"
        );
    }

    #[test]
    fn creation_de_la_base() {
        // Mêmes arguments que l'action CodeQL de Makeneko.
        let args = DatabaseCreate::new("/src/.codeql/csharp-db", "csharp")
            .source_root("/src")
            .overwrite(true)
            .command("  dotnet build  ")
            .args();
        assert_eq!(
            args,
            [
                "database",
                "create",
                "/src/.codeql/csharp-db",
                "--language=csharp",
                "--source-root=/src",
                "--overwrite",
                "--command=dotnet build"
            ]
        );
        let args = DatabaseCreate::new("db", "javascript-typescript")
            .build_mode(BuildMode::None)
            .command("")
            .threads(0)
            .ram(4096)
            .args();
        assert_eq!(
            args,
            [
                "database",
                "create",
                "db",
                "--language=javascript-typescript",
                "--build-mode=none",
                "--threads=0",
                "--ram=4096"
            ]
        );
    }

    #[test]
    fn analyse() {
        let args = DatabaseAnalyze::new("db", "out/codeql-csharp.sarif")
            .query(default_suite("csharp"))
            .args();
        assert_eq!(
            args,
            [
                "database",
                "analyze",
                "db",
                "codeql/csharp-queries:codeql-suites/csharp-code-scanning.qls",
                "--format=sarif-latest",
                "--output=out/codeql-csharp.sarif"
            ]
        );
        let args = DatabaseAnalyze::new("db", "r.sarif")
            .query(suite_reference("csharp", Suite::SecurityExtended))
            .query("acme/requetes-maison@1.2.0")
            .query(" ")
            .sarif_category("/language:csharp")
            .download(true)
            .threads(-1)
            .args();
        assert_eq!(
            args[3..],
            [
                "codeql/csharp-queries:codeql-suites/csharp-security-extended.qls",
                "acme/requetes-maison@1.2.0",
                "--format=sarif-latest",
                "--output=r.sarif",
                "--sarif-category=/language:csharp",
                "--download",
                "--threads=-1"
            ]
        );
    }

    #[test]
    fn langages_et_version() {
        assert_eq!(resolve_languages_args(), ["resolve", "languages", "--format=json"]);
        let json =
            r#"{"javascript":["/opt/codeql/javascript"],"csharp":["/opt/codeql/csharp"],"go":["/opt/codeql/go"]}"#;
        assert_eq!(parse_languages(json), ["csharp", "go", "javascript"]);
        let text = "csharp (/opt/codeql/csharp)\njavascript (/opt/codeql/javascript)\n";
        assert_eq!(parse_languages(text), ["csharp", "javascript"]);

        assert_eq!(version_args(), ["version", "--format=json"]);
        let json = r#"{"productName":"CodeQL","vendor":"GitHub","version":"2.19.3","sha":"a2c21ac","branches":["codeql-cli-2.19.3"]}"#;
        let version = parse_version(json).unwrap();
        assert_eq!((version.major, version.minor, version.patch), (2, 19, 3));
        assert!(version.at_least(2, 16));
        assert!(!version.at_least(2, 20));
        let text = "CodeQL command-line toolchain release 2.15.5.\nCopyright (C) 2019-2023 GitHub, Inc.\n";
        assert_eq!(parse_version(text).unwrap().text, "2.15.5");
        let missing = parse_version("unknown command \"codeql\" for \"gh\"").unwrap_err();
        assert_eq!(missing.code, crate::ErrorCode::UnexpectedOutput);
    }

    #[test]
    fn recherche_de_la_cli() {
        let dir = std::env::temp_dir().join(format!("bestiaire-codeql-{}", std::process::id()));
        let bundle = dir.join("bundle").join("codeql");
        let bin = dir.join("bin");
        std::fs::create_dir_all(&bundle).unwrap();
        std::fs::create_dir_all(&bin).unwrap();
        let exe = if cfg!(windows) { ".exe" } else { "" };
        std::fs::write(bundle.join(format!("codeql{exe}")), "").unwrap();
        std::fs::write(bin.join(format!("gh{exe}")), "").unwrap();
        let path = std::env::join_paths([&bin]).unwrap();

        let found = candidates(Some(&dir.join("bundle")), Some(&path));
        assert_eq!(found.len(), 2);
        assert_eq!(found[0], CodeqlCli::new(bundle.join(format!("codeql{exe}"))));
        assert!(found[1].is_gh());
        assert_eq!(found[1].args(&version_args()), ["codeql", "version", "--format=json"]);
        // Sans réglage ni `codeql` dans le PATH : `gh codeql` seulement.
        let found = candidates(None, Some(&path));
        assert_eq!(found.len(), 1);
        assert!(found[0].is_gh());
        assert!(candidates(Some(Path::new("")), None).is_empty());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn entrees_relatives_du_path_ignorees() {
        // Le dossier courant des tests est celui du crate : `.` et `src` y mènent à des fichiers.
        let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
        assert!(Path::new("Cargo.toml").is_file() && Path::new("src").join("lib.rs").is_file());
        let relative = std::env::join_paths([Path::new("."), Path::new("src"), Path::new("")]).unwrap();
        assert_eq!(find_in_path("Cargo.toml", Some(&relative)), None);
        assert_eq!(find_in_path("lib.rs", Some(&relative)), None);
        // Une entrée absolue, après une relative : trouvée.
        let mixed = std::env::join_paths([Path::new("."), manifest]).unwrap();
        assert_eq!(
            find_in_path("Cargo.toml", Some(&mixed)),
            Some(manifest.join("Cargo.toml"))
        );
    }
}
