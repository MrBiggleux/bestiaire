//! API Responses d'OpenAI : `POST /v1/responses` en flux, rien de gardé côté OpenAI
//! (`store: false`).

use std::collections::HashMap;

use serde_json::{Value, json};

use super::{Ctx, Parser, State, arguments, json, message_of, stream_error};
use crate::error::{Error, err};
use crate::message::{Part, Request, Role, StopReason, StreamEvent, ToolCall, Usage};
use crate::sse::SseEvent;

pub(crate) const API: &str = "https://api.openai.com/v1";

fn items(request: &Request) -> Vec<Value> {
    let mut items = Vec::new();
    for message in &request.messages {
        let role = match message.role {
            Role::User => "user",
            Role::Assistant => "assistant",
        };
        let mut text = String::new();
        let flush = |text: &mut String, items: &mut Vec<Value>| {
            if !text.is_empty() {
                items.push(json!({ "role": role, "content": std::mem::take(text) }));
            }
        };
        for part in &message.content {
            match part {
                Part::Text { text: t } => text.push_str(t),
                Part::ToolCall(call) => {
                    flush(&mut text, &mut items);
                    items.push(json!({
                        "type": "function_call",
                        "call_id": call.id,
                        "name": call.name,
                        "arguments": call.arguments.to_string(),
                    }));
                }
                Part::ToolResult(result) => {
                    flush(&mut text, &mut items);
                    items.push(json!({
                        "type": "function_call_output",
                        "call_id": result.id,
                        "output": result.content,
                    }));
                }
            }
        }
        flush(&mut text, &mut items);
    }
    items
}

pub(crate) fn body(model: &str, request: &Request) -> Value {
    // Un seul message de l'utilisateur, sans outil : texte simple (comme les applications).
    let input = match request.messages.as_slice() {
        [m] if m.role == Role::User && matches!(m.content.as_slice(), [Part::Text { .. }]) => Value::String(m.text()),
        _ => Value::Array(items(request)),
    };
    let mut body = json!({
        "model": model,
        "instructions": if request.system.is_empty() { Value::Null } else { json!(request.system) },
        "input": input,
        "max_output_tokens": request.max_tokens,
        "reasoning": { "effort": request.effort.as_str() },
        "stream": true,
        // Rien n'est gardé côté OpenAI après la réponse.
        "store": false,
    });
    if !request.tools.is_empty() {
        body["tools"] = request
            .tools
            .iter()
            .map(|t| {
                json!({
                    "type": "function",
                    "name": t.name,
                    "description": t.description,
                    "parameters": t.input_schema,
                    "strict": false,
                })
            })
            .collect();
    }
    body
}

struct Pending {
    call_id: String,
    name: String,
    arguments: String,
}

pub(crate) struct OpenAiParser {
    ctx: Ctx,
    state: State,
    /// Appels en cours, par identifiant d'élément (`item_id`).
    tools: HashMap<String, Pending>,
    calls: usize,
}

impl OpenAiParser {
    pub fn new(ctx: Ctx) -> Self {
        Self {
            ctx,
            state: State::default(),
            tools: HashMap::new(),
            calls: 0,
        }
    }

    fn usage(&mut self, response: &Value) {
        let usage = &response["usage"];
        if usage.is_object() {
            self.state.usage = Some(Usage {
                input_tokens: usage["input_tokens"].as_u64().unwrap_or_default(),
                output_tokens: usage["output_tokens"].as_u64().unwrap_or_default(),
            });
        }
    }

    fn call_done(&mut self, item: &Value, out: &mut Vec<StreamEvent>) {
        let item_id = item["id"].as_str().unwrap_or_default();
        let pending = self.tools.remove(item_id);
        let call_id = item["call_id"]
            .as_str()
            .map(str::to_string)
            .or_else(|| pending.as_ref().map(|p| p.call_id.clone()))
            .unwrap_or_default();
        let name = item["name"]
            .as_str()
            .map(str::to_string)
            .or_else(|| pending.as_ref().map(|p| p.name.clone()))
            .unwrap_or_default();
        let args = item["arguments"]
            .as_str()
            .map(str::to_string)
            .or_else(|| pending.map(|p| p.arguments))
            .unwrap_or_default();
        self.calls += 1;
        out.push(StreamEvent::ToolCall(ToolCall {
            id: call_id,
            name,
            arguments: arguments(&args),
            signature: None,
        }));
    }
}

impl Parser for OpenAiParser {
    fn event(&mut self, event: &SseEvent, out: &mut Vec<StreamEvent>) -> Result<(), Error> {
        let Some(value) = json(event) else {
            return Ok(());
        };
        match value["type"].as_str() {
            Some("response.output_text.delta") => {
                let text = value["delta"].as_str().unwrap_or_default();
                if !text.is_empty() {
                    out.push(StreamEvent::Text { text: text.to_string() });
                }
            }
            Some("response.output_item.added") if value["item"]["type"] == "function_call" => {
                let item = &value["item"];
                let pending = Pending {
                    call_id: item["call_id"].as_str().unwrap_or_default().to_string(),
                    name: item["name"].as_str().unwrap_or_default().to_string(),
                    arguments: item["arguments"].as_str().unwrap_or_default().to_string(),
                };
                out.push(StreamEvent::ToolCallStart {
                    id: pending.call_id.clone(),
                    name: pending.name.clone(),
                });
                self.tools
                    .insert(item["id"].as_str().unwrap_or_default().to_string(), pending);
            }
            Some("response.function_call_arguments.delta") => {
                let item_id = value["item_id"].as_str().unwrap_or_default();
                if let Some(pending) = self.tools.get_mut(item_id) {
                    pending.arguments.push_str(value["delta"].as_str().unwrap_or_default());
                }
            }
            Some("response.output_item.done") if value["item"]["type"] == "function_call" => {
                self.call_done(&value["item"], out);
            }
            Some("response.refusal.done") => {
                return Err(err!(AiRefused, "refusal").detail(value["refusal"].as_str().unwrap_or_default()));
            }
            Some("response.completed") => {
                self.usage(&value["response"]);
                self.state.done = true;
                self.state.stop = Some(if self.calls > 0 {
                    StopReason::ToolUse
                } else {
                    StopReason::End
                });
            }
            Some("response.incomplete") => {
                let response = &value["response"];
                self.usage(response);
                if response["incomplete_details"]["reason"] == "content_filter" {
                    return Err(err!(AiRefused, "content_filter"));
                }
                self.state.done = true;
                self.state.stop = Some(StopReason::MaxTokens);
            }
            Some("response.failed") => {
                let error = &value["response"]["error"];
                let code = error["code"].as_str().unwrap_or_default();
                return Err(stream_error(&self.ctx, code, message_of(error)));
            }
            Some("error") => {
                let code = value["code"]
                    .as_str()
                    .or(value["error"]["code"].as_str())
                    .unwrap_or_default();
                return Err(stream_error(&self.ctx, code, message_of(&value)));
            }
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
    use crate::message::{Effort, Message, Prompt, ToolResult};
    use crate::{ErrorCode, Provider};

    fn parser() -> OpenAiParser {
        OpenAiParser::new(ctx(Provider::Openai))
    }

    #[test]
    fn flux_de_texte() {
        let mut p = parser();
        let events = run(&mut p, include_str!("../../fixtures/openai/text.sse")).unwrap();
        assert_eq!(text(&events), "Hi there, voilà.");
        assert!(p.state().done);
        assert_eq!(
            p.state().usage,
            Some(Usage {
                input_tokens: 37,
                output_tokens: 11
            })
        );
    }

    #[test]
    fn appel_d_outil() {
        let mut p = parser();
        let events = run(&mut p, include_str!("../../fixtures/openai/tool.sse")).unwrap();
        let calls: Vec<&ToolCall> = events
            .iter()
            .filter_map(|e| match e {
                StreamEvent::ToolCall(call) => Some(call),
                _ => None,
            })
            .collect();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].id, "call_8xY");
        assert_eq!(calls[0].name, "search_logs");
        assert_eq!(calls[0].arguments, json!({ "query": "timeout", "level": "ERROR" }));
        assert_eq!(p.state().stop, Some(StopReason::ToolUse));
    }

    #[test]
    fn refus_et_erreurs() {
        let code = |stream: &str| run(&mut parser(), stream).unwrap_err().code;
        assert_eq!(
            code("data: {\"type\":\"response.refusal.done\",\"refusal\":\"non\"}\n\n"),
            ErrorCode::AiRefused
        );
        assert_eq!(
            code(
                "data: {\"type\":\"response.failed\",\"response\":{\"error\":{\"code\":\"server_error\",\"message\":\"oups\"}}}\n\n"
            ),
            ErrorCode::AiBusy
        );
        assert_eq!(
            code("data: {\"type\":\"error\",\"code\":\"ERR\",\"message\":\"Something went wrong\",\"param\":null}\n\n"),
            ErrorCode::AiProvider
        );
        assert_eq!(
            code("data: {\"type\":\"error\",\"code\":\"context_length_exceeded\",\"message\":\"too long\"}\n\n"),
            ErrorCode::AiContextExceeded
        );
        let mut p = parser();
        run(
            &mut p,
            "data: {\"type\":\"response.incomplete\",\"response\":{\"incomplete_details\":{\"reason\":\"max_output_tokens\"}}}\n\n",
        )
        .unwrap();
        assert_eq!(p.state().stop, Some(StopReason::MaxTokens));
    }

    #[test]
    fn corps_de_requete() {
        let prompt = Prompt::new("s", "u").effort(Effort::Low);
        let simple = body("gpt-6-luna", &Request::from(&prompt));
        assert_eq!(simple["instructions"], "s");
        assert_eq!(simple["input"], "u");
        assert_eq!(simple["store"], false);
        assert_eq!(simple["reasoning"]["effort"], "low");
        let call = ToolCall {
            id: "call_1".into(),
            name: "search_logs".into(),
            arguments: json!({ "query": "x" }),
            signature: None,
        };
        let mut request = Request::from(&prompt);
        request.messages.push(Message {
            role: Role::Assistant,
            content: vec![Part::ToolCall(call)],
        });
        request.messages.push(Message::tool_results([ToolResult {
            id: "call_1".into(),
            name: "search_logs".into(),
            content: "[]".into(),
            is_error: false,
        }]));
        let value = body("gpt-6-luna", &request);
        assert_eq!(value["input"][0], json!({ "role": "user", "content": "u" }));
        assert_eq!(value["input"][1]["type"], "function_call");
        assert_eq!(value["input"][1]["arguments"], "{\"query\":\"x\"}");
        assert_eq!(value["input"][2]["type"], "function_call_output");
    }
}
