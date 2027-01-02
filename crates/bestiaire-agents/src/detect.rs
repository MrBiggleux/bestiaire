//! CLI des agents : où les trouver, installées ou non, leur version (rapide, sans réseau).

use std::path::PathBuf;
use std::process::{Command, Stdio};

use serde::{Deserialize, Serialize};

/// Agent pris en charge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AgentKind {
    /// GitHub Copilot CLI (`copilot`), par l'Agent Client Protocol.
    Copilot,
    /// Claude Code (`claude`), par son flux JSON.
    Claude,
}

impl AgentKind {
    pub const ALL: [Self; 2] = [Self::Copilot, Self::Claude];

    fn names(self) -> &'static [&'static str] {
        match (self, cfg!(windows)) {
            (Self::Copilot, true) => &["copilot.exe", "copilot.cmd"],
            (Self::Copilot, false) => &["copilot"],
            (Self::Claude, true) => &["claude.exe", "claude.cmd"],
            (Self::Claude, false) => &["claude"],
        }
    }
}

/// CLI installée ou non, et sa version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentStatus {
    pub kind: AgentKind,
    pub installed: bool,
    pub version: Option<String>,
}

/// Dossiers où chercher les CLI : ceux de Copilot CLI (PATH sans ses entrées relatives, npm,
/// Homebrew…) et l'installation locale de Claude Code (`~/.claude/local`, `~/.local/bin`).
/// Donné aussi comme PATH aux agents (la version npm a besoin de `node`).
pub fn search_path() -> Vec<PathBuf> {
    let mut dirs = bestiaire_ai::copilot::search_path();
    let home = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(PathBuf::from);
    if let Some(home) = home {
        for dir in [home.join(".claude").join("local"), home.join(".local").join("bin")] {
            if !dirs.contains(&dir) {
                dirs.push(dir);
            }
        }
    }
    dirs
}

/// Chemin de la CLI de `kind`, si elle est installée.
pub fn program(kind: AgentKind) -> Option<PathBuf> {
    search_path()
        .into_iter()
        .flat_map(|dir| kind.names().iter().map(move |name| dir.join(name)))
        .find(|path| path.is_file())
}

/// CLI de `kind` installée ou non, et sa version (`--version`).
pub fn status(kind: AgentKind) -> AgentStatus {
    let Some(program) = program(kind) else {
        return AgentStatus {
            kind,
            installed: false,
            version: None,
        };
    };
    let mut cmd = Command::new(&program);
    if let Ok(path) = std::env::join_paths(search_path()) {
        cmd.env("PATH", path);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    let version = cmd
        .arg("--version")
        .stdin(Stdio::null())
        .output()
        .ok()
        .filter(|o| o.status.success())
        .and_then(|o| version_in(&String::from_utf8_lossy(&o.stdout)));
    AgentStatus {
        kind,
        installed: true,
        version,
    }
}

/// Premier mot qui commence par un chiffre (`1.0.42 (Claude Code)`, `GitHub Copilot CLI 0.0.400.`).
fn version_in(text: &str) -> Option<String> {
    text.split_whitespace()
        .find(|w| w.chars().next().is_some_and(|c| c.is_ascii_digit()))
        .map(|v| v.trim_end_matches('.').to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions() {
        assert_eq!(version_in("1.0.42 (Claude Code)").as_deref(), Some("1.0.42"));
        assert_eq!(version_in("GitHub Copilot CLI 0.0.400.").as_deref(), Some("0.0.400"));
        assert_eq!(version_in("aucune"), None);
    }

    /// Les entrées relatives du PATH (`.`, `node_modules/.bin`) sont retirées par
    /// `bestiaire_ai::copilot::search_path` : une CLI du dossier courant n'est jamais prise.
    #[test]
    fn dossiers_de_recherche_absolus() {
        assert!(search_path().iter().all(|dir| dir.is_absolute()));
    }
}
