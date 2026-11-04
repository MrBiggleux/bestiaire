//! API Messages d'Anthropic (Claude) : `POST /v1/messages` en flux.

use std::collections::HashMap;

use serde_json::{Value, json};

use super::{Ctx, Parser, State, arguments, json, message_of, stream_error};
use crate::error::{Error, err};
use crate::message::{Part, Request, Role, StopReason, StreamEvent, ToolCall, Usage};
use crate::sse::SseEvent;

pub(crate) const API: &str = "https://api.anthropic.com/v1";
pub(crate) const VERSION: &str = "2026-10-21";
/// Modèles qui acceptent le repli côté serveur en cas de refus (`fallbacks`).
const FALLBACK_MODELS: [&str; 2] = ["claude-opus-5-5", "claude-sonnet-5-5"];
pub(crate) const FALLBACK_BETA: &str = "server-side-fallback-2026-07-01";

/// Le modèle accepte le repli côté serveur (en-tête `anthropic-beta` à ajouter).
pub(crate) fn uses_fallback(model: &str) -> bool {
    FALLBACK_MODELS.contains(&model)
}

fn content(parts: &[Part]) -> Value {
    // Un seul texte : chaîne simple (corps identique à celui des applications).
    if let [Part::Text { text }] = parts {
        return Value::String(text.clone());
    }
    let blocks: Vec<Value> = parts
        .iter()
        .map(|part| match part {
            Part::Text { text } => json!({ "type": "text", "text": text }),
            Part::ToolCall(call) => json!({
                "type": "tool_use",
                "id": call.id,
                "name": call.name,
                "input": if call.arguments.is_object() { call.arguments.clone() } else { json!({}) },
            }),
            Part::ToolResult(result) => json!({
                "type": "tool_result",
                "tool_use_id": result.id,
                "content": result.content,
                "is_error": result.is_error,
            }),
        })
        .collect();
    Value::Array(blocks)
}

/// Corps de la requête. Aucun paramètre d'échantillonnage (refusés par la version 2026-10-21).
pub(crate) fn body(model: &str, request: &Request) -> Value {
    let messages: Vec<Value> = request
        .messages
        .iter()
        .map(|m| {
            json!({
                "role": match m.role { Role::User => "user", Role::Assistant => "assistant" },
                "content": content(&m.content),
            })
        })
        .collect();
    let mut body = json!({
        "model": model,
        "max_tokens": request.max_tokens,
        "stream": true,
        "messages": messages,
        "output_config": { "effort": request.effort.as_str() },
    });
    // Consigne vide : absente (l'API refuse un texte vide).
    if !request.system.is_empty() {
        body["system"] = json!(request.system);
    }
    if !request.tools.is_empty() {
        body["tools"] = request
            .tools
            .iter()
            .map(|t| json!({ "name": t.name, "description": t.description, "input_schema": t.input_schema }))
            .collect();
    }
    if uses_fallback(model) {
        body["fallbacks"] = json!("default");
    }
    body
}

/// Appel d'outil en cours d'écriture (bloc `tool_use`).
struct Pending {
    id: String,
    name: String,
    json: String,
}

pub(crate) struct AnthropicParser {
    ctx: Ctx,
    state: State,
    tools: HashMap<u64, Pending>,
    calls: usize,
}

impl AnthropicParser {
    pub fn new(ctx: Ctx) -> Self {
        Self {
            ctx,
            state: State::default(),
            tools: HashMap::new(),
            calls: 0,
        }
    }
}

impl Parser for AnthropicParser {
    fn event(&mut self, event: &SseEvent, out: &mut Vec<StreamEvent>) -> Result<(), Error> {
        let Some(value) = json(event) else {
            return Ok(());
        };
        let index = value["index"].as_u64().unwrap_or_default();
        match value["type"].as_str() {
            Some("message_start") => {
                let usage = &value["message"]["usage"];
                self.state.usage = Some(Usage {
                    input_tokens: usage["input_tokens"].as_u64().unwrap_or_default()
                        + usage["cache_read_input_tokens"].as_u64().unwrap_or_default()
                        + usage["cache_creation_input_tokens"].as_u64().unwrap_or_default(),
                    output_tokens: usage["output_tokens"].as_u64().unwrap_or_default(),
                });
            }
            Some("content_block_start") => {
                let block = &value["content_block"];
                match block["type"].as_str() {
                    Some("tool_use") => {
                        let pending = Pending {
                            id: block["id"].as_str().unwrap_or_default().to_string(),
                            name: block["name"].as_str().unwrap_or_default().to_string(),
                            json: String::new(),
                        };
                        out.push(StreamEvent::ToolCallStart {
                            id: pending.id.clone(),
                            name: pending.name.clone(),
                        });
                        self.tools.insert(index, pending);
                    }
                    Some("text") => {
                        if let Some(text) = block["text"].as_str().filter(|t| !t.is_empty()) {
                            out.push(StreamEvent::Text { text: text.to_string() });
                        }
                    }
                    _ => {}
                }
            }
            Some("content_block_delta") => {
                let delta = &value["delta"];
                match delta["type"].as_str() {
                    Some("text_delta") => {
                        let text = delta["text"].as_str().unwrap_or_default();
                        if !text.is_empty() {
                            out.push(StreamEvent::Text { text: text.to_string() });
                        }
                    }
                    Some("input_json_delta") => {
                        if let Some(pending) = self.tools.get_mut(&index) {
                            pending
                                .json
                                .push_str(delta["partial_json"].as_str().unwrap_or_default());
                        }
                    }
                    // Réflexion (`thinking_delta`, `signature_delta`) : pas affichée.
                    _ => {}
                }
            }
            Some("content_block_stop") => {
                if let Some(pending) = self.tools.remove(&index) {
                    self.calls += 1;
                    out.push(StreamEvent::ToolCall(ToolCall {
                        id: pending.id,
                        name: pending.name,
                        arguments: arguments(&pending.json),
                        signature: None,
                    }));
                }
            }
            Some("message_delta") => {
                let delta = &value["delta"];
                if let Some(output) = value["usage"]["output_tokens"].as_u64() {
                    self.state.usage.get_or_insert_with(Usage::default).output_tokens = output;
                }
                match delta["stop_reason"].as_str() {
                    Some("refusal") => {
                        return Err(err!(
                            AiRefused,
                            delta["stop_details"]["category"].as_str().unwrap_or("refusal")
                        ));
                    }
                    Some("max_tokens") => self.state.stop = Some(StopReason::MaxTokens),
                    Some("tool_use") => self.state.stop = Some(StopReason::ToolUse),
                    Some("model_context_window_exceeded") => {
                        return Err(err!(AiContextExceeded, self.ctx.model.clone()));
                    }
                    Some(_) => self.state.stop = Some(StopReason::End),
                    None => {}
                }
            }
            Some("message_stop") => {
                self.state.done = true;
                if self.state.stop.is_none() {
                    self.state.stop = Some(if self.calls > 0 {
                        StopReason::ToolUse
                    } else {
                        StopReason::End
                    });
                }
            }
            Some("error") => {
                let kind = value["error"]["type"].as_str().unwrap_or_default();
                return Err(stream_error(&self.ctx, kind, message_of(&value)));
            }
            // `ping` et autres : rien à faire.
            _ => {}
        }
        Ok(())
    }

    fn state(&self) -> &State {
        &self.state
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::{ctx, run, text};
    use super::*;
    use crate::message::{Effort, Message, Prompt, Tool, ToolResult};
    use crate::{ErrorCode, Provider};

    fn parser() -> AnthropicParser {
        AnthropicParser::new(ctx(Provider::Anthropic))
    }

    #[test]
    fn flux_de_texte() {
        let stream = include_str!("../../fixtures/anthropic/text.sse");
        let mut p = parser();
        let events = run(&mut p, stream).unwrap();
        assert_eq!(text(&events), "feat: ajoute la recherche accentuée");
        assert!(p.state().done);
        assert_eq!(p.state().stop, Some(StopReason::End));
        assert_eq!(
            p.state().usage,
            Some(Usage {
                input_tokens: 412,
                output_tokens: 9
            })
        );
    }

    #[test]
    fn appel_d_outil() {
        let stream = include_str!("../../fixtures/anthropic/tool.sse");
        let mut p = parser();
        let events = run(&mut p, stream).unwrap();
        assert_eq!(text(&events), "Je lis le fichier.");
        assert!(matches!(&events[1], StreamEvent::ToolCallStart { name, .. } if name == "read_file"));
        let StreamEvent::ToolCall(call) = &events[2] else {
            panic!("{events:?}")
        };
        assert_eq!(call.id, "toolu_01");
        assert_eq!(call.arguments, json!({ "path": "src/main.rs", "lines": [1, 40] }));
        assert_eq!(p.state().stop, Some(StopReason::ToolUse));
    }

    #[test]
    fn refus_et_erreurs() {
        let refusal = "data: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"refusal\",\"stop_details\":{\"category\":\"cyber\"}}}\n\n";
        let error = run(&mut parser(), refusal).unwrap_err();
        assert_eq!(
            (error.code, error.subject.as_deref()),
            (ErrorCode::AiRefused, Some("cyber"))
        );
        let overloaded = include_str!("../../fixtures/anthropic/overloaded.sse");
        let error = run(&mut parser(), overloaded).unwrap_err();
        assert_eq!(
            (error.code, error.subject.as_deref()),
            (ErrorCode::AiBusy, Some("Claude"))
        );
        // Pensée et pings : ignorés.
        let events = run(
            &mut parser(),
            "event: ping\ndata: {\"type\":\"ping\"}\n\ndata: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"thinking_delta\",\"thinking\":\"hmm\"}}\n\n",
        )
        .unwrap();
        assert!(events.is_empty());
    }

    #[test]
    fn corps_de_requete() {
        let prompt = Prompt::new("s", "u").max_tokens(100).effort(Effort::Low);
        let haiku = body("claude-haiku-5-5", &Request::from(&prompt));
        assert_eq!(haiku["output_config"]["effort"], "low");
        assert_eq!(haiku["messages"], json!([{ "role": "user", "content": "u" }]));
        assert_eq!(haiku["system"], "s");
        assert!(haiku.get("fallbacks").is_none());
        assert!(haiku.get("tools").is_none());
        assert!(haiku.get("temperature").is_none());
        assert_eq!(body("claude-opus-5-5", &Request::from(&prompt))["fallbacks"], "default");
        // Consigne vide : absente.
        assert!(
            body("claude-haiku-5-5", &Request::from(&Prompt::new("", "u")))
                .get("system")
                .is_none()
        );

        let call = ToolCall {
            id: "toolu_01".into(),
            name: "read_file".into(),
            arguments: json!({ "path": "a" }),
            signature: None,
        };
        let request = Request {
            system: "s".into(),
            messages: vec![
                Message::user("Lis a"),
                Message {
                    role: Role::Assistant,
                    content: vec![Part::ToolCall(call)],
                },
                Message::tool_results([ToolResult {
                    id: "toolu_01".into(),
                    name: "read_file".into(),
                    content: "fn main() {}".into(),
                    is_error: false,
                }]),
            ],
            tools: vec![Tool {
                name: "read_file".into(),
                description: "Lit un fichier".into(),
                input_schema: json!({ "type": "object" }),
            }],
            max_tokens: 100,
            effort: Effort::Medium,
        };
        let value = body("claude-haiku-5-5", &request);
        assert_eq!(value["tools"][0]["input_schema"]["type"], "object");
        assert_eq!(value["messages"][1]["content"][0]["type"], "tool_use");
        assert_eq!(value["messages"][2]["content"][0]["tool_use_id"], "toolu_01");
        assert_eq!(value["messages"][2]["role"], "user");
    }
}
