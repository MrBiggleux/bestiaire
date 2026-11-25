//! Agent lancé : processus de la CLI, pilote du protocole (ACP pour Copilot CLI, flux JSON pour
//! Claude Code), commandes de l'application et événements relayés.

use std::collections::VecDeque;
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::{Arc, Mutex};

use serde_json::Value;
use tokio::io::{AsyncWrite, AsyncWriteExt, BufReader};
use tokio::process::Command as Process;
use tokio::sync::{mpsc, oneshot};

use crate::detect::{AgentKind, program, search_path};
use crate::event::{AgentErrorCode, AgentEvent};
use crate::{acp, claude};

/// Fonction qui reçoit les événements de l'agent (appelée depuis une tâche tokio).
pub(crate) type Emit = Arc<dyn Fn(AgentEvent) + Send + Sync>;

/// Commandes de l'application vers le pilote.
#[derive(Debug)]
pub(crate) enum Command {
    Prompt(String),
    Respond { request_id: String, option_id: String },
    Cancel,
}

/// Réglages d'une session pour le pilote.
#[derive(Debug, Clone)]
pub(crate) struct Setup {
    pub cwd: PathBuf,
    pub resume: Option<String>,
    pub client_name: String,
    pub client_version: String,
}

/// Lancement d'un agent.
#[derive(Debug, Clone)]
pub struct StartOptions {
    pub kind: AgentKind,
    /// Dossier où l'agent travaille (un worktree, de préférence).
    pub cwd: PathBuf,
    /// Session de l'agent à reprendre (`sessionId` d'un [`AgentEvent::Ready`] précédent).
    pub resume: Option<String>,
    /// Application qui pilote l'agent (`clientInfo` d'ACP).
    pub client_name: String,
    pub client_version: String,
}

/// Agent en cours ; le fermer (ou le lâcher) arrête son processus.
pub struct AgentSession {
    commands: mpsc::UnboundedSender<Command>,
    stop: Option<oneshot::Sender<()>>,
}

impl AgentSession {
    /// Envoie une demande (un tour) ; mise en attente si la session s'ouvre encore.
    pub fn prompt(&self, text: impl Into<String>) {
        let _ = self.commands.send(Command::Prompt(text.into()));
    }

    /// Répond à une autorisation ([`AgentEvent::Permission`]) par l'un de ses choix.
    pub fn respond(&self, request_id: impl Into<String>, option_id: impl Into<String>) {
        let _ = self.commands.send(Command::Respond {
            request_id: request_id.into(),
            option_id: option_id.into(),
        });
    }

    /// Interrompt le tour en cours (les autorisations en attente sont refusées).
    pub fn cancel(&self) {
        let _ = self.commands.send(Command::Cancel);
    }

    /// Arrête l'agent (son processus est tué).
    pub fn close(mut self) {
        if let Some(stop) = self.stop.take() {
            let _ = stop.send(());
        }
    }

    /// Session dont les commandes vont au canal `commands` (tests des pilotes).
    #[cfg(test)]
    pub(crate) fn detached(commands: mpsc::UnboundedSender<Command>) -> Self {
        Self { commands, stop: None }
    }
}

impl Drop for AgentSession {
    fn drop(&mut self) {
        if let Some(stop) = self.stop.take() {
            let _ = stop.send(());
        }
    }
}

/// Lignes de la sortie d'erreur gardées (message d'un arrêt inattendu).
const STDERR_LINES: usize = 30;

/// Lance l'agent `options.kind` dans `options.cwd` ; `emit` reçoit ses événements. À appeler
/// depuis un runtime tokio. Erreur : CLI introuvable ou processus impossible à lancer.
pub fn start(
    options: StartOptions,
    emit: impl Fn(AgentEvent) + Send + Sync + 'static,
) -> Result<AgentSession, (AgentErrorCode, Option<String>)> {
    let program = program(options.kind).ok_or((AgentErrorCode::NotInstalled, None))?;
    let mut cmd = Process::new(&program);
    match options.kind {
        AgentKind::Copilot => {
            cmd.args(["--acp", "--stdio"]);
        }
        AgentKind::Claude => {
            cmd.args([
                "--output-format",
                "stream-json",
                "--verbose",
                "--input-format",
                "stream-json",
                "--permission-prompt-tool",
                "stdio",
            ]);
            if let Some(id) = &options.resume {
                // Forme `=` : un identifiant qui commencerait par `-` n'est pas lu comme option.
                cmd.arg(format!("--resume={id}"));
            }
        }
    }
    if let Ok(path) = std::env::join_paths(search_path()) {
        cmd.env("PATH", path);
    }
    // Lancé depuis une session de Claude Code : pas pris pour un agent imbriqué.
    cmd.env_remove("CLAUDECODE");
    cmd.current_dir(&options.cwd)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    #[cfg(windows)]
    {
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    let mut child = cmd
        .spawn()
        .map_err(|e| (AgentErrorCode::SpawnFailed, Some(e.to_string())))?;
    let (Some(stdin), Some(stdout), Some(stderr)) = (child.stdin.take(), child.stdout.take(), child.stderr.take())
    else {
        return Err((AgentErrorCode::SpawnFailed, None));
    };

    let emit: Emit = Arc::new(emit);
    let tail = Arc::new(Mutex::new(VecDeque::<String>::new()));
    {
        let tail = tail.clone();
        tokio::spawn(async move {
            use tokio::io::AsyncBufReadExt;
            let mut lines = BufReader::new(stderr).lines();
            while let Ok(Some(line)) = lines.next_line().await {
                let mut tail = tail.lock().unwrap_or_else(|e| e.into_inner());
                if tail.len() == STDERR_LINES {
                    tail.pop_front();
                }
                tail.push_back(line);
            }
        });
    }

    let (commands, receiver) = mpsc::unbounded_channel();
    let (stop, stopped) = oneshot::channel::<()>();
    let setup = Setup {
        cwd: options.cwd.clone(),
        resume: options.resume.clone(),
        client_name: options.client_name.clone(),
        client_version: options.client_version.clone(),
    };
    let kind = options.kind;
    tokio::spawn(async move {
        let reader = BufReader::new(stdout);
        let driver = async {
            match kind {
                AgentKind::Copilot => acp::run(reader, stdin, receiver, emit.clone(), setup).await,
                AgentKind::Claude => claude::run(reader, stdin, receiver, emit.clone(), setup).await,
            }
        };
        let killed = tokio::select! {
            () = driver => false,
            _ = stopped => true,
        };
        if killed {
            let _ = child.kill().await;
            emit(AgentEvent::Exited { code: None });
            return;
        }
        let status = child.wait().await.ok();
        let code = status.and_then(|s| s.code());
        if status.is_some_and(|s| !s.success()) {
            let tail = tail.lock().unwrap_or_else(|e| e.into_inner());
            let detail = tail.iter().cloned().collect::<Vec<_>>().join("\n");
            emit(AgentEvent::Error {
                code: AgentErrorCode::Exited,
                detail: (!detail.is_empty()).then_some(detail),
            });
        }
        emit(AgentEvent::Exited { code });
    });
    Ok(AgentSession {
        commands,
        stop: Some(stop),
    })
}

/// Écrit un message JSON sur une ligne.
pub(crate) async fn send_line<W: AsyncWrite + Unpin>(writer: &mut W, message: &Value) -> std::io::Result<()> {
    let mut line = serde_json::to_vec(message)?;
    line.push(b'\n');
    writer.write_all(&line).await?;
    writer.flush().await
}
