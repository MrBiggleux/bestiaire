//! API Chat Completions (`POST {adresse}/chat/completions`) : serveur local (LM Studio,
//! Ollama, Jan, llama.cpp…) ou point d'accès compatible OpenAI (Azure OpenAI, Mistral,
//! OpenRouter…). Fin du flux : `data: [DONE]`.
//!
//! La réflexion des modèles qui en ont une (`reasoning_content`, ou `reasoning` chez Ollama)
//! est ignorée ; celle écrite en ligne (`<think>…</think>`) est retirée par l'interface
//! (`withoutThinking` de `@bestiaire/ai`).

use std::collections::BTreeMap;

use serde_json::{Value, json};

use super::{Ctx, Parser, State, arguments, json, stream_error};
use crate::error::{Error, err};
use crate::message::{Part, Request, Role, StopReason, StreamEvent, ToolCall, Usage};
use crate::sse::SseEvent;

fn messages(request: &Request) -> Vec<Value> {
    let mut messages = Vec::new();
    if !request.system.is_empty() {
        messages.push(json!({ "role": "system", "content": request.system }));
    }
    for message in &request.messages {
        match message.role {
            Role::Assistant => {
                let text = message.text();
                let calls: Vec<Value> = message
                    .tool_calls()
                    .map(|call| {
                        json!({
                            "id": call.id,
                            "type": "function",
                            "function": { "name": call.name, "arguments": call.arguments.to_string() },
                        })
                    })
                    .collect();
                let mut value = json!({ "role": "assistant", "content": text });
                if !calls.is_empty() {
                    value["tool_calls"] = Value::Array(calls);
                    if text.is_empty() {
                        value["content"] = Value::Null;
                    }
                }
                messages.push(value);
            }
            Role::User => {
                // Résultats d'outils d'abord (ils suivent l'appel), puis le texte éventuel.
                for result in message.tool_results_iter() {
                    messages.push(json!({ "role": "tool", "tool_call_id": result.id, "content": result.content }));
                }
                let text = message.text();
                if !text.is_empty() || !message.content.iter().any(|p| matches!(p, Part::ToolResult(_))) {
                    messages.push(json!({ "role": "user", "content": text }));
                }
            }
        }
    }
    messages
}

pub(crate) fn body(model: &str, request: &Request) -> Value {
    let mut body = json!({
        "model": model,
        "messages": messages(request),
        // Marge pour les modèles qui réfléchissent avant de répondre.
        "max_tokens": request.max_tokens.saturating_mul(4).min(32_768),
        "stream": true,
    });
    if !request.tools.is_empty() {
        body["tools"] = request
            .tools
            .iter()
            .map(|t| {
                json!({
                    "type": "function",
                    "function": { "name": t.name, "description": t.description, "parameters": t.input_schema },
                })
            })
            .collect();
    }
    body
}

#[derive(Default)]
struct Pending {
    id: String,
    name: String,
    arguments: String,
    announced: bool,
}

pub(crate) struct ChatParser {
    ctx: Ctx,
    state: State,
    /// Appels en cours, par rang (`index`).
    tools: BTreeMap<u64, Pending>,
    calls: usize,
}

impl ChatParser {
    pub fn new(ctx: Ctx) -> Self {
        Self {
            ctx,
            state: State::default(),
            tools: BTreeMap::new(),
            calls: 0,
        }
    }

    /// Appels terminés : envoyés dans l'ordre de leur rang.
    fn flush(&mut self, out: &mut Vec<StreamEvent>) {
        for (index, pending) in std::mem::take(&mut self.tools) {
            self.calls += 1;
            let id = if pending.id.is_empty() {
                format!("call_{index}")
            } else {
                pending.id
            };
            if !pending.announced {
                out.push(StreamEvent::ToolCallStart {
                    id: id.clone(),
                    name: pending.name.clone(),
                });
            }
            out.push(StreamEvent::ToolCall(ToolCall {
                id,
                name: pending.name,
                arguments: arguments(&pending.arguments),
                signature: None,
            }));
        }
    }
}

impl Parser for ChatParser {
    fn event(&mut self, event: &SseEvent, out: &mut Vec<StreamEvent>) -> Result<(), Error> {
        if event.data.trim() == "[DONE]" {
            self.flush(out);
            self.state.done = true;
            return Ok(());
        }
        let Some(value) = json(event) else {
            return Ok(());
        };
        if value["error"].is_object() || value["error"].is_string() {
            let message = value["error"]["message"]
                .as_str()
                .or(value["error"].as_str())
                .unwrap_or_default()
                .to_string();
            let kind = value["error"]["code"]
                .as_str()
                .or(value["error"]["type"].as_str())
                .unwrap_or_default();
            return Err(stream_error(&self.ctx, kind, message));
        }
        if value["usage"].is_object() {
            self.state.usage = Some(Usage {
                input_tokens: value["usage"]["prompt_tokens"].as_u64().unwrap_or_default(),
                output_tokens: value["usage"]["completion_tokens"].as_u64().unwrap_or_default(),
            });
        }
        let choice = &value["choices"][0];
        let delta = &choice["delta"];
        if let Some(text) = delta["content"].as_str().filter(|t| !t.is_empty()) {
            out.push(StreamEvent::Text { text: text.to_string() });
        }
        for (position, call) in delta["tool_calls"].as_array().into_iter().flatten().enumerate() {
            let index = call["index"].as_u64().unwrap_or(position as u64);
            let pending = self.tools.entry(index).or_default();
            if let Some(id) = call["id"].as_str().filter(|id| !id.is_empty()) {
                pending.id = id.to_string();
            }
            if let Some(name) = call["function"]["name"].as_str().filter(|n| !n.is_empty()) {
                pending.name = name.to_string();
            }
            match &call["function"]["arguments"] {
                Value::String(part) => pending.arguments.push_str(part),
                // Quelques serveurs envoient l'objet lui-même.
                Value::Object(_) => pending.arguments = call["function"]["arguments"].to_string(),
                _ => {}
            }
            if !pending.announced && !pending.id.is_empty() && !pending.name.is_empty() {
                pending.announced = true;
                out.push(StreamEvent::ToolCallStart {
                    id: pending.id.clone(),
                    name: pending.name.clone(),
                });
            }
        }
        match choice["finish_reason"].as_str() {
            Some("content_filter") => return Err(err!(AiRefused, "content_filter")),
            Some("length") => {
                self.flush(out);
                self.state.stop = Some(StopReason::MaxTokens);
            }
            Some(_) => {
                self.flush(out);
                self.state.stop = Some(if self.calls > 0 {
                    StopReason::ToolUse
                } else {
                    StopReason::End
                });
            }
            None => {}
        }
        Ok(())
    }

    fn finish(&mut self, out: &mut Vec<StreamEvent>) -> Result<(), Error> {
        // Flux fini sans `finish_reason` ni `[DONE]` (serveur ancien) : appels gardés.
        self.flush(out);
        if self.state.stop.is_none() || self.state.stop == Some(StopReason::End) {
            self.state.stop = Some(if self.calls > 0 {
                StopReason::ToolUse
            } else {
                StopReason::End
            });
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
    use crate::message::{Message, Prompt, ToolResult};
    use crate::{ErrorCode, Provider};

    fn parser() -> ChatParser {
        ChatParser::new(ctx(Provider::Local))
    }

    #[test]
    fn flux_de_texte() {
        let mut p = parser();
        let events = run(&mut p, include_str!("../../fixtures/chat/text.sse")).unwrap();
        // Réflexion à part (LM Studio, Ollama) et fin du flux : rien à afficher.
        assert_eq!(text(&events), "fix: corrige la reprise");
        assert!(p.state().done);
        assert_eq!(
            p.state().usage,
            Some(Usage {
                input_tokens: 88,
                output_tokens: 7
            })
        );
    }

    #[test]
    fn appels_d_outils_en_morceaux() {
        let mut p = parser();
        let events = run(&mut p, include_str!("../../fixtures/chat/tool.sse")).unwrap();
        let calls: Vec<&ToolCall> = events
            .iter()
            .filter_map(|e| match e {
                StreamEvent::ToolCall(call) => Some(call),
                _ => None,
            })
            .collect();
        assert_eq!(calls.len(), 2);
        assert_eq!(calls[0].id, "call_a1");
        assert_eq!(calls[0].arguments, json!({ "path": "Program.cs" }));
        // Sans identifiant (Ollama ancien) : rang de l'appel.
        assert_eq!(calls[1].id, "call_1");
        assert_eq!(calls[1].name, "list_dir");
        assert_eq!(p.state().stop, Some(StopReason::ToolUse));
    }

    #[test]
    fn erreurs_et_refus() {
        let code = |s: &str| run(&mut parser(), s).unwrap_err().code;
        assert_eq!(code("data: {\"error\":\"Model unloaded\"}\n\n"), ErrorCode::AiProvider);
        assert_eq!(
            code("data: {\"error\":{\"message\":\"Context size has been exceeded.\"}}\n\n"),
            ErrorCode::AiContextExceeded
        );
        assert_eq!(
            code("data: {\"choices\":[{\"delta\":{},\"finish_reason\":\"content_filter\"}]}\n\n"),
            ErrorCode::AiRefused
        );
    }

    #[test]
    fn corps_de_requete() {
        let request = Request::from(&Prompt::new("s", "u").max_tokens(100));
        let value = body("qwen3", &request);
        assert_eq!(value["messages"][0]["role"], "system");
        assert_eq!(value["messages"][1]["content"], "u");
        assert_eq!(value["max_tokens"], 400);
        assert_eq!(value["stream"], true);
        assert!(value.get("tools").is_none());

        let call = ToolCall {
            id: "call_a1".into(),
            name: "read_file".into(),
            arguments: json!({ "path": "a" }),
            signature: None,
        };
        let mut request = request;
        request.messages.push(Message {
            role: Role::Assistant,
            content: vec![Part::ToolCall(call)],
        });
        request.messages.push(Message::tool_results([ToolResult {
            id: "call_a1".into(),
            name: "read_file".into(),
            content: "x".into(),
            is_error: false,
        }]));
        let value = body("qwen3", &request);
        assert_eq!(value["messages"][2]["content"], Value::Null);
        assert_eq!(
            value["messages"][2]["tool_calls"][0]["function"]["arguments"],
            "{\"path\":\"a\"}"
        );
        assert_eq!(
            value["messages"][3],
            json!({ "role": "tool", "tool_call_id": "call_a1", "content": "x" })
        );
        assert_eq!(value["messages"].as_array().unwrap().len(), 4);
    }
}
