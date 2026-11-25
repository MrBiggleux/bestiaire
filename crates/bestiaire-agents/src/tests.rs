//! Pilotes face à de faux agents en mémoire (Copilot CLI en ACP, Claude Code en flux JSON).

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, DuplexStream, Lines, ReadHalf, WriteHalf};
use tokio::sync::mpsc;

use crate::event::*;
use crate::session::{AgentSession, Setup};

/// Côté agent du faux processus : lignes reçues, lignes envoyées.
struct Fake {
    lines: Lines<BufReader<ReadHalf<DuplexStream>>>,
    out: WriteHalf<DuplexStream>,
}

impl Fake {
    async fn read(&mut self) -> Value {
        let line = tokio::time::timeout(Duration::from_secs(5), self.lines.next_line())
            .await
            .expect("message du client attendu")
            .unwrap()
            .unwrap();
        serde_json::from_str(&line).unwrap()
    }

    async fn send(&mut self, message: Value) {
        let mut line = serde_json::to_vec(&message).unwrap();
        line.push(b'\n');
        self.out.write_all(&line).await.unwrap();
    }
}

struct Run {
    session: AgentSession,
    events: mpsc::UnboundedReceiver<AgentEvent>,
    agent: Fake,
}

impl Run {
    async fn next(&mut self) -> AgentEvent {
        tokio::time::timeout(Duration::from_secs(5), self.events.recv())
            .await
            .expect("événement attendu")
            .unwrap()
    }
}

fn setup(resume: Option<&str>) -> Setup {
    Setup {
        cwd: PathBuf::from("/travail/app"),
        resume: resume.map(str::to_string),
        client_name: "Gitsune".into(),
        client_version: "0.6.0".into(),
    }
}

/// Pilote `kind` relié à un faux agent.
fn connect(copilot: bool, resume: Option<&str>) -> Run {
    let (client, agent) = tokio::io::duplex(1 << 16);
    let (client_read, client_write) = tokio::io::split(client);
    let (agent_read, agent_write) = tokio::io::split(agent);
    let (commands, receiver) = mpsc::unbounded_channel();
    let (tx, events) = mpsc::unbounded_channel();
    let emit: crate::session::Emit = Arc::new(move |event| {
        let _ = tx.send(event);
    });
    let setup = setup(resume);
    let reader = BufReader::new(client_read);
    if copilot {
        tokio::spawn(crate::acp::run(reader, client_write, receiver, emit, setup));
    } else {
        tokio::spawn(crate::claude::run(reader, client_write, receiver, emit, setup));
    }
    Run {
        session: AgentSession::detached(commands),
        events,
        agent: Fake {
            lines: BufReader::new(agent_read).lines(),
            out: agent_write,
        },
    }
}

#[tokio::test]
async fn copilot_by_acp_full_turn_with_permission() {
    let mut run = connect(true, None);
    // Demande envoyée avant l'ouverture : gardée jusqu'à la session.
    run.session.prompt("Ajoute une extension");

    let init = run.agent.read().await;
    assert_eq!(init["method"], "initialize");
    assert_eq!(init["params"]["protocolVersion"], 1);
    assert_eq!(init["params"]["clientInfo"]["name"], "Gitsune");
    assert_eq!(init["params"]["clientCapabilities"]["terminal"], false);
    run.agent
        .send(
            json!({ "jsonrpc": "2.0", "id": init["id"], "result": { "protocolVersion": 1, "agentCapabilities": {} } }),
        )
        .await;

    let new = run.agent.read().await;
    assert_eq!(new["method"], "session/new");
    assert_eq!(new["params"]["cwd"], "/travail/app");
    run.agent
        .send(json!({ "jsonrpc": "2.0", "id": new["id"], "result": { "sessionId": "s1" } }))
        .await;
    assert_eq!(
        run.next().await,
        AgentEvent::Ready {
            session_id: "s1".into(),
            resumed: false
        }
    );

    let prompt = run.agent.read().await;
    assert_eq!(prompt["method"], "session/prompt");
    assert_eq!(prompt["params"]["prompt"][0]["text"], "Ajoute une extension");

    let update = |u: Value| json!({ "jsonrpc": "2.0", "method": "session/update", "params": { "sessionId": "s1", "update": u } });
    run.agent
        .send(update(
            json!({ "sessionUpdate": "agent_message_chunk", "content": { "type": "text", "text": "Je " } }),
        ))
        .await;
    run.agent
        .send(update(json!({
            "sessionUpdate": "plan",
            "entries": [{ "content": "Créer le module", "priority": "high", "status": "in_progress" }],
        })))
        .await;
    run.agent
        .send(update(json!({
            "sessionUpdate": "tool_call",
            "toolCallId": "t1",
            "title": "Modifier app.json",
            "kind": "edit",
            "status": "pending",
            "rawInput": { "path": "/travail/app/app.json" },
            "content": [{ "type": "diff", "path": "/travail/app/app.json", "oldText": "{}", "newText": "{\"ext\":1}" }],
        })))
        .await;
    run.agent
        .send(json!({
            "jsonrpc": "2.0", "id": 7, "method": "session/request_permission",
            "params": {
                "sessionId": "s1",
                "toolCall": { "toolCallId": "t1" },
                "options": [
                    { "optionId": "ok", "name": "Allow once", "kind": "allow_once" },
                    { "optionId": "no", "name": "Reject", "kind": "reject_once" },
                ],
            },
        }))
        .await;

    assert_eq!(run.next().await, AgentEvent::Message { text: "Je ".into() });
    assert!(matches!(run.next().await, AgentEvent::Plan { entries } if entries[0].status == PlanStatus::InProgress));
    let AgentEvent::Tool(tool) = run.next().await else {
        panic!("outil attendu")
    };
    assert_eq!(tool.kind, Some(ToolKind::Edit));
    assert_eq!(tool.status, Some(ToolStatus::Pending));
    assert_eq!(tool.detail.as_deref(), Some("/travail/app/app.json"));
    assert_eq!(tool.diffs.unwrap()[0].old_text.as_deref(), Some("{}"));
    let AgentEvent::Permission {
        request_id,
        title,
        options,
        tool_call_id,
        ..
    } = run.next().await
    else {
        panic!("autorisation attendue")
    };
    assert_eq!(request_id, "7");
    assert_eq!(tool_call_id.as_deref(), Some("t1"));
    // Titre repris de l'appel d'outil.
    assert_eq!(title, "Modifier app.json");
    assert_eq!(
        options.iter().map(|o| o.kind).collect::<Vec<_>>(),
        [PermissionKind::AllowOnce, PermissionKind::RejectOnce]
    );

    run.session.respond("7", "ok");
    let answer = run.agent.read().await;
    assert_eq!(answer["id"], 7);
    assert_eq!(
        answer["result"]["outcome"],
        json!({ "outcome": "selected", "optionId": "ok" })
    );

    run.agent
        .send(update(
            json!({ "sessionUpdate": "tool_call_update", "toolCallId": "t1", "status": "completed" }),
        ))
        .await;
    run.agent
        .send(json!({ "jsonrpc": "2.0", "id": prompt["id"], "result": { "stopReason": "end_turn" } }))
        .await;
    let AgentEvent::Tool(done) = run.next().await else {
        panic!("mise à jour attendue")
    };
    assert_eq!((done.status, done.title), (Some(ToolStatus::Completed), None));
    assert_eq!(
        run.next().await,
        AgentEvent::TurnEnded {
            stop_reason: "end_turn".into(),
            cost_usd: None
        }
    );

    // Requête que le client ne propose pas : refusée.
    run.agent
        .send(json!({ "jsonrpc": "2.0", "id": 9, "method": "fs/read_text_file", "params": {} }))
        .await;
    assert_eq!(run.agent.read().await["error"]["code"], -32601);
}

#[tokio::test]
async fn copilot_resume_then_cancel_and_login_needed() {
    // Reprise par session/load : l'historique rejoué n'est pas relayé.
    let mut run = connect(true, Some("ancienne"));
    let init = run.agent.read().await;
    run.agent
        .send(json!({ "jsonrpc": "2.0", "id": init["id"], "result": { "protocolVersion": 1, "agentCapabilities": { "loadSession": true } } }))
        .await;
    let load = run.agent.read().await;
    assert_eq!(load["method"], "session/load");
    assert_eq!(load["params"]["sessionId"], "ancienne");
    run.agent
        .send(json!({ "jsonrpc": "2.0", "method": "session/update", "params": { "sessionId": "ancienne", "update": { "sessionUpdate": "agent_message_chunk", "content": { "type": "text", "text": "rejoué" } } } }))
        .await;
    run.agent
        .send(json!({ "jsonrpc": "2.0", "id": load["id"], "result": {} }))
        .await;
    assert_eq!(
        run.next().await,
        AgentEvent::Ready {
            session_id: "ancienne".into(),
            resumed: true
        }
    );

    // Interruption : notification, et autorisation en attente refusée.
    run.agent
        .send(json!({ "jsonrpc": "2.0", "id": "p1", "method": "session/request_permission", "params": { "sessionId": "ancienne", "toolCall": { "toolCallId": "t9", "title": "rm -rf build" }, "options": [] } }))
        .await;
    assert!(matches!(run.next().await, AgentEvent::Permission { request_id, .. } if request_id == "p1"));
    run.session.cancel();
    let cancel = run.agent.read().await;
    assert_eq!(cancel["method"], "session/cancel");
    let refused = run.agent.read().await;
    assert_eq!(
        (refused["id"].as_str(), &refused["result"]["outcome"]["outcome"]),
        (Some("p1"), &json!("cancelled"))
    );
    assert_eq!(
        run.next().await,
        AgentEvent::PermissionCancelled {
            request_id: "p1".into()
        }
    );

    // Connexion à faire : erreur codée.
    let mut run = connect(true, None);
    let init = run.agent.read().await;
    run.agent
        .send(
            json!({ "jsonrpc": "2.0", "id": init["id"], "result": { "protocolVersion": 1, "agentCapabilities": {} } }),
        )
        .await;
    let new = run.agent.read().await;
    run.agent
        .send(json!({ "jsonrpc": "2.0", "id": new["id"], "error": { "code": -32000, "message": "Authentication required" } }))
        .await;
    assert!(matches!(
        run.next().await,
        AgentEvent::Error {
            code: AgentErrorCode::AuthRequired,
            ..
        }
    ));
}

#[tokio::test]
async fn claude_by_stream_json_full_turn_with_permission() {
    let mut run = connect(false, None);
    let init = run.agent.read().await;
    assert_eq!(
        (init["type"].as_str(), init["request"]["subtype"].as_str()),
        (Some("control_request"), Some("initialize"))
    );
    run.agent
        .send(json!({ "type": "system", "subtype": "init", "session_id": "c1", "model": "claude" }))
        .await;
    assert_eq!(
        run.next().await,
        AgentEvent::Ready {
            session_id: "c1".into(),
            resumed: false
        }
    );

    run.session.prompt("Ajoute une extension");
    let user = run.agent.read().await;
    assert_eq!(user["type"], "user");
    assert_eq!(
        user["message"],
        json!({ "role": "user", "content": "Ajoute une extension" })
    );

    let edit = json!({ "file_path": "/travail/app/app.json", "old_string": "{}", "new_string": "{\"ext\":1}" });
    run.agent
        .send(json!({ "type": "assistant", "message": { "content": [
            { "type": "text", "text": "Je modifie la configuration." },
            { "type": "tool_use", "id": "tu1", "name": "Edit", "input": edit },
            { "type": "tool_use", "id": "tu0", "name": "TodoWrite", "input": { "todos": [{ "content": "Configurer", "status": "completed" }] } },
        ] } }))
        .await;
    run.agent
        .send(json!({ "type": "control_request", "request_id": "r1", "request": {
            "subtype": "can_use_tool", "tool_name": "Edit", "input": edit, "tool_use_id": "tu1",
            "permission_suggestions": [{ "type": "addRules", "rules": [{ "toolName": "Edit" }], "behavior": "allow", "destination": "session" }],
        } }))
        .await;

    assert_eq!(
        run.next().await,
        AgentEvent::Message {
            text: "Je modifie la configuration.".into()
        }
    );
    let AgentEvent::Tool(tool) = run.next().await else {
        panic!("outil attendu")
    };
    assert_eq!(
        (tool.id.as_str(), tool.kind, tool.status),
        ("tu1", Some(ToolKind::Edit), Some(ToolStatus::InProgress))
    );
    assert_eq!(tool.diffs.unwrap()[0].new_text, "{\"ext\":1}");
    assert!(matches!(run.next().await, AgentEvent::Plan { entries } if entries[0].content == "Configurer"));
    let AgentEvent::Permission {
        request_id,
        options,
        diffs,
        detail,
        ..
    } = run.next().await
    else {
        panic!("autorisation attendue")
    };
    assert_eq!(request_id, "r1");
    assert_eq!(detail.as_deref(), Some("/travail/app/app.json"));
    assert_eq!(diffs.len(), 1);
    // Règle proposée pour la session : « Autoriser pour la session » offert.
    assert_eq!(options.len(), 3);

    run.session.respond("r1", "allow_always");
    let reply = run.agent.read().await;
    assert_eq!(reply["type"], "control_response");
    let response = &reply["response"];
    assert_eq!(
        (response["subtype"].as_str(), response["request_id"].as_str()),
        (Some("success"), Some("r1"))
    );
    assert_eq!(response["response"]["behavior"], "allow");
    assert_eq!(response["response"]["updatedInput"], edit);
    assert_eq!(response["response"]["updatedPermissions"][0]["type"], "addRules");

    run.agent
        .send(json!({ "type": "user", "message": { "role": "user", "content": [{ "type": "tool_result", "tool_use_id": "tu1", "content": "OK", "is_error": false }] } }))
        .await;
    run.agent
        .send(json!({ "type": "assistant", "message": { "content": [{ "type": "text", "text": "Fait." }] } }))
        .await;
    run.agent
        .send(json!({ "type": "result", "subtype": "success", "is_error": false, "session_id": "c1", "total_cost_usd": 0.02 }))
        .await;
    let AgentEvent::Tool(done) = run.next().await else {
        panic!("résultat attendu")
    };
    assert_eq!(
        (done.id.as_str(), done.status, done.output.as_deref()),
        ("tu1", Some(ToolStatus::Completed), Some("OK"))
    );
    assert_eq!(
        run.next().await,
        AgentEvent::Message {
            text: "\n\nFait.".into()
        }
    );
    assert_eq!(
        run.next().await,
        AgentEvent::TurnEnded {
            stop_reason: "end_turn".into(),
            cost_usd: Some(0.02)
        }
    );

    // Refus, puis interruption avec une autorisation en attente.
    run.agent
        .send(json!({ "type": "control_request", "request_id": "r2", "request": { "subtype": "can_use_tool", "tool_name": "Bash", "input": { "command": "rm -rf /" } } }))
        .await;
    let AgentEvent::Permission { detail, options, .. } = run.next().await else {
        panic!()
    };
    assert_eq!(detail.as_deref(), Some("rm -rf /"));
    assert_eq!(options.len(), 2);
    run.session.respond("r2", "reject_once");
    assert_eq!(run.agent.read().await["response"]["response"]["behavior"], "deny");
    run.agent
        .send(json!({ "type": "control_request", "request_id": "r3", "request": { "subtype": "can_use_tool", "tool_name": "Bash", "input": { "command": "npm ci" } } }))
        .await;
    let _ = run.next().await;
    run.session.cancel();
    let denied = run.agent.read().await;
    assert_eq!(denied["response"]["response"]["interrupt"], true);
    assert_eq!(run.agent.read().await["request"]["subtype"], "interrupt");
    assert_eq!(
        run.next().await,
        AgentEvent::PermissionCancelled {
            request_id: "r3".into()
        }
    );
}

#[test]
fn events_serialized_for_the_interface() {
    let event = AgentEvent::Permission {
        request_id: "7".into(),
        tool_call_id: None,
        title: "Bash".into(),
        detail: Some("npm ci".into()),
        diffs: vec![],
        options: vec![PermissionOption {
            id: "ok".into(),
            kind: PermissionKind::AllowOnce,
            name: "Allow".into(),
        }],
    };
    let value = serde_json::to_value(&event).unwrap();
    assert_eq!(value["type"], "permission");
    assert_eq!(value["requestId"], "7");
    assert_eq!(value["options"][0]["kind"], "allow_once");
    let tool = serde_json::to_value(AgentEvent::Tool(ToolCall {
        id: "t".into(),
        ..ToolCall::default()
    }))
    .unwrap();
    assert_eq!((tool["type"].as_str(), tool["id"].as_str()), (Some("tool"), Some("t")));
    let ended = serde_json::to_value(AgentEvent::TurnEnded {
        stop_reason: "end_turn".into(),
        cost_usd: None,
    })
    .unwrap();
    assert_eq!(ended["type"], "turn-ended");
    assert_eq!(ended["stopReason"], "end_turn");
    let error = serde_json::to_value(AgentEvent::Error {
        code: AgentErrorCode::AuthRequired,
        detail: None,
    })
    .unwrap();
    assert_eq!(error["code"], "authRequired");
}
