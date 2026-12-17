//! Un terminal : un programme lancé dans un pseudo-terminal, sa sortie remise à l'application
//! au fil de l'eau, son entrée et sa taille réglées par elle.
//!
//! Deux fils par terminal : la **lecture** (sortie du programme → [`Event::Output`], réponse à
//! l'invite attendue) et l'**attente** de la fin du programme. À sa fin, la lecture a un court
//! délai pour vider ce qui reste ; sinon (ConPTY ne ferme sa sortie qu'à la fermeture de la
//! console, un programme lancé en arrière-plan garde le pty ouvert sous Unix) le
//! pseudo-terminal est fermé, ce qui la termine. [`Event::Exit`] arrive toujours en dernier,
//! une seule fois.

use std::ffi::{OsStr, OsString};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use portable_pty::{ChildKiller, CommandBuilder, MasterPty, PtySize};
use serde::{Deserialize, Serialize};

use crate::prompt::{Prompt, PromptWatch};
use crate::{Error, ErrorCode, Result};

/// Taille du terminal, en caractères.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Size {
    pub rows: u16,
    pub cols: u16,
}

impl Size {
    pub fn new(rows: u16, cols: u16) -> Self {
        // Jamais nulle : certains programmes divisent par la largeur.
        Self {
            rows: rows.max(1),
            cols: cols.max(1),
        }
    }

    fn pty(self) -> PtySize {
        PtySize {
            rows: self.rows,
            cols: self.cols,
            pixel_width: 0,
            pixel_height: 0,
        }
    }
}

impl Default for Size {
    fn default() -> Self {
        Self::new(24, 80)
    }
}

/// Programme à lancer : chemin, arguments, dossier, variables d'environnement (héritées de
/// l'application, plus ou moins celles données ici) et invite éventuelle à laquelle répondre.
#[derive(Debug)]
pub struct Command {
    program: PathBuf,
    args: Vec<OsString>,
    cwd: Option<PathBuf>,
    env: Vec<(OsString, OsString)>,
    env_remove: Vec<OsString>,
    prompt: Option<Prompt>,
}

impl Command {
    pub fn new(program: impl Into<PathBuf>) -> Self {
        Self {
            program: program.into(),
            args: Vec::new(),
            cwd: None,
            env: Vec::new(),
            env_remove: Vec::new(),
            prompt: None,
        }
    }

    pub fn arg(mut self, arg: impl AsRef<OsStr>) -> Self {
        self.args.push(arg.as_ref().to_owned());
        self
    }

    pub fn args<I, S>(mut self, args: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        self.args.extend(args.into_iter().map(|a| a.as_ref().to_owned()));
        self
    }

    /// Dossier de départ (sinon : celui de l'application).
    pub fn cwd(mut self, dir: impl Into<PathBuf>) -> Self {
        self.cwd = Some(dir.into());
        self
    }

    /// Variable d'environnement du programme seulement (jamais de l'application) : c'est ici
    /// qu'un mot de passe peut passer (`PGPASSWORD`), invisible sur la ligne de commande.
    pub fn env(mut self, key: impl AsRef<OsStr>, value: impl AsRef<OsStr>) -> Self {
        self.env.push((key.as_ref().to_owned(), value.as_ref().to_owned()));
        self
    }

    /// Variable de l'application à ne pas transmettre au programme.
    pub fn env_remove(mut self, key: impl AsRef<OsStr>) -> Self {
        self.env_remove.push(key.as_ref().to_owned());
        self
    }

    /// Secret à écrire quand le programme affiche l'invite (voir [`Prompt`]).
    pub fn answer(mut self, prompt: Prompt) -> Self {
        self.prompt = Some(prompt);
        self
    }

    pub fn program(&self) -> &Path {
        &self.program
    }

    fn builder(&self) -> CommandBuilder {
        let mut cmd = CommandBuilder::new(&self.program);
        cmd.args(&self.args);
        if let Some(dir) = &self.cwd {
            cmd.cwd(dir);
        }
        // Un vrai terminal, en couleurs ; l'application peut les remplacer.
        cmd.env("TERM", "xterm-256color");
        cmd.env("COLORTERM", "truecolor");
        if let Some(lang) = crate::shells::utf8_locale() {
            cmd.env("LANG", lang);
        }
        for key in &self.env_remove {
            cmd.env_remove(key);
        }
        for (key, value) in &self.env {
            cmd.env(key, value);
        }
        cmd
    }
}

/// Fin du programme.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExitStatus {
    /// Code de sortie (0 : succès) ; absent si l'attente a échoué.
    pub code: Option<u32>,
    /// Signal qui l'a arrêté (Unix), s'il y en a un.
    pub signal: Option<String>,
}

/// Ce que le terminal remet à l'application, dans l'ordre.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    /// Octets écrits par le programme (UTF-8 à décoder par l'émulateur, qui garde les
    /// caractères coupés entre deux morceaux).
    Output(Vec<u8>),
    /// Invite reconnue et secret écrit (le secret lui-même n'est jamais remis).
    Answered,
    /// Programme terminé : toujours le dernier événement.
    Exit(ExitStatus),
}

type Sink = Box<dyn FnMut(Event) + Send>;

/// Terminal ouvert. Le fermer (ou le lâcher) arrête le programme.
pub struct Terminal {
    master: Arc<Mutex<Option<Box<dyn MasterPty + Send>>>>,
    writer: Arc<Mutex<Option<Box<dyn Write + Send>>>>,
    killer: Mutex<Box<dyn ChildKiller + Send + Sync>>,
    pid: Option<u32>,
}

impl std::fmt::Debug for Terminal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Terminal")
            .field("pid", &self.pid)
            .finish_non_exhaustive()
    }
}

/// Verrou même empoisonné : un fil qui a paniqué ne doit pas bloquer la fermeture.
fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Délai laissé à la lecture pour vider la sortie après la fin du programme.
const DRAIN: Duration = Duration::from_millis(300);

impl Terminal {
    /// Lance `command` dans un pseudo-terminal de taille `size` ; `sink` reçoit les
    /// événements depuis un autre fil (sortie, invite, fin).
    pub fn spawn(command: Command, size: Size, sink: impl FnMut(Event) + Send + 'static) -> Result<Self> {
        let program = command.program.display().to_string();
        let pair = portable_pty::native_pty_system()
            .openpty(size.pty())
            .map_err(|e| Error::new(ErrorCode::Pty).detail(e))?;
        let child = pair
            .slave
            .spawn_command(command.builder())
            .map_err(|e| Error::new(ErrorCode::Spawn).subject(&program).detail(e))?;
        // Le côté programme n'appartient plus qu'à lui : sa fermeture termine la lecture.
        drop(pair.slave);
        let reader = pair
            .master
            .try_clone_reader()
            .map_err(|e| Error::new(ErrorCode::Pty).detail(e))?;
        let writer = pair
            .master
            .take_writer()
            .map_err(|e| Error::new(ErrorCode::Pty).detail(e))?;
        let pid = child.process_id();
        let killer = child.clone_killer();
        let master = Arc::new(Mutex::new(Some(pair.master)));
        let writer = Arc::new(Mutex::new(Some(writer)));
        let sink: Arc<Mutex<Sink>> = Arc::new(Mutex::new(Box::new(sink)));

        let (done_tx, done_rx) = mpsc::channel::<()>();
        {
            let sink = sink.clone();
            let writer = writer.clone();
            let master = master.clone();
            let prompt = command.prompt;
            std::thread::Builder::new()
                .name("terminal-read".into())
                .spawn(move || {
                    read_loop(reader, &sink, &writer, &master, prompt);
                    let _ = done_tx.send(());
                })
                .map_err(|e| Error::new(ErrorCode::Pty).detail(e))?;
        }
        {
            let master = master.clone();
            let writer = writer.clone();
            let mut child = child;
            std::thread::Builder::new()
                .name("terminal-wait".into())
                .spawn(move || {
                    let status = match child.wait() {
                        Ok(s) => ExitStatus {
                            code: Some(s.exit_code()),
                            signal: s.signal().map(str::to_string),
                        },
                        Err(_) => ExitStatus {
                            code: None,
                            signal: None,
                        },
                    };
                    if done_rx.recv_timeout(DRAIN).is_err() {
                        // Sortie toujours ouverte : on ferme le pseudo-terminal.
                        lock(&writer).take();
                        lock(&master).take();
                        let _ = done_rx.recv_timeout(Duration::from_secs(2));
                    }
                    lock(&writer).take();
                    lock(&master).take();
                    (lock(&sink))(Event::Exit(status));
                })
                .map_err(|e| Error::new(ErrorCode::Pty).detail(e))?;
        }
        Ok(Self {
            master,
            writer,
            killer: Mutex::new(killer),
            pid,
        })
    }

    /// Identifiant du processus lancé.
    pub fn pid(&self) -> Option<u32> {
        self.pid
    }

    /// Écrit ce que l'utilisateur tape (ou colle).
    pub fn write(&self, bytes: &[u8]) -> Result<()> {
        let mut writer = lock(&self.writer);
        let writer = writer.as_mut().ok_or(ErrorCode::Closed)?;
        writer
            .write_all(bytes)
            .and_then(|()| writer.flush())
            .map_err(|e| Error::new(ErrorCode::Io).detail(e))
    }

    /// Nouvelle taille (fenêtre ou panneau redimensionné).
    pub fn resize(&self, size: Size) -> Result<()> {
        let master = lock(&self.master);
        let master = master.as_ref().ok_or(ErrorCode::Closed)?;
        master
            .resize(size.pty())
            .map_err(|e| Error::new(ErrorCode::Io).detail(e))
    }

    /// Arrête le programme ([`Event::Exit`] suit).
    pub fn kill(&self) {
        let _ = lock(&self.killer).kill();
    }
}

impl Drop for Terminal {
    fn drop(&mut self) {
        self.kill();
    }
}

type Master = Mutex<Option<Box<dyn MasterPty + Send>>>;

/// Écho du terminal coupé (le programme attend un secret) ? `None` : impossible à savoir
/// (Windows) ou pseudo-terminal fermé.
#[cfg(unix)]
fn echo_off(master: &Master) -> Option<bool> {
    let fd = lock(master).as_ref()?.as_raw_fd()?;
    let mut termios = std::mem::MaybeUninit::<libc::termios>::uninit();
    // SAFETY : `fd` appartient au pseudo-terminal, ouvert tant que `master` le garde ;
    // `tcgetattr` remplit entièrement `termios` quand il réussit.
    let termios = unsafe {
        if libc::tcgetattr(fd, termios.as_mut_ptr()) != 0 {
            return None;
        }
        termios.assume_init()
    };
    Some(termios.c_lflag & libc::ECHO == 0)
}

#[cfg(not(unix))]
fn echo_off(_master: &Master) -> Option<bool> {
    None
}

/// Attend que le programme coupe l'écho avant d'écrire le secret (il affiche parfois
/// l'invite juste avant) ; faux si l'écho reste actif : le secret s'afficherait, on ne
/// l'écrit pas (l'utilisateur le tapera).
fn ready_for_secret(master: &Master) -> bool {
    let end = Instant::now() + Duration::from_secs(1);
    loop {
        match echo_off(master) {
            Some(true) => return true,
            // Windows : pas d'état lisible, un court délai pour que l'invite soit prête.
            None => {
                std::thread::sleep(Duration::from_millis(100));
                return true;
            }
            Some(false) if Instant::now() >= end => return false,
            Some(false) => std::thread::sleep(Duration::from_millis(20)),
        }
    }
}

fn read_loop(
    mut reader: Box<dyn Read + Send>,
    sink: &Mutex<Sink>,
    writer: &Mutex<Option<Box<dyn Write + Send>>>,
    master: &Master,
    mut prompt: Option<Prompt>,
) {
    let started = Instant::now();
    let mut watch = prompt.as_ref().map(|p| PromptWatch::new(&p.pattern));
    let mut buf = vec![0u8; 16 * 1024];
    loop {
        let n = match reader.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => n,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            // EIO sous Linux quand le programme a fermé le pty : fin normale.
            Err(_) => break,
        };
        let chunk = &buf[..n];
        (lock(sink))(Event::Output(chunk.to_vec()));
        if let (Some(p), Some(w)) = (prompt.as_ref(), watch.as_mut()) {
            if started.elapsed() > p.within {
                prompt = None;
                watch = None;
            } else if w.feed(chunk) {
                let sent = ready_for_secret(master)
                    && lock(writer)
                        .as_mut()
                        .is_some_and(|out| out.write_all(&p.answer).and_then(|()| out.flush()).is_ok());
                // Une seule fois : le secret est effacé avec `prompt`.
                prompt = None;
                watch = None;
                if sent {
                    (lock(sink))(Event::Answered);
                }
            }
        }
    }
}
