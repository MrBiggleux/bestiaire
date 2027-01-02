//! Interpréteurs de commandes du système (PowerShell, cmd, zsh, bash…) et recherche d'un
//! programme dans le `PATH` : une application propose ce qui est installé, jamais une ligne
//! de commande libre venue de l'interface.

use std::env;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use serde::Serialize;

/// Interpréteur trouvé sur le poste.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Shell {
    /// Identifiant stable : `pwsh`, `powershell`, `cmd`, `git-bash`, `zsh`, `bash`, `fish`, `sh`.
    pub id: String,
    pub program: PathBuf,
    pub args: Vec<String>,
    /// Interpréteur par défaut de l'utilisateur (`$SHELL`, sinon PowerShell).
    pub default: bool,
}

impl Shell {
    /// Commande qui le lance.
    pub fn command(&self) -> crate::Command {
        crate::Command::new(&self.program).args(&self.args)
    }
}

/// Programme exécutable ?
fn executable(path: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        path.metadata()
            .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
    }
    #[cfg(not(unix))]
    {
        path.is_file()
    }
}

/// Extensions d'un programme sous Windows (`PATHEXT`), sans effet ailleurs.
fn extensions() -> Vec<String> {
    if cfg!(windows) {
        let text = env::var("PATHEXT").unwrap_or_else(|_| ".COM;.EXE;.BAT;.CMD".into());
        text.split(';')
            .filter(|e| !e.is_empty())
            .map(str::to_ascii_lowercase)
            .collect()
    } else {
        Vec::new()
    }
}

/// Premier `name` exécutable dans `dirs` (avec les extensions données, s'il n'en a pas). Un
/// dossier relatif (`.`, `bin`, une entrée vide du `PATH`) est ignoré : il se lirait depuis le
/// dossier courant, qui peut être un dépôt inconnu, et un programme posé là serait lancé à la
/// place du vrai.
pub fn find_in<I>(dirs: I, name: &str, extensions: &[String]) -> Option<PathBuf>
where
    I: IntoIterator,
    I::Item: AsRef<Path>,
{
    let has_ext = Path::new(name).extension().is_some();
    for dir in dirs {
        let dir = dir.as_ref();
        if !dir.is_absolute() {
            continue;
        }
        let plain = dir.join(name);
        if (has_ext || extensions.is_empty()) && executable(&plain) {
            return Some(plain);
        }
        for ext in extensions {
            let candidate = dir.join(format!("{name}{ext}"));
            if executable(&candidate) {
                return Some(candidate);
            }
        }
    }
    None
}

/// Dossiers du `PATH` de l'application, sans ses entrées relatives (voir [`find_in`]).
pub fn path_dirs() -> Vec<PathBuf> {
    env::var_os("PATH")
        .map(|p| env::split_paths(&p).filter(|dir| dir.is_absolute()).collect())
        .unwrap_or_default()
}

/// Programme trouvé dans le `PATH` (`sqlplus`, `psql`…), extensions de Windows comprises.
pub fn find_program(name: &str) -> Option<PathBuf> {
    find_in(path_dirs(), name, &extensions())
}

/// Programme trouvé dans le `PATH`, puis dans les dossiers donnés (emplacements usuels, que
/// le `PATH` d'une application lancée depuis le Finder ou le menu ne contient pas toujours).
pub fn find_program_or(name: &str, extra: &[PathBuf]) -> Option<PathBuf> {
    find_program(name).or_else(|| find_in(extra, name, &extensions()))
}

/// `LANG` à donner aux programmes quand l'application n'en a aucun réglage de langue
/// (application lancée depuis le Finder sous macOS : sans lui, les accents s'affichent en
/// codes). `None` si une variable de langue existe déjà, et hors macOS.
pub fn utf8_locale() -> Option<&'static str> {
    let set = |k: &str| env::var_os(k).is_some_and(|v| !v.is_empty());
    (cfg!(target_os = "macos") && !set("LANG") && !set("LC_ALL") && !set("LC_CTYPE")).then_some("en_US.UTF-8")
}

/// Interpréteurs installés, le défaut en premier.
pub fn system_shells() -> Vec<Shell> {
    let mut shells = if cfg!(windows) { windows_shells() } else { unix_shells() };
    if let Some(i) = shells.iter().position(|s| s.default) {
        let first = shells.remove(i);
        shells.insert(0, first);
    } else if let Some(first) = shells.first_mut() {
        first.default = true;
    }
    shells
}

fn shell(id: &str, program: PathBuf, args: &[&str]) -> Shell {
    Shell {
        id: id.into(),
        program,
        args: args.iter().map(|a| a.to_string()).collect(),
        default: false,
    }
}

fn windows_shells() -> Vec<Shell> {
    let root = env::var_os("SystemRoot")
        .map(PathBuf::from)
        .unwrap_or_else(|| r"C:\Windows".into());
    let system32 = root.join("System32");
    let programs = env::var_os("ProgramFiles").map(PathBuf::from);
    let exts = extensions();
    let mut shells = Vec::new();
    let pwsh = find_program("pwsh").or_else(|| {
        programs
            .as_ref()
            .and_then(|p| find_in([p.join(r"PowerShell\7")], "pwsh", &exts))
    });
    let has_pwsh = pwsh.is_some();
    if let Some(p) = pwsh {
        shells.push(Shell {
            default: true,
            ..shell("pwsh", p, &["-NoLogo"])
        });
    }
    let powershell = system32.join(r"WindowsPowerShell\v1.0\powershell.exe");
    if powershell.is_file() {
        shells.push(Shell {
            default: !has_pwsh,
            ..shell("powershell", powershell, &["-NoLogo"])
        });
    }
    let cmd = env::var_os("ComSpec").map(PathBuf::from).filter(|p| p.is_file());
    if let Some(cmd) = cmd.or_else(|| Some(system32.join("cmd.exe")).filter(|p| p.is_file())) {
        shells.push(shell("cmd", cmd, &[]));
    }
    if let Some(bash) = programs.and_then(|p| Some(p.join(r"Git\bin\bash.exe")).filter(|b| b.is_file())) {
        shells.push(shell("git-bash", bash, &["--login", "-i"]));
    }
    shells
}

fn unix_shells() -> Vec<Shell> {
    let usual: Vec<PathBuf> = ["/bin", "/usr/bin", "/usr/local/bin", "/opt/homebrew/bin"]
        .iter()
        .map(PathBuf::from)
        .collect();
    let user = env::var_os("SHELL").map(PathBuf::from).filter(|p| executable(p));
    let user_id = user
        .as_ref()
        .and_then(|p| p.file_name())
        .and_then(OsStr::to_str)
        .map(str::to_string);
    // macOS : shell de connexion, comme Terminal.app (sinon le PATH de ~/.zprofile manque).
    let login: &[&str] = if cfg!(target_os = "macos") { &["-l"] } else { &[] };
    let mut shells = Vec::new();
    for id in ["zsh", "bash", "fish", "sh"] {
        let program = match (&user, user_id.as_deref()) {
            (Some(p), Some(u)) if u == id => Some(p.clone()),
            _ => find_program_or(id, &usual),
        };
        if let Some(program) = program {
            shells.push(Shell {
                default: user_id.as_deref() == Some(id),
                ..shell(id, program, login)
            });
        }
    }
    shells
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn programme_trouve_dans_les_dossiers() {
        let dir = std::env::temp_dir().join(format!("bestiaire-terminal-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let tool = dir.join("outil");
        std::fs::write(&tool, "#!/bin/sh\n").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(find_in([&dir], "outil", &[]), None, "pas exécutable");
            std::fs::set_permissions(&tool, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        assert_eq!(find_in([&dir], "outil", &[]), Some(tool.clone()));
        assert_eq!(find_in([&dir], "absent", &[]), None);
        std::fs::write(dir.join("autre.exe"), "").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(dir.join("autre.exe"), std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        assert_eq!(
            find_in([&dir], "autre", &[".exe".to_string()]),
            Some(dir.join("autre.exe"))
        );
        // Le même dossier écrit depuis le dossier courant (`../../tmp/…`) : ignoré, comme `.`.
        #[cfg(unix)]
        {
            let depth = std::env::current_dir().unwrap().components().count();
            let relative = PathBuf::from("../".repeat(depth)).join(dir.strip_prefix("/").unwrap());
            assert!(relative.join("outil").is_file(), "{relative:?}");
            assert_eq!(find_in([&relative], "outil", &[]), None);
            assert_eq!(find_in([&relative, &dir], "outil", &[]), Some(tool.clone()));
        }
        assert_eq!(find_in([".", "", "src"], "shells.rs", &[]), None);
        assert!(path_dirs().iter().all(|d| d.is_absolute()));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn interpreteurs_unix() {
        let shells = system_shells();
        assert!(shells.iter().any(|s| s.id == "sh"), "{shells:?}");
        assert_eq!(shells.iter().filter(|s| s.default).count(), 1);
        assert!(shells[0].default);
    }
}
