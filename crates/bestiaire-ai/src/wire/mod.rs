//! Traduction du contrat ([`crate::Request`], [`crate::StreamEvent`]) pour chaque API : corps
//! de la requête et lecture des évènements du flux.
//!
//! - `anthropic` : API Messages (Claude) ;
//! - `openai` : API Responses (OpenAI) ;
//! - `gemini` : API Gemini (`streamGenerateContent`) ;
//! - `chat` : API Chat Completions (modèle local, point d'accès compatible OpenAI).

pub(crate) mod anthropic;
pub(crate) mod chat;
pub(crate) mod gemini;
pub(crate) mod openai;

use serde_json::Value;

use crate::error::{Error, err};
use crate::message::{StopReason, StreamEvent, Usage};
use crate::provider::Provider;
use crate::sse::SseEvent;

/// Ce que les erreurs citent : fournisseur (ou hôte du point d'accès), hôte, modèle.
#[derive(Debug, Clone)]
pub(crate) struct Ctx {
    pub provider: Provider,
    /// Sujet des refus de clé et des limites (`Claude`, ou l'hôte d'un serveur).
    pub label: String,
    pub host: String,
    pub model: String,
}

impl Ctx {
    fn local(&self) -> bool {
        self.provider.needs_endpoint()
    }
}

/// État d'un flux : fin reçue, raison, jetons comptés.
#[derive(Debug, Default)]
pub(crate) struct State {
    /// Le service a signalé la fin de sa réponse (un flux coupé avant est une erreur).
    pub done: bool,
    pub stop: Option<StopReason>,
    pub usage: Option<Usage>,
}

/// Lecture des évènements d'une API.
pub(crate) trait Parser: Send {
    /// Traduit un évènement SSE ; une erreur arrête le flux.
    fn event(&mut self, event: &SseEvent, out: &mut Vec<StreamEvent>) -> Result<(), Error>;
    /// Fin du flux : appels d'outils encore ouverts.
    fn finish(&mut self, _out: &mut Vec<StreamEvent>) -> Result<(), Error> {
        Ok(())
    }
    fn state(&self) -> &State;
}

/// Données JSON d'un évènement (`None` : pas du JSON, `[DONE]` par exemple).
pub(crate) fn json(event: &SseEvent) -> Option<Value> {
    serde_json::from_str(&event.data).ok()
}

/// Message d'erreur d'un évènement ou d'un corps, quelle que soit sa forme.
pub(crate) fn message_of(value: &Value) -> String {
    value["message"]
        .as_str()
        .or(value["error"]["message"].as_str())
        .or(value["error"].as_str())
        .unwrap_or_default()
        .to_string()
}

/// Arguments d'un appel d'outil écrits en JSON (vide : `{}` ; illisibles : la chaîne reçue,
/// que l'application signale au modèle).
pub(crate) fn arguments(text: &str) -> Value {
    if text.trim().is_empty() {
        return Value::Object(Default::default());
    }
    serde_json::from_str(text).unwrap_or_else(|_| Value::String(text.to_string()))
}

/// Demande trop longue, d'après le message (Claude, OpenAI, Gemini, LM Studio, llama.cpp…).
fn too_long(lower: &str) -> bool {
    [
        "context length",
        "context size",
        "context window",
        "context_length_exceeded",
        "n_ctx",
        "too many tokens",
        "prompt is too long",
        "exceeds the maximum number of tokens",
        "maximum context",
    ]
    .iter()
    .any(|m| lower.contains(m))
}

/// Modèle absent d'un serveur local (Ollama : à télécharger ; LM Studio : non chargé).
fn local_model_missing(lower: &str) -> bool {
    [
        "not found",
        "no models loaded",
        "not loaded",
        "does not exist",
        "try pulling",
    ]
    .iter()
    .any(|m| lower.contains(m))
}

/// Erreur structurée d'une réponse HTTP en échec. Les services ne s'accordent ni sur la forme
/// du corps (`{error: {message}}`, `{error: "…"}`, `{message}`) ni sur le statut d'un modèle
/// absent ou d'une demande trop longue : on les reconnaît aussi à leur message.
pub(crate) fn http_error(ctx: &Ctx, status: u16, body: &str) -> Error {
    let value = serde_json::from_str::<Value>(body).unwrap_or_default();
    let mut message = message_of(&value);
    if message.is_empty() && !body.trim_start().starts_with('<') {
        message = body.trim().chars().take(300).collect();
    }
    let lower = format!("{message} {}", value["error"]["code"].as_str().unwrap_or_default()).to_lowercase();
    // Gemini : clé invalide en 400 (« API key not valid », raison API_KEY_INVALID).
    let bad_key = status == 401 || status == 403 || (status == 400 && body.contains("API_KEY_INVALID"));
    let missing = (status == 404 && lower.contains("model"))
        || (ctx.local() && matches!(status, 400 | 404) && local_model_missing(&lower));
    match status {
        _ if bad_key => err!(AiKeyRejected, ctx.label.clone()).detail(message),
        400 | 413 if too_long(&lower) => err!(AiContextExceeded, ctx.model.clone()).detail(message),
        _ if missing => err!(AiModelMissing, ctx.model.clone()).detail(message),
        // OpenAI : quota épuisé (429 `insufficient_quota`), aussi signalé comme saturé.
        429 | 503 | 529 => err!(AiBusy, ctx.label.clone()).detail(message),
        _ => err!(AiProvider, ctx.host.clone()).detail(format!("{status} {message}")),
    }
}

/// Erreur signalée dans le flux par un service : limite, clé, demande trop longue ou autre.
pub(crate) fn stream_error(ctx: &Ctx, kind: &str, message: String) -> Error {
    let lower = format!("{kind} {message}").to_lowercase();
    if too_long(&lower) {
        return err!(AiContextExceeded, ctx.model.clone()).detail(message);
    }
    match kind {
        "overloaded_error"
        | "rate_limit_error"
        | "rate_limit_exceeded"
        | "server_error"
        | "insufficient_quota"
        | "RESOURCE_EXHAUSTED"
        | "UNAVAILABLE" => err!(AiBusy, ctx.label.clone()).detail(message),
        "authentication_error" | "permission_error" | "invalid_api_key" | "PERMISSION_DENIED" | "UNAUTHENTICATED" => {
            err!(AiKeyRejected, ctx.label.clone()).detail(message)
        }
        _ => err!(AiProvider, ctx.host.clone()).detail(message),
    }
}

#[cfg(test)]
pub(crate) mod testing {
    use super::*;
    use crate::sse::SseDecoder;

    pub fn ctx(provider: Provider) -> Ctx {
        Ctx {
            provider,
            label: provider.label().into(),
            host: "service.test".into(),
            model: "modele".into(),
        }
    }

    /// Lit un flux enregistré en entier : évènements émis, ou l'erreur.
    pub fn run(parser: &mut dyn Parser, stream: &str) -> Result<Vec<StreamEvent>, Error> {
        let mut decoder = SseDecoder::default();
        let mut out = Vec::new();
        let mut events = decoder.push(stream.as_bytes());
        events.extend(decoder.finish());
        for event in &events {
            parser.event(event, &mut out)?;
        }
        parser.finish(&mut out)?;
        Ok(out)
    }

    pub fn text(events: &[StreamEvent]) -> String {
        events
            .iter()
            .filter_map(|e| match e {
                StreamEvent::Text { text } => Some(text.as_str()),
                _ => None,
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::testing::ctx;
    use super::*;
    use crate::ErrorCode;

    #[test]
    fn erreurs_http() {
        let anthropic = ctx(Provider::Anthropic);
        let code = |ctx: &Ctx, status, body: &str| http_error(ctx, status, body).code;
        assert_eq!(
            code(
                &anthropic,
                401,
                r#"{"type":"error","error":{"type":"authentication_error","message":"invalid x-api-key"}}"#
            ),
            ErrorCode::AiKeyRejected
        );
        assert_eq!(code(&anthropic, 529, ""), ErrorCode::AiBusy);
        assert_eq!(
            code(
                &anthropic,
                400,
                r#"{"type":"error","error":{"type":"invalid_request_error","message":"prompt is too long: 210000 tokens > 200000 maximum"}}"#
            ),
            ErrorCode::AiContextExceeded
        );
        assert_eq!(
            code(
                &anthropic,
                404,
                r#"{"type":"error","error":{"type":"not_found_error","message":"model: claude-inconnu"}}"#
            ),
            ErrorCode::AiModelMissing
        );
        let gemini = ctx(Provider::Gemini);
        assert_eq!(
            code(
                &gemini,
                400,
                r#"{"error":{"code":400,"message":"API key not valid.","status":"INVALID_ARGUMENT","details":[{"reason":"API_KEY_INVALID"}]}}"#
            ),
            ErrorCode::AiKeyRejected
        );
        let openai = ctx(Provider::Openai);
        assert_eq!(code(&openai, 500, ""), ErrorCode::AiProvider);
        assert_eq!(
            code(
                &openai,
                400,
                r#"{"error":{"message":"This model's maximum context length is 400000 tokens.","code":"context_length_exceeded"}}"#
            ),
            ErrorCode::AiContextExceeded
        );
        let error = http_error(&openai, 502, "<html>Bad gateway</html>");
        assert_eq!(error.detail.as_deref(), Some("502"));
        assert_eq!(error.subject.as_deref(), Some("service.test"));
    }

    #[test]
    fn erreurs_d_un_serveur_local() {
        let local = ctx(Provider::Local);
        let code = |status, body: &str| http_error(&local, status, body).code;
        // Ollama : modèle à télécharger ; LM Studio : modèle non chargé.
        let ollama = r#"{"error":{"message":"model \"qwen3\" not found, try pulling it first"}}"#;
        assert_eq!(code(404, ollama), ErrorCode::AiModelMissing);
        assert_eq!(code(400, r#"{"error":"No models loaded."}"#), ErrorCode::AiModelMissing);
        let long =
            r#"{"error":"The number of tokens to keep from the initial prompt is greater than the context length"}"#;
        assert_eq!(code(400, long), ErrorCode::AiContextExceeded);
        assert_eq!(code(500, "boom"), ErrorCode::AiProvider);
        assert_eq!(http_error(&local, 500, "boom").detail.as_deref(), Some("500 boom"));
        // Point d'accès compatible : clé personnelle refusée, limite.
        let compatible = ctx(Provider::Compatible);
        for status in [401, 403] {
            let error = http_error(&compatible, status, r#"{"message":"Unauthorized"}"#);
            assert_eq!(error.code, ErrorCode::AiKeyRejected);
        }
        assert_eq!(http_error(&compatible, 429, "").code, ErrorCode::AiBusy);
    }

    #[test]
    fn arguments_des_outils() {
        assert_eq!(arguments(""), serde_json::json!({}));
        assert_eq!(arguments(r#"{"a":1}"#), serde_json::json!({ "a": 1 }));
        assert_eq!(arguments("{\"a\":"), Value::String("{\"a\":".into()));
    }
}
