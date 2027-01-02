//! Fournisseur GitHub Copilot : la demande passe par GitHub Copilot CLI (`copilot`), installée
//! et connectée par l'utilisateur (`copilot login`, ou la session de `gh`). L'application ne
//! voit aucun jeton : la CLI s'authentifie seule (elle échange elle-même le jeton GitHub contre
//! celui de Copilot), et l'usage est décompté de l'abonnement Copilot de l'utilisateur (ou de
//! son entreprise).
//!
//! Mode non interactif, sans aucun outil (`--available-tools none`) : le modèle ne peut ni
//! lire, ni écrire, ni lancer de commande ; il répond seulement. La demande est passée sur
//! l'entrée standard (pas de limite de longueur de la ligne de commande sous Windows), la
//! réponse lue au fil de l'eau sur la sortie (`-s` : la réponse seule).
//!
//! Repris des quatre copies (mêmes 750 lignes, à quelques corrections près) : connexion de
//! Makeneko (délai de 15 minutes, repli sans `--device-code` pour une CLI antérieure à 1.0.77,
//! sortie lue sans couper un caractère UTF-8), dossier de travail de Gitsune (propre à chaque
//! demande, supprimé à la fin). En plus : programme choisi ([`Cli::at`]), conversation entière
//! ([`complete_request`]), annulation par [`Cancel`].

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use serde::Serialize;

use crate::cancel::Cancel;
use crate::error::{Error, Result, err};
use crate::message::{AiText, Part, Prompt, Request, Role};

/// Délai maximal d'une demande (au-delà, la CLI est arrêtée).
const TIMEOUT: Duration = Duration::from_secs(300);

/// Délai maximal d'une connexion : le code de GitHub reste valable 15 minutes.
const LOGIN_TIMEOUT: Duration = Duration::from_secs(900);

/// Délai laissé à la CLI pour se terminer une fois la connexion constatée.
const LOGIN_GRACE: Duration = Duration::from_secs(8);

/// Page de saisie du code si la CLI ne la donne pas (GitHub.com).
const DEVICE_URL: &str = "https://github.com/login/device";

/// Sujet des erreurs.
const LABEL: &str = "GitHub Copilot";

#[cfg(windows)]
const NAMES: &[&str] = &["copilot.exe", "copilot.cmd"];
#[cfg(not(windows))]
const NAMES: &[&str] = &["copilot"];

fn home() -> Option<PathBuf> {
    std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(PathBuf::from)
}

/// Dossiers où chercher la CLI en plus du PATH : une application lancée depuis le Finder
/// (macOS) ou un raccourci n'hérite pas du PATH du terminal (Homebrew, npm…).
fn extra_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if cfg!(windows) {
        if let Some(appdata) = std::env::var_os("APPDATA") {
            dirs.push(Path::new(&appdata).join("npm"));
        }
        if let Some(local) = std::env::var_os("LOCALAPPDATA") {
            let local = Path::new(&local);
            dirs.push(local.join("Microsoft").join("WinGet").join("Links"));
            dirs.push(local.join("Programs").join("GitHub Copilot CLI"));
        }
    } else {
        dirs.push("/opt/homebrew/bin".into());
        dirs.push("/usr/local/bin".into());
        if let Some(home) = home() {
            dirs.push(home.join(".local/bin"));
            dirs.push(home.join(".npm-global/bin"));
            dirs.push(home.join(".volta/bin"));
        }
    }
    dirs
}

/// Dossiers d'une valeur de `PATH`, absolus seulement : une entrée relative (`.`, `bin`, une
/// entrée vide) se lit depuis le dossier courant, qui peut être un dépôt inconnu ; un
/// programme posé là serait lancé à la place de la vraie CLI.
fn absolute_dirs(path: &std::ffi::OsStr) -> Vec<PathBuf> {
    std::env::split_paths(path).filter(|dir| dir.is_absolute()).collect()
}

/// PATH donné à la CLI : celui de l'application sans ses entrées relatives, complété des
/// dossiers usuels (la version npm de la CLI a besoin de `node`, souvent rangé à côté).
pub fn search_path() -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = std::env::var_os("PATH").map(|p| absolute_dirs(&p)).unwrap_or_default();
    for dir in extra_dirs() {
        if !dirs.contains(&dir) {
            dirs.push(dir);
        }
    }
    dirs
}

/// Chemin de la CLI, si elle est installée.
pub fn program() -> Option<PathBuf> {
    search_path()
        .into_iter()
        .flat_map(|dir| NAMES.iter().map(move |name| dir.join(name)))
        .find(|path| path.is_file())
}

/// État de la CLI pour les réglages : installée ou non, sa version et sa connexion.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CopilotStatus {
    pub installed: bool,
    pub version: Option<String>,
    /// Identification que la CLI utilisera (`None` : aucune trouvée, connexion à faire).
    pub auth: Option<CopilotAuth>,
}

/// D'où la CLI tire son identification, dans son ordre de recherche.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum CopilotAuthSource {
    /// Variable d'environnement (`COPILOT_GITHUB_TOKEN`, `GH_TOKEN`, `GITHUB_TOKEN`).
    Env,
    /// Compte connecté par `copilot login` (jeton dans le trousseau du système).
    Login,
    /// Session de GitHub CLI (`gh auth login`).
    Gh,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CopilotAuth {
    pub source: CopilotAuthSource,
    /// Identifiant GitHub, s'il est connu.
    pub login: Option<String>,
    /// Hôte (`https://github.com`, GHE…) ou nom de la variable d'environnement.
    pub detail: Option<String>,
}

/// Variables lues par la CLI avant tout (la première non vide l'emporte).
const TOKEN_VARS: [&str; 3] = ["COPILOT_GITHUB_TOKEN", "GH_TOKEN", "GITHUB_TOKEN"];

/// Compte retenu par `copilot login` d'après `config.json` : le dernier connecté s'il est
/// toujours dans la liste des comptes, sinon le premier ; ou un jeton rangé dans le fichier
/// faute de trousseau. Le jeton lui-même n'est jamais lu. Les versions 1.x de la CLI écrivent
/// les clés en camelCase (`lastLoggedInUser`, `loggedInUsers`, `copilotTokens`), les
/// précédentes en snake_case : les deux sont lues.
fn login_from_config(text: &str) -> Option<CopilotAuth> {
    // Le fichier peut commencer par des lignes de commentaire (`//`).
    let json: String = text
        .lines()
        .filter(|l| !l.trim_start().starts_with("//"))
        .collect::<Vec<_>>()
        .join("\n");
    let value: serde_json::Value = serde_json::from_str(&json).ok()?;
    let user = |v: &serde_json::Value| {
        let login = v["login"].as_str().filter(|s| !s.trim().is_empty())?;
        Some((login.to_string(), v["host"].as_str().map(str::to_string)))
    };
    // Première clé présente parmi ses deux orthographes.
    let key = |camel: &str, snake: &str| {
        let v = &value[camel];
        if v.is_null() { value[snake].clone() } else { v.clone() }
    };
    let users: Option<Vec<(String, Option<String>)>> = key("loggedInUsers", "logged_in_users")
        .as_array()
        .map(|list| list.iter().filter_map(user).collect());
    let last = user(&key("lastLoggedInUser", "last_logged_in_user"));
    let chosen = match (&users, last) {
        (Some(users), Some(last)) if users.iter().any(|u| u.0 == last.0) => Some(last),
        (Some(users), _) => users.first().cloned(),
        (None, last) => last,
    };
    if let Some((login, host)) = chosen {
        return Some(CopilotAuth {
            source: CopilotAuthSource::Login,
            login: Some(login),
            detail: host,
        });
    }
    let has_tokens = match &key("copilotTokens", "copilot_tokens") {
        serde_json::Value::String(s) => !s.trim().is_empty(),
        serde_json::Value::Object(o) => !o.is_empty(),
        _ => false,
    };
    has_tokens.then_some(CopilotAuth {
        source: CopilotAuthSource::Login,
        login: None,
        detail: None,
    })
}

/// Compte de GitHub CLI pour github.com d'après `hosts.yml` (seule la ligne `user:` est
/// lue : un éventuel jeton du fichier est ignoré).
fn login_from_gh_hosts(text: &str) -> Option<CopilotAuth> {
    let mut in_github = false;
    for line in text.lines() {
        if !line.starts_with(' ') && !line.starts_with('\t') {
            in_github = line.trim_end() == "github.com:";
            continue;
        }
        let Some(user) = line.trim().strip_prefix("user:").filter(|_| in_github) else {
            continue;
        };
        let user = user.trim().trim_matches(['"', '\'']);
        if !user.is_empty() {
            return Some(CopilotAuth {
                source: CopilotAuthSource::Gh,
                login: Some(user.to_string()),
                detail: Some("github.com".into()),
            });
        }
    }
    None
}

/// Fichier de configuration de Copilot CLI (`COPILOT_HOME`, sinon `~/.copilot`).
fn copilot_config() -> Option<PathBuf> {
    let dir = std::env::var_os("COPILOT_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| home().map(|h| h.join(".copilot")))?;
    Some(dir.join("config.json"))
}

/// `hosts.yml` de GitHub CLI (`GH_CONFIG_DIR`, sinon son dossier de configuration).
fn gh_hosts() -> Option<PathBuf> {
    let env = |name: &str| std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    let dir = env("GH_CONFIG_DIR").or_else(|| {
        if cfg!(windows) {
            env("APPDATA").map(|d| d.join("GitHub CLI"))
        } else {
            env("XDG_CONFIG_HOME")
                .map(|d| d.join("gh"))
                .or_else(|| home().map(|h| h.join(".config").join("gh")))
        }
    })?;
    Some(dir.join("hosts.yml"))
}

/// Identification que la CLI utilisera, dans son ordre de recherche ; locale, sans réseau ni
/// requête facturée (elle ne dit pas si le jeton est encore accepté).
pub fn auth() -> Option<CopilotAuth> {
    if let Some(var) = TOKEN_VARS
        .iter()
        .find(|v| std::env::var_os(v).is_some_and(|x| !x.is_empty()))
    {
        return Some(CopilotAuth {
            source: CopilotAuthSource::Env,
            login: None,
            detail: Some((*var).to_string()),
        });
    }
    config_auth().or_else(|| {
        let text = std::fs::read_to_string(gh_hosts()?).ok()?;
        login_from_gh_hosts(&text)
    })
}

/// Compte connecté par `copilot login`, d'après son `config.json`.
fn config_auth() -> Option<CopilotAuth> {
    let text = std::fs::read_to_string(copilot_config()?).ok()?;
    login_from_config(&text)
}

/// Code à saisir sur la page de GitHub pour autoriser la CLI (flux « device code »).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceCode {
    /// Page de vérification (`https://github.com/login/device`).
    pub url: String,
    /// Code à usage unique (`1234-5678`).
    pub code: String,
}

/// Demande d'arrêt de la connexion en cours (bouton « Annuler »).
static LOGIN_CANCEL: AtomicBool = AtomicBool::new(false);

/// Arrête la connexion en cours, s'il y en a une.
pub fn cancel_login() {
    LOGIN_CANCEL.store(true, Ordering::SeqCst);
}

/// Sortie de la CLI sans séquences d'échappement ANSI (couleurs, styles).
fn strip_ansi(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' {
            if chars.peek() == Some(&'[') {
                chars.next();
                // Paramètres puis une lettre finale.
                for c in chars.by_ref() {
                    if c.is_ascii_alphabetic() {
                        break;
                    }
                }
            }
            continue;
        }
        out.push(c);
    }
    out
}

/// Code et page de vérification dans la sortie de `copilot login --device-code`
/// (« To authenticate, visit https://github.com/login/device and enter code 1234-5678 »).
pub fn device_code(output: &str) -> Option<DeviceCode> {
    let text = strip_ansi(output);
    let trim = |w: &str| {
        w.trim_matches(|c: char| !c.is_ascii_alphanumeric() && c != '/' && c != '-')
            .to_string()
    };
    let words: Vec<String> = text.split_whitespace().map(trim).collect();
    let code = words.iter().find(|w| {
        let parts: Vec<&str> = w.split('-').collect();
        parts.len() == 2
            && parts
                .iter()
                .all(|p| p.len() == 4 && p.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit()))
    })?;
    let url = text
        .split_whitespace()
        .find(|w| w.starts_with("http") && w.contains("/login/device"))
        .map(|w| w.trim_end_matches(|c: char| ".,;:)\"'".contains(c)).to_string())
        .unwrap_or_else(|| DEVICE_URL.to_string());
    Some(DeviceCode {
        url,
        code: code.clone(),
    })
}

/// Ajoute à `pending` les octets lus et rend le texte complet (un caractère UTF-8 coupé entre
/// deux lectures attend la suivante).
fn take_text(pending: &mut Vec<u8>, bytes: &[u8]) -> String {
    pending.extend_from_slice(bytes);
    let valid = match std::str::from_utf8(pending) {
        Ok(_) => pending.len(),
        Err(e) if e.error_len().is_none() => e.valid_up_to(),
        // Octets invalides : remplacés, rien n'est retenu.
        Err(_) => pending.len(),
    };
    let text = String::from_utf8_lossy(&pending[..valid]).into_owned();
    pending.drain(..valid);
    text
}

/// Lit un flux de la CLI au fil de l'eau et transmet chaque morceau (texte brut).
fn forward(mut stream: impl Read + Send + 'static, tx: std::sync::mpsc::Sender<String>) {
    std::thread::spawn(move || {
        let mut pending = Vec::new();
        let mut buf = [0u8; 1024];
        while let Ok(n) = stream.read(&mut buf) {
            if n == 0 || tx.send(take_text(&mut pending, &buf[..n])).is_err() {
                break;
            }
        }
    });
}

/// Option refusée par une ancienne version de la CLI.
fn unknown_option(output: &str) -> bool {
    let lower = output.to_lowercase();
    lower.contains("unknown option") || lower.contains("unknown argument")
}

fn login_error(detail: impl Into<String>) -> Error {
    err!(ProcessFailed, "copilot login").detail(detail.into())
}

/// Texte envoyé à la CLI : la consigne puis la demande. La CLI garde sa propre consigne
/// d'agent ; la nôtre, dans le message, lui dit de répondre directement.
pub fn prompt_text(prompt: &Prompt) -> String {
    format!(
        "<instructions>\n{}\n\nYou have no tools: answer directly with the requested output only, whatever its \
         length.\n</instructions>\n\n{}\n",
        prompt.system, prompt.user
    )
}

/// Texte envoyé pour une conversation : comme [`prompt_text`] pour un seul message, sinon les
/// tours précédents entre balises puis le dernier message. Les outils ne passent pas par la
/// CLI (`tools` : `invalidInput`).
pub fn request_text(request: &Request) -> Result<String> {
    if !request.tools.is_empty() || request.messages.iter().any(|m| m.tool_calls().next().is_some()) {
        return Err(err!(InvalidInput, "tools").detail("copilot"));
    }
    let Some((last, history)) = request.messages.split_last() else {
        return Err(err!(InvalidInput, "messages"));
    };
    let mut user = String::new();
    if !history.is_empty() {
        user.push_str("<conversation>\n");
        for message in history {
            let role = match message.role {
                Role::User => "user",
                Role::Assistant => "assistant",
            };
            user.push_str(&format!("<{role}>\n{}\n</{role}>\n", text_of(&message.content)));
        }
        user.push_str("</conversation>\n\n");
    }
    user.push_str(&text_of(&last.content));
    Ok(prompt_text(&Prompt {
        system: request.system.clone(),
        user,
        max_tokens: request.max_tokens,
        effort: request.effort,
    }))
}

fn text_of(parts: &[Part]) -> String {
    parts
        .iter()
        .filter_map(|p| match p {
            Part::Text { text } => Some(text.as_str()),
            _ => None,
        })
        .collect()
}

/// Erreur d'après la sortie d'erreur de la CLI.
fn failure(stderr: &str) -> Error {
    let text = stderr.trim();
    let lower = text.to_lowercase();
    if lower.contains("no authentication information")
        || lower.contains("could not be validated")
        || lower.contains("/login")
        || lower.contains("not authenticated")
    {
        return err!(CopilotLogin).detail(text);
    }
    if lower.contains("rate limit") || lower.contains("quota") {
        return err!(AiBusy, LABEL).detail(text);
    }
    err!(AiProvider, LABEL).detail(text)
}

/// Arrête la CLI et, sous Windows, les processus qu'elle a lancés (le lanceur `.cmd` de npm
/// lance `node`, qui garderait sinon les tubes ouverts).
fn stop(child: &mut Child) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let _ = Command::new("taskkill")
            .args(["/PID", &child.id().to_string(), "/T", "/F"])
            .creation_flags(0x0800_0000)
            .output();
    }
    let _ = child.kill();
    let _ = child.wait();
}

/// GitHub Copilot CLI à un emplacement donné.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cli {
    program: PathBuf,
}

impl Cli {
    /// La CLI installée (PATH et dossiers usuels).
    pub fn locate() -> Option<Self> {
        program().map(Self::at)
    }

    /// La CLI à cet emplacement (réglage de l'utilisateur, tests).
    pub fn at(program: impl Into<PathBuf>) -> Self {
        Self {
            program: program.into(),
        }
    }

    pub fn program(&self) -> &Path {
        &self.program
    }

    fn command(&self) -> Command {
        let mut cmd = Command::new(&self.program);
        if let Ok(path) = std::env::join_paths(search_path()) {
            cmd.env("PATH", path);
        }
        cmd.env("NO_COLOR", "1");
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW : pas de console qui s'affiche
        }
        cmd
    }

    /// Version et compte qu'elle utilisera (rapide, sans réseau ni requête facturée).
    pub fn status(&self) -> CopilotStatus {
        let version = self
            .command()
            .arg("--version")
            .stdin(Stdio::null())
            .output()
            .ok()
            .filter(|o| o.status.success())
            .and_then(|o| {
                let text = String::from_utf8_lossy(&o.stdout).into_owned();
                text.split_whitespace()
                    .find(|w| w.chars().next().is_some_and(|c| c.is_ascii_digit()))
                    .map(|v| v.trim_end_matches('.').to_string())
            });
        CopilotStatus {
            installed: true,
            version,
            auth: auth(),
        }
    }

    /// Connexion de la CLI au compte GitHub, par code à saisir sur github.com : `on_code` le
    /// reçoit dès que la CLI l'affiche, puis la CLI attend l'autorisation (au plus 15 minutes).
    /// Le flux par le navigateur (`--web-flow`, retour sur un port local) aboutissait à une
    /// erreur 500 de GitHub lancé depuis une application, sans terminal. Bloquant ; annulé
    /// par [`cancel_login`].
    pub fn login(&self, on_code: impl Fn(DeviceCode)) -> Result<()> {
        LOGIN_CANCEL.store(false, Ordering::SeqCst);
        match self.login_with(&["login", "--device-code"], &on_code) {
            // CLI antérieure à `--device-code` (avant 1.0.77) : le code y était le seul flux.
            Err(e) if unknown_option(e.detail.as_deref().unwrap_or_default()) => self.login_with(&["login"], &on_code),
            other => other,
        }
    }

    fn login_with(&self, args: &[&str], on_code: &dyn Fn(DeviceCode)) -> Result<()> {
        let mut child = self
            .command()
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| login_error(e.to_string()))?;
        // Le code peut arriver sur l'une ou l'autre sortie : les deux sont lues ensemble.
        let (tx, rx) = std::sync::mpsc::channel();
        if let Some(stdout) = child.stdout.take() {
            forward(stdout, tx.clone());
        }
        if let Some(stderr) = child.stderr.take() {
            forward(stderr, tx);
        }
        let mut output = String::new();
        let mut shown = false;
        let started = Instant::now();
        // Compte avant la connexion : un changement dans `config.json` signale qu'elle a abouti,
        // même si la CLI tarde à se terminer (le jeton reste à son seul usage).
        let before = config_auth();
        let mut signed_in: Option<Instant> = None;
        let mut ticks = 0u32;
        loop {
            while let Ok(chunk) = rx.try_recv() {
                output.push_str(&chunk);
            }
            if let Some(code) = device_code(&output).filter(|_| !shown) {
                shown = true;
                on_code(code);
            }
            // Connexion aboutie : message de la CLI, ou compte apparu dans sa configuration
            // (relue chaque seconde environ).
            ticks += 1;
            if signed_in.is_none()
                && (output.contains("Signed in successfully")
                    || (ticks.is_multiple_of(7) && config_auth().is_some_and(|now| Some(now) != before)))
            {
                signed_in = Some(Instant::now());
            }
            if let Some(status) = child.try_wait().map_err(|e| err!(Io).detail(e))? {
                if status.success() {
                    return Ok(());
                }
                // Dernière sortie (message d'erreur), le temps que les lecteurs la transmettent.
                std::thread::sleep(Duration::from_millis(100));
                while let Ok(chunk) = rx.try_recv() {
                    output.push_str(&chunk);
                }
                return Err(login_error(strip_ansi(&output).trim()));
            }
            if LOGIN_CANCEL.swap(false, Ordering::SeqCst) {
                stop(&mut child);
                // L'interface sait qu'elle a annulé : elle ne montre pas cette erreur.
                return Err(login_error("annulé"));
            }
            // Connectée mais la CLI ne se termine pas : arrêtée après un court délai (le temps
            // d'enregistrer le jeton et de vérifier la politique de l'organisation).
            if signed_in.is_some_and(|at| at.elapsed() > LOGIN_GRACE) {
                stop(&mut child);
                return Ok(());
            }
            if started.elapsed() > LOGIN_TIMEOUT {
                stop(&mut child);
                let said = strip_ansi(&output);
                return Err(login_error(match said.trim() {
                    "" => "délai dépassé".to_string(),
                    text => format!("délai dépassé — {text}"),
                }));
            }
            std::thread::sleep(Duration::from_millis(150));
        }
    }

    /// Envoie `request` à Copilot (`model` : `auto` ou vide pour laisser Copilot choisir) ;
    /// `on_text` reçoit chaque morceau de texte. Bloquant : à lancer hors du fil principal.
    pub fn complete(
        &self,
        model: &str,
        request: &Request,
        cancel: &Cancel,
        mut on_text: impl FnMut(&str),
    ) -> Result<AiText> {
        let input = request_text(request)?;
        // Dossier de travail vide : rien d'un dépôt n'est chargé (instructions, skills…).
        // Propre à cette demande (nom imprévisible, accès réservé à l'utilisateur), supprimé
        // à la fin : un autre compte ne peut pas y déposer d'instructions.
        let work = tempfile::Builder::new()
            .prefix("bestiaire-copilot-")
            .tempdir()
            .map_err(|e| err!(Io).detail(e))?;
        let mut cmd = self.command();
        cmd.args([
            "-s",
            "--no-color",
            "--stream",
            "on",
            "--available-tools",
            "none",
            "--no-custom-instructions",
            "--disable-builtin-mcps",
            "--no-ask-user",
            "--log-level",
            "none",
        ]);
        let model = model.trim();
        if !model.is_empty() && model != crate::COPILOT_AUTO {
            cmd.args(["--model", model]);
        }
        let mut child: Child = cmd
            .current_dir(work.path())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| err!(ProcessFailed, "copilot").detail(e))?;

        // Entrée, sortie et sortie d'erreur dans leurs fils : une longue demande ne bloque pas
        // la lecture de la réponse (tampons des tubes limités), et une CLI arrêtée dont un
        // processus enfant garde les tubes ouverts (lanceur `.cmd` de npm, script) ne bloque
        // pas la fin de la demande.
        let mut stdin = child.stdin.take();
        std::thread::spawn(move || {
            if let Some(stdin) = stdin.as_mut() {
                let _ = stdin.write_all(input.as_bytes());
            }
            drop(stdin);
        });
        let mut stderr = child.stderr.take();
        let (errors_tx, errors) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let mut text = String::new();
            if let Some(stderr) = stderr.as_mut() {
                let _ = stderr.read_to_string(&mut text);
            }
            let _ = errors_tx.send(text);
        });
        let mut stdout = child.stdout.take().ok_or_else(|| err!(Io))?;
        let (chunks_tx, chunks) = std::sync::mpsc::channel::<Vec<u8>>();
        std::thread::spawn(move || {
            let mut buf = [0u8; 4096];
            while let Ok(n) = stdout.read(&mut buf) {
                if n == 0 || chunks_tx.send(buf[..n].to_vec()).is_err() {
                    break;
                }
            }
        });

        // Annulation demandée ou délai dépassé : la CLI est arrêtée, sans attendre la fin de
        // sa sortie.
        let started = Instant::now();
        let mut out = AiText::default();
        let mut pending = Vec::new();
        let mut stopped = false;
        loop {
            if cancel.is_cancelled() || started.elapsed() > TIMEOUT {
                stopped = true;
                stop(&mut child);
                break;
            }
            match chunks.recv_timeout(Duration::from_millis(100)) {
                Ok(bytes) => {
                    let text = take_text(&mut pending, &bytes);
                    if !text.is_empty() {
                        out.text.push_str(&text);
                        on_text(&text);
                    }
                }
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
            }
        }
        if stopped {
            out.cancelled = cancel.is_cancelled();
            if !out.cancelled {
                return Err(err!(AiBusy, LABEL).detail("délai dépassé"));
            }
            return Ok(out);
        }
        let status = child.wait().map_err(|e| err!(Io).detail(e))?;
        let stderr = errors.recv_timeout(Duration::from_secs(2)).unwrap_or_default();
        if !status.success() {
            return Err(failure(&stderr));
        }
        // `-s` termine la réponse par une fin de ligne.
        let trimmed = out.text.trim_end().len();
        out.text.truncate(trimmed);
        Ok(out)
    }
}

/// Cherche la CLI, lit sa version et le compte qu'elle utilisera (rapide, sans réseau ni
/// requête facturée).
pub fn status() -> CopilotStatus {
    Cli::locate().map(|cli| cli.status()).unwrap_or_default()
}

/// Connexion de la CLI installée (voir [`Cli::login`]).
pub fn login(on_code: impl Fn(DeviceCode)) -> Result<()> {
    Cli::locate().ok_or_else(|| err!(CopilotMissing))?.login(on_code)
}

/// Demande en une consigne et un message, à la CLI installée (voir [`Cli::complete`]).
pub fn complete(model: &str, prompt: &Prompt, cancel: &Cancel, on_text: impl FnMut(&str)) -> Result<AiText> {
    complete_request(model, &Request::from(prompt), cancel, on_text)
}

/// Conversation entière, à la CLI installée (voir [`Cli::complete`]).
pub fn complete_request(model: &str, request: &Request, cancel: &Cancel, on_text: impl FnMut(&str)) -> Result<AiText> {
    Cli::locate()
        .ok_or_else(|| err!(CopilotMissing))?
        .complete(model, request, cancel, on_text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::message::Message;
    use crate::{ErrorCode, Tool};

    #[test]
    fn texte_coupe_entre_deux_lectures() {
        let mut pending = Vec::new();
        let bytes = "é".as_bytes();
        assert_eq!(take_text(&mut pending, &[b'a', bytes[0]]), "a");
        assert_eq!(take_text(&mut pending, &bytes[1..]), "é");
        assert!(pending.is_empty());
    }

    #[test]
    fn entrees_relatives_du_path_ignorees() {
        let root = std::env::temp_dir();
        assert!(root.is_absolute());
        let entries = [
            PathBuf::from("."),
            PathBuf::from("bin"),
            root.join("a"),
            PathBuf::from("node_modules").join(".bin"),
            PathBuf::new(),
            root.join("b"),
        ];
        let path = std::env::join_paths(&entries).unwrap();
        assert_eq!(absolute_dirs(&path), [root.join("a"), root.join("b")]);
        assert!(search_path().iter().all(|dir| dir.is_absolute()));
    }

    #[test]
    fn erreurs_de_la_cli() {
        assert_eq!(
            failure("Error: No authentication information found.").code,
            ErrorCode::CopilotLogin
        );
        assert_eq!(failure("Error: model unknown").code, ErrorCode::AiProvider);
        assert_eq!(failure("You have exceeded your rate limit").code, ErrorCode::AiBusy);
    }

    #[test]
    fn code_de_connexion() {
        let code = device_code(
            "To authenticate, visit https://github.com/login/device and enter code 1A2B-3C4D.\nWaiting for authorization...",
        );
        assert_eq!(
            code,
            Some(DeviceCode {
                url: "https://github.com/login/device".into(),
                code: "1A2B-3C4D".into(),
            })
        );
        assert_eq!(
            device_code("! First copy your one-time code: 1234-5678").map(|c| c.url),
            Some(DEVICE_URL.to_string())
        );
        assert_eq!(device_code("Waiting for authorization..."), None);
        assert_eq!(device_code("see read-only mode"), None);
        assert_eq!(device_code("version 1.0-beta"), None);
        assert!(unknown_option("error: unknown option '--device-code'"));
        // Sortie en couleurs (séquences ANSI autour du code).
        let colored = "\u{1b}[1mTo authenticate, visit https://github.com/login/device and enter code \
                       \u{1b}[33m1A2B-3C4D\u{1b}[0m.\nWaiting for authorization...";
        assert_eq!(device_code(colored).map(|c| c.code), Some("1A2B-3C4D".into()));
    }

    #[test]
    fn compte_de_copilot_login_1_x() {
        // Copilot CLI 1.x : clés en camelCase.
        let config = r#"{
  "lastLoggedInUser": { "host": "https://github.com", "login": "octocat" },
  "loggedInUsers": [{ "host": "https://github.com", "login": "octocat" }],
  "trustedFolders": []
}"#;
        let auth = login_from_config(config).unwrap();
        assert_eq!(auth.source, CopilotAuthSource::Login);
        assert_eq!(auth.login.as_deref(), Some("octocat"));
        assert_eq!(auth.detail.as_deref(), Some("https://github.com"));
        let tokens = login_from_config(r#"{ "copilotTokens": { "https://github.com:x": "…" } }"#);
        assert!(tokens.is_some_and(|a| a.login.is_none()));
        assert_eq!(login_from_config(r#"{ "trustedFolders": [] }"#), None);
    }

    #[test]
    fn compte_de_copilot_login() {
        let config = r#"// Fichier de Copilot CLI
{
  "banner": "never",
  "last_logged_in_user": { "host": "https://github.com", "login": "octocat" },
  "logged_in_users": [
    { "host": "https://github.com", "login": "autre" },
    { "host": "https://github.com", "login": "octocat" }
  ]
}"#;
        let auth = login_from_config(config).unwrap();
        assert_eq!(auth.login.as_deref(), Some("octocat"));
        // Déconnecté : le dernier compte n'est plus dans la liste.
        let logged_out = r#"{ "last_logged_in_user": { "login": "octocat" }, "logged_in_users": [] }"#;
        assert_eq!(login_from_config(logged_out), None);
        // Jeton rangé dans le fichier faute de trousseau.
        let file_token = r#"{ "copilot_tokens": { "https://github.com:moi": "…" } }"#;
        assert_eq!(login_from_config(file_token).unwrap().login, None);
        assert_eq!(login_from_config(r#"{ "theme": "dark" }"#), None);
        assert_eq!(login_from_config("pas du json"), None);
    }

    #[test]
    fn session_de_github_cli() {
        let hosts = "github.example.com:\n    user: pro\ngithub.com:\n    git_protocol: https\n    users:\n        moi:\n    user: moi\n";
        let auth = login_from_gh_hosts(hosts).unwrap();
        assert_eq!(
            (auth.source, auth.login.as_deref()),
            (CopilotAuthSource::Gh, Some("moi"))
        );
        assert_eq!(login_from_gh_hosts("github.example.com:\n    user: pro\n"), None);
    }

    #[test]
    fn demande_envoyee() {
        let text = prompt_text(&Prompt::new("Sois bref.", "<diff>\n+a\n</diff>"));
        assert!(text.starts_with("<instructions>\nSois bref."));
        assert!(text.ends_with("<diff>\n+a\n</diff>\n"));
        // Un seul message : même texte que la forme courte.
        let request = Request::from(&Prompt::new("Sois bref.", "<diff>\n+a\n</diff>"));
        assert_eq!(request_text(&request).unwrap(), text);
        // Conversation : les tours précédents entre balises.
        let mut request = request;
        request.messages.push(Message::assistant("feat: a"));
        request.messages.push(Message::user("Plus court"));
        let text = request_text(&request).unwrap();
        assert!(text.contains("<conversation>\n<user>\n<diff>"));
        assert!(text.contains("<assistant>\nfeat: a\n</assistant>"));
        assert!(text.ends_with("</conversation>\n\nPlus court\n"));
        request.tools.push(Tool {
            name: "x".into(),
            description: String::new(),
            input_schema: serde_json::json!({}),
        });
        assert_eq!(request_text(&request).unwrap_err().code, ErrorCode::InvalidInput);
    }
}
