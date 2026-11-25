//! Pilote Claude Code : `claude --input-format stream-json --output-format stream-json
//! --verbose --permission-prompt-tool stdio`, comme les Agent SDK. Une demande par ligne sur
//! stdin (stdin reste ouvert entre les tours), messages JSON sur stdout ; chaque autorisation
//! arrive en `control_request` `can_use_tool` et attend notre `control_response`.

use std::collections::HashMap;

use serde_json::{Value, json};
use tokio::io::{AsyncBufRead, AsyncBufReadExt, AsyncWrite};
use tokio::sync::mpsc;

use crate::acp::detail_of;
use crate::event::{
    AgentErrorCode, AgentEvent, FileDiff, PermissionKind, PermissionOption, PlanEntry, PlanStatus, ToolCall, ToolKind,
    ToolStatus, clip,
};
use crate::session::{Command, Emit, Setup, send_line};

const OUTPUT_MAX: usize = 4_000;

/// Options d'une autorisation (libellés traduits par l'application d'après `kind`).
const ALLOW_ONCE: &str = "allow_once";
const ALLOW_SESSION: &str = "allow_always";
const REJECT: &str = "reject_once";

/// Autorisation en attente : paramètres de l'outil et règles proposées pour la session.
struct Ask {
    input: Value,
    suggestions: Value,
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
    let mut asks: HashMap<String, Ask> = HashMap::new();
    let mut counter = 0u64;
    let mut ready = false;
    // Plusieurs messages de texte dans un tour : séparés par un paragraphe.
    let mut wrote_text = false;
    let resumed = setup.resume.is_some();
    let init = json!({
        "type": "control_request",
        "request_id": "init",
        "request": { "subtype": "initialize", "hooks": null },
    });
    if send_line(&mut writer, &init).await.is_err() {
        return;
    }
    loop {
        tokio::select! {
            line = lines.next_line() => {
                let Ok(Some(line)) = line else { return };
                let Ok(message) = serde_json::from_str::<Value>(line.trim()) else { continue };
                match message["type"].as_str() {
                    Some("system") if message["subtype"] == "init" => {
                        if !ready {
                            ready = true;
                            let session_id = message["session_id"].as_str().unwrap_or_default().to_string();
                            emit(AgentEvent::Ready { session_id, resumed });
                        }
                    }
                    Some("assistant") => {
                        for block in message["message"]["content"].as_array().into_iter().flatten() {
                            match block["type"].as_str() {
                                Some("text") => {
                                    let text = block["text"].as_str().unwrap_or_default();
                                    if text.is_empty() {
                                        continue;
                                    }
                                    let text = if wrote_text { format!("\n\n{text}") } else { text.to_string() };
                                    wrote_text = true;
                                    emit(AgentEvent::Message { text });
                                }
                                Some("thinking") => {
                                    if let Some(text) = block["thinking"].as_str().filter(|t| !t.is_empty()) {
                                        emit(AgentEvent::Thought { text: text.into() });
                                    }
                                }
                                Some("tool_use") => {
                                    let name = block["name"].as_str().unwrap_or_default();
                                    let input = &block["input"];
                                    if name == "TodoWrite" {
                                        emit(AgentEvent::Plan { entries: todos(input) });
                                        continue;
                                    }
                                    let mut tool = tool_of(name, input);
                                    tool.id = block["id"].as_str().unwrap_or_default().to_string();
                                    tool.status = Some(ToolStatus::InProgress);
                                    emit(AgentEvent::Tool(tool));
                                }
                                _ => {}
                            }
                        }
                    }
                    Some("user") => {
                        for block in message["message"]["content"].as_array().into_iter().flatten() {
                            if block["type"] != "tool_result" {
                                continue;
                            }
                            let failed = block["is_error"].as_bool().unwrap_or(false);
                            emit(AgentEvent::Tool(ToolCall {
                                id: block["tool_use_id"].as_str().unwrap_or_default().to_string(),
                                status: Some(if failed { ToolStatus::Failed } else { ToolStatus::Completed }),
                                output: result_text(&block["content"]).map(|t| clip(&t, OUTPUT_MAX)),
                                ..ToolCall::default()
                            }));
                        }
                    }
                    Some("result") => {
                        wrote_text = false;
                        let error = message["is_error"].as_bool().unwrap_or(false);
                        if error {
                            let detail = message["result"].as_str().map(str::to_string).or_else(|| {
                                message["errors"].as_array().map(|e| {
                                    e.iter().filter_map(Value::as_str).collect::<Vec<_>>().join("\n")
                                })
                            });
                            emit(AgentEvent::Error { code: AgentErrorCode::Agent, detail });
                        }
                        let stop = if error {
                            "error".to_string()
                        } else {
                            message["stop_reason"].as_str().unwrap_or("end_turn").to_string()
                        };
                        emit(AgentEvent::TurnEnded { stop_reason: stop, cost_usd: message["total_cost_usd"].as_f64() });
                    }
                    Some("control_request") if message["request"]["subtype"] == "can_use_tool" => {
                        let request = &message["request"];
                        let request_id = message["request_id"].as_str().unwrap_or_default().to_string();
                        let name = request["tool_name"].as_str().unwrap_or_default();
                        let input = request["input"].clone();
                        let tool = tool_of(name, &input);
                        let suggestions = request["permission_suggestions"].clone();
                        let mut options = vec![PermissionOption {
                            id: ALLOW_ONCE.into(),
                            kind: PermissionKind::AllowOnce,
                            name: "Allow".into(),
                        }];
                        if suggestions.as_array().is_some_and(|s| !s.is_empty()) {
                            options.push(PermissionOption {
                                id: ALLOW_SESSION.into(),
                                kind: PermissionKind::AllowAlways,
                                name: "Allow for this session".into(),
                            });
                        }
                        options.push(PermissionOption { id: REJECT.into(), kind: PermissionKind::RejectOnce, name: "Deny".into() });
                        let title = request["title"]
                            .as_str()
                            .or(request["display_name"].as_str())
                            .unwrap_or(name)
                            .to_string();
                        asks.insert(request_id.clone(), Ask { input, suggestions });
                        emit(AgentEvent::Permission {
                            request_id,
                            tool_call_id: request["tool_use_id"].as_str().map(str::to_string),
                            title,
                            detail: tool.detail,
                            diffs: tool.diffs.unwrap_or_default(),
                            options,
                        });
                    }
                    Some("control_cancel_request") => {
                        let request_id = message["request_id"].as_str().unwrap_or_default().to_string();
                        if asks.remove(&request_id).is_some() {
                            emit(AgentEvent::PermissionCancelled { request_id });
                        }
                    }
                    // Autres demandes de contrôle (crochets, serveurs MCP du SDK) : non proposées.
                    Some("control_request") => {
                        let request_id = message["request_id"].as_str().unwrap_or_default();
                        let reply = json!({
                            "type": "control_response",
                            "response": { "subtype": "error", "request_id": request_id, "error": "Not supported" },
                        });
                        if send_line(&mut writer, &reply).await.is_err() {
                            return;
                        }
                    }
                    _ => {}
                }
            }
            command = commands.recv() => {
                let Some(command) = command else { return };
                let sent = match command {
                    Command::Prompt(text) => {
                        let message = json!({
                            "type": "user",
                            "message": { "role": "user", "content": text },
                            "parent_tool_use_id": null,
                            "session_id": "default",
                        });
                        send_line(&mut writer, &message).await
                    }
                    Command::Respond { request_id, option_id } => {
                        let Some(ask) = asks.remove(&request_id) else { continue };
                        let response = match option_id.as_str() {
                            ALLOW_ONCE => json!({ "behavior": "allow", "updatedInput": ask.input }),
                            ALLOW_SESSION => json!({
                                "behavior": "allow",
                                "updatedInput": ask.input,
                                "updatedPermissions": ask.suggestions,
                            }),
                            _ => json!({ "behavior": "deny", "message": "The user denied this action." }),
                        };
                        let reply = json!({
                            "type": "control_response",
                            "response": { "subtype": "success", "request_id": request_id, "response": response },
                        });
                        send_line(&mut writer, &reply).await
                    }
                    Command::Cancel => {
                        counter += 1;
                        // Autorisations en attente : refusées avec l'interruption.
                        for (request_id, _) in asks.drain() {
                            let reply = json!({
                                "type": "control_response",
                                "response": {
                                    "subtype": "success",
                                    "request_id": request_id,
                                    "response": { "behavior": "deny", "message": "Interrupted by the user.", "interrupt": true },
                                },
                            });
                            if send_line(&mut writer, &reply).await.is_err() {
                                return;
                            }
                            emit(AgentEvent::PermissionCancelled { request_id });
                        }
                        let interrupt = json!({
                            "type": "control_request",
                            "request_id": format!("interrupt_{counter}"),
                            "request": { "subtype": "interrupt" },
                        });
                        send_line(&mut writer, &interrupt).await
                    }
                };
                if sent.is_err() {
                    return;
                }
            }
        }
    }
}

/// Appel d'outil de Claude Code d'après son nom et ses paramètres : sorte, cible, diffs.
fn tool_of(name: &str, input: &Value) -> ToolCall {
    let path = input["file_path"]
        .as_str()
        .or(input["notebook_path"].as_str())
        .map(str::to_string);
    let (kind, diffs) = match name {
        "Bash" | "BashOutput" | "KillShell" | "PowerShell" => (ToolKind::Execute, None),
        "Read" | "NotebookRead" | "LS" => (ToolKind::Read, None),
        "Write" => (
            ToolKind::Edit,
            path.clone().map(|path| {
                vec![FileDiff {
                    path,
                    old_text: None,
                    new_text: input["content"].as_str().unwrap_or_default().into(),
                }]
            }),
        ),
        "Edit" => (
            ToolKind::Edit,
            path.clone().map(|path| {
                vec![FileDiff {
                    path,
                    old_text: input["old_string"].as_str().map(str::to_string),
                    new_text: input["new_string"].as_str().unwrap_or_default().into(),
                }]
            }),
        ),
        "MultiEdit" => (
            ToolKind::Edit,
            path.clone().map(|path| {
                input["edits"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|e| FileDiff {
                        path: path.clone(),
                        old_text: e["old_string"].as_str().map(str::to_string),
                        new_text: e["new_string"].as_str().unwrap_or_default().into(),
                    })
                    .collect()
            }),
        ),
        "NotebookEdit" => (ToolKind::Edit, None),
        "Glob" | "Grep" => (ToolKind::Search, None),
        "WebFetch" | "WebSearch" => (ToolKind::Fetch, None),
        _ => (ToolKind::Other, None),
    };
    ToolCall {
        id: String::new(),
        title: Some(name.to_string()),
        kind: Some(kind),
        status: None,
        detail: detail_of(input).or_else(|| input["description"].as_str().map(str::to_string)),
        diffs,
        output: None,
    }
}

/// Liste de tâches de Claude Code (`TodoWrite`) en plan.
fn todos(input: &Value) -> Vec<PlanEntry> {
    input["todos"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|t| {
            Some(PlanEntry {
                content: t["content"].as_str()?.to_string(),
                status: match t["status"].as_str() {
                    Some("in_progress") => PlanStatus::InProgress,
                    Some("completed") => PlanStatus::Completed,
                    _ => PlanStatus::Pending,
                },
            })
        })
        .collect()
}

/// Texte d'un résultat d'outil : chaîne, ou blocs de texte.
fn result_text(content: &Value) -> Option<String> {
    match content {
        Value::String(s) => Some(s.clone()),
        Value::Array(blocks) => {
            let text = blocks
                .iter()
                .filter_map(|b| b["text"].as_str())
                .collect::<Vec<_>>()
                .join("\n");
            (!text.is_empty()).then_some(text)
        }
        _ => None,
    }
}
