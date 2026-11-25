//! Pilote ACP (Agent Client Protocol, JSON-RPC 2.0 en NDJSON sur stdio) : GitHub Copilot CLI
//! lancé en `copilot --acp --stdio`. Le client ne propose ni fichiers ni terminaux (l'agent
//! travaille lui-même dans son dossier) ; il relaie les mises à jour de la session, les
//! demandes d'autorisation et la fin de chaque tour en [`AgentEvent`].
//!
//! Reprise : `session/resume` si l'agent la propose, sinon `session/load` (l'historique
//! rejoué n'est pas relayé : l'application l'a déjà), sinon une nouvelle session.

use std::collections::HashMap;

use serde_json::{Value, json};
use tokio::io::{AsyncBufRead, AsyncBufReadExt, AsyncWrite};
use tokio::sync::mpsc;

use crate::event::{
    AgentErrorCode, AgentEvent, FileDiff, PermissionKind, PermissionOption, PlanEntry, PlanStatus, ToolCall, ToolKind,
    ToolStatus, clip,
};
use crate::session::{Command, Emit, Setup, send_line};

/// Version du protocole parlée.
const PROTOCOL_VERSION: u64 = 1;
/// Sortie d'un outil gardée au plus (caractères).
const OUTPUT_MAX: usize = 4_000;

enum Pending {
    Initialize,
    /// Ouverture ou reprise : `resumed` porte l'identifiant repris.
    Session {
        resumed: Option<String>,
    },
    Prompt,
}

struct State {
    next_id: u64,
    pending: HashMap<u64, Pending>,
    session: Option<String>,
    /// Demandes envoyées avant l'ouverture de la session.
    queued: Vec<String>,
    /// Autorisations en attente : identifiant donné à l'application → identifiant JSON-RPC.
    permissions: HashMap<String, Value>,
    /// Historique rejoué par `session/load` : pas relayé.
    replaying: bool,
    can_resume: bool,
    can_load: bool,
    /// Titres des appels d'outils (titre d'une autorisation qui ne cite que l'identifiant).
    titles: HashMap<String, String>,
}

pub(crate) async fn run<R, W>(
    reader: R,
    mut writer: W,
    mut commands: mpsc::UnboundedReceiver<Command>,
    emit: Emit,
    setup: Setup,
) where
    R: AsyncBufRead + Unpin,
    W: AsyncWrite + Unpin,
{
    let mut lines = reader.lines();
    let mut st = State {
        next_id: 1,
        pending: HashMap::new(),
        session: None,
        queued: Vec::new(),
        permissions: HashMap::new(),
        replaying: false,
        can_resume: false,
        can_load: false,
        titles: HashMap::new(),
    };
    let init = json!({
        "protocolVersion": PROTOCOL_VERSION,
        "clientCapabilities": { "fs": { "readTextFile": false, "writeTextFile": false }, "terminal": false },
        "clientInfo": { "name": setup.client_name, "version": setup.client_version },
    });
    if request(&mut writer, &mut st, "initialize", init, Pending::Initialize)
        .await
        .is_err()
    {
        return;
    }
    loop {
        tokio::select! {
            line = lines.next_line() => {
                let Ok(Some(line)) = line else { return };
                let Ok(message) = serde_json::from_str::<Value>(line.trim()) else {
                    if !line.trim().is_empty() {
                        emit(AgentEvent::Error { code: AgentErrorCode::Protocol, detail: Some(clip(&line, 300)) });
                    }
                    continue;
                };
                if handle(&mut writer, &mut st, &emit, &setup, message).await.is_err() {
                    return;
                }
            }
            command = commands.recv() => {
                let Some(command) = command else { return };
                if apply(&mut writer, &mut st, &emit, command).await.is_err() {
                    return;
                }
            }
        }
    }
}

async fn request<W: AsyncWrite + Unpin>(
    writer: &mut W,
    st: &mut State,
    method: &str,
    params: Value,
    pending: Pending,
) -> std::io::Result<()> {
    let id = st.next_id;
    st.next_id += 1;
    st.pending.insert(id, pending);
    send_line(
        writer,
        &json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }),
    )
    .await
}

async fn open_session<W: AsyncWrite + Unpin>(writer: &mut W, st: &mut State, setup: &Setup) -> std::io::Result<()> {
    let cwd = setup.cwd.to_string_lossy().into_owned();
    match &setup.resume {
        Some(id) if st.can_resume => {
            let params = json!({ "sessionId": id, "cwd": cwd, "mcpServers": [] });
            request(
                writer,
                st,
                "session/resume",
                params,
                Pending::Session {
                    resumed: Some(id.clone()),
                },
            )
            .await
        }
        Some(id) if st.can_load => {
            st.replaying = true;
            let params = json!({ "sessionId": id, "cwd": cwd, "mcpServers": [] });
            request(
                writer,
                st,
                "session/load",
                params,
                Pending::Session {
                    resumed: Some(id.clone()),
                },
            )
            .await
        }
        _ => {
            let params = json!({ "cwd": cwd, "mcpServers": [] });
            request(writer, st, "session/new", params, Pending::Session { resumed: None }).await
        }
    }
}

async fn prompt<W: AsyncWrite + Unpin>(
    writer: &mut W,
    st: &mut State,
    session: &str,
    text: &str,
) -> std::io::Result<()> {
    let params = json!({ "sessionId": session, "prompt": [{ "type": "text", "text": text }] });
    request(writer, st, "session/prompt", params, Pending::Prompt).await
}

/// Message de l'agent : réponse à une requête, notification ou requête.
async fn handle<W: AsyncWrite + Unpin>(
    writer: &mut W,
    st: &mut State,
    emit: &Emit,
    setup: &Setup,
    message: Value,
) -> std::io::Result<()> {
    let method = message["method"].as_str();
    let id = message.get("id").filter(|v| !v.is_null()).cloned();
    match (method, id) {
        // Réponse à l'une de nos requêtes.
        (None, Some(id)) => {
            let Some(pending) = id.as_u64().and_then(|n| st.pending.remove(&n)) else {
                return Ok(());
            };
            let error = message.get("error").filter(|e| !e.is_null());
            match pending {
                Pending::Initialize => {
                    if let Some(error) = error {
                        emit(agent_error(error));
                        return Err(std::io::ErrorKind::Other.into());
                    }
                    let caps = &message["result"]["agentCapabilities"];
                    st.can_load = caps["loadSession"].as_bool().unwrap_or(false);
                    st.can_resume = !caps["sessionCapabilities"]["resume"].is_null();
                    open_session(writer, st, setup).await?;
                }
                Pending::Session { resumed } => {
                    st.replaying = false;
                    if let Some(error) = error {
                        // Reprise refusée (session inconnue de l'agent) : une nouvelle session.
                        if resumed.is_some() {
                            let fresh = Setup {
                                resume: None,
                                ..setup.clone()
                            };
                            return open_session(writer, st, &fresh).await;
                        }
                        emit(agent_error(error));
                        return Err(std::io::ErrorKind::Other.into());
                    }
                    let session = message["result"]["sessionId"]
                        .as_str()
                        .map(str::to_string)
                        .or(resumed.clone())
                        .unwrap_or_default();
                    st.session = Some(session.clone());
                    emit(AgentEvent::Ready {
                        session_id: session.clone(),
                        resumed: resumed.is_some(),
                    });
                    for text in std::mem::take(&mut st.queued) {
                        prompt(writer, st, &session, &text).await?;
                    }
                }
                Pending::Prompt => {
                    if let Some(error) = error {
                        emit(agent_error(error));
                        emit(AgentEvent::TurnEnded {
                            stop_reason: "error".into(),
                            cost_usd: None,
                        });
                    } else {
                        let reason = message["result"]["stopReason"].as_str().unwrap_or("end_turn");
                        emit(AgentEvent::TurnEnded {
                            stop_reason: reason.into(),
                            cost_usd: None,
                        });
                    }
                }
            }
        }
        (Some("session/update"), None) => {
            if !st.replaying {
                update(st, emit, &message["params"]["update"]);
            }
        }
        (Some("session/request_permission"), Some(id)) => {
            let params = &message["params"];
            let call = &params["toolCall"];
            let tool = tool_of(call, false);
            let request_id = match &id {
                Value::String(s) => s.clone(),
                other => other.to_string(),
            };
            let title = tool
                .title
                .clone()
                .or_else(|| st.titles.get(&tool.id).cloned())
                .unwrap_or_else(|| "Permission".into());
            let options = params["options"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|o| {
                    Some(PermissionOption {
                        id: o["optionId"].as_str()?.to_string(),
                        kind: permission_kind(o["kind"].as_str()?)?,
                        name: o["name"].as_str().unwrap_or_default().to_string(),
                    })
                })
                .collect();
            st.permissions.insert(request_id.clone(), id);
            emit(AgentEvent::Permission {
                request_id,
                tool_call_id: (!tool.id.is_empty()).then_some(tool.id),
                title,
                detail: tool.detail,
                diffs: tool.diffs.unwrap_or_default(),
                options,
            });
        }
        // Requête que ce client ne propose pas (fichiers, terminaux…).
        (Some(_), Some(id)) => {
            send_line(
                writer,
                &json!({ "jsonrpc": "2.0", "id": id, "error": { "code": -32601, "message": "Method not found" } }),
            )
            .await?;
        }
        _ => {}
    }
    Ok(())
}

/// Commande de l'application.
async fn apply<W: AsyncWrite + Unpin>(
    writer: &mut W,
    st: &mut State,
    emit: &Emit,
    command: Command,
) -> std::io::Result<()> {
    match command {
        Command::Prompt(text) => match st.session.clone() {
            Some(session) => prompt(writer, st, &session, &text).await?,
            None => st.queued.push(text),
        },
        Command::Respond { request_id, option_id } => {
            if let Some(id) = st.permissions.remove(&request_id) {
                let result = json!({ "outcome": { "outcome": "selected", "optionId": option_id } });
                send_line(writer, &json!({ "jsonrpc": "2.0", "id": id, "result": result })).await?;
            }
        }
        Command::Cancel => {
            if let Some(session) = st.session.clone() {
                send_line(
                    writer,
                    &json!({ "jsonrpc": "2.0", "method": "session/cancel", "params": { "sessionId": session } }),
                )
                .await?;
            }
            // Autorisations en attente : refusées par l'annulation (le protocole l'exige).
            for (request_id, id) in std::mem::take(&mut st.permissions) {
                let result = json!({ "outcome": { "outcome": "cancelled" } });
                send_line(writer, &json!({ "jsonrpc": "2.0", "id": id, "result": result })).await?;
                emit(AgentEvent::PermissionCancelled { request_id });
            }
        }
    }
    Ok(())
}

/// Mise à jour d'une session (`session/update`).
fn update(st: &mut State, emit: &Emit, u: &Value) {
    match u["sessionUpdate"].as_str() {
        Some("agent_message_chunk") => {
            if let Some(text) = u["content"]["text"].as_str() {
                emit(AgentEvent::Message { text: text.into() });
            }
        }
        Some("agent_thought_chunk") => {
            if let Some(text) = u["content"]["text"].as_str() {
                emit(AgentEvent::Thought { text: text.into() });
            }
        }
        Some(kind @ ("tool_call" | "tool_call_update")) => {
            let tool = tool_of(u, kind == "tool_call");
            if let Some(title) = &tool.title {
                st.titles.insert(tool.id.clone(), title.clone());
            }
            if !tool.id.is_empty() {
                emit(AgentEvent::Tool(tool));
            }
        }
        Some("plan") => {
            let entries = u["entries"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|e| {
                    Some(PlanEntry {
                        content: e["content"].as_str()?.to_string(),
                        status: match e["status"].as_str() {
                            Some("in_progress") => PlanStatus::InProgress,
                            Some("completed") => PlanStatus::Completed,
                            _ => PlanStatus::Pending,
                        },
                    })
                })
                .collect();
            emit(AgentEvent::Plan { entries });
        }
        _ => {}
    }
}

/// Appel d'outil ACP (`tool_call` complet, ou mise à jour partielle).
fn tool_of(u: &Value, full: bool) -> ToolCall {
    let content = u["content"].as_array();
    let diffs = content.map(|items| {
        items
            .iter()
            .filter(|c| c["type"] == "diff")
            .filter_map(|c| {
                Some(FileDiff {
                    path: c["path"].as_str()?.to_string(),
                    old_text: c["oldText"].as_str().map(str::to_string),
                    new_text: c["newText"].as_str().unwrap_or_default().to_string(),
                })
            })
            .collect::<Vec<_>>()
    });
    let output = content
        .map(|items| {
            items
                .iter()
                .filter(|c| c["type"] == "content")
                .filter_map(|c| c["content"]["text"].as_str())
                .collect::<Vec<_>>()
                .join("\n")
        })
        .filter(|text| !text.is_empty())
        .or_else(|| u["rawOutput"].as_str().map(str::to_string))
        .map(|text| clip(&text, OUTPUT_MAX));
    let location = u["locations"][0]["path"].as_str().map(str::to_string);
    ToolCall {
        id: u["toolCallId"].as_str().unwrap_or_default().to_string(),
        title: u["title"].as_str().map(str::to_string),
        kind: u["kind"].as_str().map(tool_kind).or(full.then_some(ToolKind::Other)),
        status: u["status"]
            .as_str()
            .and_then(tool_status)
            .or(full.then_some(ToolStatus::Pending)),
        detail: detail_of(&u["rawInput"]).or(location),
        diffs: diffs.filter(|d| !d.is_empty()),
        output,
    }
}

/// Ce que vise un outil d'après ses paramètres : commande, fichier, adresse, motif.
pub(crate) fn detail_of(input: &Value) -> Option<String> {
    match input {
        Value::String(s) if !s.is_empty() => Some(s.clone()),
        Value::Object(map) => {
            if let Some(command) = map.get("command") {
                return match command {
                    Value::String(s) => Some(s.clone()),
                    Value::Array(parts) => Some(parts.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(" ")),
                    _ => None,
                };
            }
            [
                "path",
                "file_path",
                "filePath",
                "notebook_path",
                "url",
                "pattern",
                "query",
            ]
            .iter()
            .find_map(|key| map.get(*key).and_then(Value::as_str).map(str::to_string))
        }
        _ => None,
    }
}

fn tool_kind(kind: &str) -> ToolKind {
    match kind {
        "read" => ToolKind::Read,
        "edit" => ToolKind::Edit,
        "delete" => ToolKind::Delete,
        "move" => ToolKind::Move,
        "search" => ToolKind::Search,
        "execute" => ToolKind::Execute,
        "think" => ToolKind::Think,
        "fetch" => ToolKind::Fetch,
        _ => ToolKind::Other,
    }
}

fn tool_status(status: &str) -> Option<ToolStatus> {
    Some(match status {
        "pending" => ToolStatus::Pending,
        "in_progress" => ToolStatus::InProgress,
        "completed" => ToolStatus::Completed,
        "failed" => ToolStatus::Failed,
        _ => return None,
    })
}

fn permission_kind(kind: &str) -> Option<PermissionKind> {
    Some(match kind {
        "allow_once" => PermissionKind::AllowOnce,
        "allow_always" => PermissionKind::AllowAlways,
        "reject_once" => PermissionKind::RejectOnce,
        "reject_always" => PermissionKind::RejectAlways,
        _ => return None,
    })
}

/// Erreur JSON-RPC de l'agent : connexion à faire, ou son message.
fn agent_error(error: &Value) -> AgentEvent {
    let message = error["message"].as_str().unwrap_or_default().to_string();
    let auth = error["code"].as_i64() == Some(-32000) || message.to_ascii_lowercase().contains("auth");
    AgentEvent::Error {
        code: if auth {
            AgentErrorCode::AuthRequired
        } else {
            AgentErrorCode::Agent
        },
        detail: (!message.is_empty()).then_some(message),
    }
}
