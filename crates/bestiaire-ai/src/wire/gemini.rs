//! API Gemini : `POST /v1beta/models/{modèle}:streamGenerateContent?alt=sse`.
//!
//! Les appels de fonction arrivent entiers (pas d'arguments en morceaux) et sans identifiant :
//! on leur en donne un (`call_1`…). Leur signature de réflexion (`thoughtSignature`) est gardée
//! dans [`ToolCall::signature`] et renvoyée au tour suivant, sans quoi l'API la réclame.

use serde_json::{Value, json};

use super::{Ctx, Parser, State, json, message_of, stream_error};
use crate::error::{Error, err};
use crate::message::{Part, Request, Role, StopReason, StreamEvent, ToolCall, Usage};
use crate::sse::SseEvent;

pub(crate) const API: &str = "https://generativelanguage.googleapis.com/v1beta";

fn parts(content: &[Part]) -> Vec<Value> {
    content
        .iter()
        .map(|part| match part {
            Part::Text { text } => json!({ "text": text }),
            Part::ToolCall(call) => {
                let mut value = json!({ "functionCall": { "name": call.name, "args": call.arguments } });
                if let Some(signature) = &call.signature {
                    value["thoughtSignature"] = json!(signature);
                }
                value
            }
            Part::ToolResult(result) => {
                let key = if result.is_error { "error" } else { "result" };
                // Résultat JSON gardé tel quel, sinon le texte.
                let output = serde_json::from_str::<Value>(&result.content)
                    .ok()
                    .filter(|v| v.is_object() || v.is_array())
                    .unwrap_or_else(|| json!(result.content));
                json!({ "functionResponse": { "name": result.name, "response": { key: output } } })
            }
        })
        .collect()
}

pub(crate) fn body(request: &Request) -> Value {
    let contents: Vec<Value> = request
        .messages
        .iter()
        .map(|m| {
            json!({
                "role": match m.role { Role::User => "user", Role::Assistant => "model" },
                "parts": parts(&m.content),
            })
        })
        .collect();
    let mut body = json!({
        "contents": contents,
        // La réflexion du modèle compte dans cette limite : marge large.
        "generationConfig": { "maxOutputTokens": (request.max_tokens.saturating_mul(4)).min(65_536) },
    });
    // Consigne vide : absente (une partie sans texte est refusée).
    if !request.system.is_empty() {
        body["systemInstruction"] = json!({ "parts": [{ "text": request.system }] });
    }
    if !request.tools.is_empty() {
        let declarations: Vec<Value> = request
            .tools
            .iter()
            .map(|t| json!({ "name": t.name, "description": t.description, "parametersJsonSchema": t.input_schema }))
            .collect();
        body["tools"] = json!([{ "functionDeclarations": declarations }]);
    }
    body
}

pub(crate) struct GeminiParser {
    ctx: Ctx,
    state: State,
    calls: usize,
}

impl GeminiParser {
    pub fn new(ctx: Ctx) -> Self {
        Self {
            ctx,
            state: State::default(),
            calls: 0,
        }
    }
}

impl Parser for GeminiParser {
    fn event(&mut self, event: &SseEvent, out: &mut Vec<StreamEvent>) -> Result<(), Error> {
        let Some(value) = json(event) else {
            return Ok(());
        };
        if let Some(reason) = value["promptFeedback"]["blockReason"].as_str() {
            return Err(err!(AiRefused, reason));
        }
        if value["error"].is_object() {
            let status = value["error"]["status"].as_str().unwrap_or_default();
            return Err(stream_error(&self.ctx, status, message_of(&value)));
        }
        let usage = &value["usageMetadata"];
        if usage.is_object() {
            self.state.usage = Some(Usage {
                input_tokens: usage["promptTokenCount"].as_u64().unwrap_or_default(),
                output_tokens: usage["candidatesTokenCount"].as_u64().unwrap_or_default()
                    + usage["thoughtsTokenCount"].as_u64().unwrap_or_default(),
            });
        }
        let candidate = &value["candidates"][0];
        let mut text = String::new();
        for part in candidate["content"]["parts"].as_array().into_iter().flatten() {
            if let Some(call) = part.get("functionCall") {
                if !text.is_empty() {
                    out.push(StreamEvent::Text {
                        text: std::mem::take(&mut text),
                    });
                }
                self.calls += 1;
                let call = ToolCall {
                    id: format!("call_{}", self.calls),
                    name: call["name"].as_str().unwrap_or_default().to_string(),
                    arguments: match &call["args"] {
                        Value::Null => json!({}),
                        args => args.clone(),
                    },
                    signature: part["thoughtSignature"].as_str().map(str::to_string),
                };
                out.push(StreamEvent::ToolCallStart {
                    id: call.id.clone(),
                    name: call.name.clone(),
                });
                out.push(StreamEvent::ToolCall(call));
            } else if part["thought"] != true {
                text.push_str(part["text"].as_str().unwrap_or_default());
            }
        }
        if !text.is_empty() {
            out.push(StreamEvent::Text { text });
        }
        match candidate["finishReason"].as_str() {
            Some(reason @ ("SAFETY" | "PROHIBITED_CONTENT" | "BLOCKLIST" | "SPII" | "RECITATION" | "IMAGE_SAFETY")) => {
                return Err(err!(AiRefused, reason));
            }
            Some("MAX_TOKENS") => {
                self.state.done = true;
                self.state.stop = Some(StopReason::MaxTokens);
            }
            Some("STOP") => {
                self.state.done = true;
                self.state.stop = Some(if self.calls > 0 {
                    StopReason::ToolUse
                } else {
                    StopReason::End
                });
            }
            // `MALFORMED_FUNCTION_CALL`, `OTHER`… : la réponse n'est pas utilisable.
            Some(reason) if reason != "FINISH_REASON_UNSPECIFIED" => {
                return Err(err!(AiProvider, self.ctx.host.clone()).detail(reason));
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
    use crate::message::{Message, Prompt, Tool, ToolResult};
    use crate::{ErrorCode, Provider};

    fn parser() -> GeminiParser {
        GeminiParser::new(ctx(Provider::Gemini))
    }

    #[test]
    fn flux_de_texte() {
        let mut p = parser();
        let events = run(&mut p, include_str!("../../fixtures/gemini/text.sse")).unwrap();
        // La réflexion du modèle (`thought: true`) n'est pas affichée.
        assert_eq!(text(&events), "feat: ajoute l'export CSV");
        assert_eq!(p.state().stop, Some(StopReason::End));
        assert_eq!(
            p.state().usage,
            Some(Usage {
                input_tokens: 52,
                output_tokens: 31
            })
        );
    }

    #[test]
    fn appel_de_fonction_et_signature() {
        let mut p = parser();
        let events = run(&mut p, include_str!("../../fixtures/gemini/tool.sse")).unwrap();
        assert_eq!(text(&events), "Je regarde le projet. ");
        let StreamEvent::ToolCall(call) = &events[2] else {
            panic!("{events:?}")
        };
        assert_eq!(call.id, "call_1");
        assert_eq!(call.name, "list_steps");
        assert_eq!(call.arguments, json!({ "project": "build.mkn" }));
        assert_eq!(call.signature.as_deref(), Some("CiQB0e2Kb3Z"));
        assert_eq!(p.state().stop, Some(StopReason::ToolUse));

        // Tour suivant : appel renvoyé avec sa signature, résultat sous le nom de l'outil.
        let mut request = Request::from(&Prompt::new("s", "u"));
        request.messages.push(Message {
            role: Role::Assistant,
            content: vec![Part::ToolCall(call.clone())],
        });
        request.messages.push(Message::tool_results([ToolResult {
            id: call.id.clone(),
            name: "list_steps".into(),
            content: r#"{"steps":["Compiler"]}"#.into(),
            is_error: false,
        }]));
        request.tools.push(Tool {
            name: "list_steps".into(),
            description: "Étapes".into(),
            input_schema: json!({ "type": "object" }),
        });
        let value = body(&request);
        assert_eq!(value["contents"][1]["role"], "model");
        assert_eq!(value["contents"][1]["parts"][0]["thoughtSignature"], "CiQB0e2Kb3Z");
        assert_eq!(
            value["contents"][2]["parts"][0]["functionResponse"]["response"]["result"]["steps"][0],
            "Compiler"
        );
        assert_eq!(
            value["tools"][0]["functionDeclarations"][0]["parametersJsonSchema"]["type"],
            "object"
        );
    }

    #[test]
    fn refus() {
        let code = |s: &str| run(&mut parser(), s).unwrap_err().code;
        assert_eq!(
            code("data: {\"promptFeedback\":{\"blockReason\":\"SAFETY\"}}\n\n"),
            ErrorCode::AiRefused
        );
        assert_eq!(
            code("data: {\"candidates\":[{\"finishReason\":\"PROHIBITED_CONTENT\"}]}\n\n"),
            ErrorCode::AiRefused
        );
        assert_eq!(
            code(
                "data: {\"error\":{\"code\":429,\"message\":\"Resource exhausted\",\"status\":\"RESOURCE_EXHAUSTED\"}}\n\n"
            ),
            ErrorCode::AiBusy
        );
    }

    #[test]
    fn corps_de_requete() {
        let value = body(&Request::from(&Prompt::new("s", "u").max_tokens(100)));
        assert_eq!(value["systemInstruction"]["parts"][0]["text"], "s");
        assert_eq!(value["contents"][0]["parts"][0]["text"], "u");
        assert_eq!(value["generationConfig"]["maxOutputTokens"], 400);
        assert!(value.get("tools").is_none());
        assert!(
            body(&Request::from(&Prompt::new("", "u")))
                .get("systemInstruction")
                .is_none()
        );
    }
}
