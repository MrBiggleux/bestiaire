//! Contrat d'une demande : conversation (messages, appels et résultats d'outils), outils
//! proposés au modèle, évènements du flux et réponse. Indépendant du fournisseur : chaque API
//! a sa traduction dans `wire/`.
//!
//! [`Prompt`] (consigne + un message, comme dans Gitsune, Loginu, Makeneko et Inkoi) reste la
//! forme courte : `Request::from(&prompt)`.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Effort de réflexion demandé : `low` pour les tâches courtes (message de commit), plus pour
/// une relecture.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Effort {
    Low,
    #[default]
    Medium,
    High,
}

impl Effort {
    pub fn as_str(self) -> &'static str {
        match self {
            Effort::Low => "low",
            Effort::Medium => "medium",
            Effort::High => "high",
        }
    }
}

/// Demande en une consigne et un message, la forme des aides des applications.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Prompt {
    pub system: String,
    pub user: String,
    pub max_tokens: u32,
    #[serde(default)]
    pub effort: Effort,
}

impl Prompt {
    /// Consigne et message ; 4 000 jetons au plus, effort moyen.
    pub fn new(system: impl Into<String>, user: impl Into<String>) -> Self {
        Self {
            system: system.into(),
            user: user.into(),
            max_tokens: 4000,
            effort: Effort::Medium,
        }
    }

    pub fn max_tokens(mut self, max_tokens: u32) -> Self {
        self.max_tokens = max_tokens;
        self
    }

    pub fn effort(mut self, effort: Effort) -> Self {
        self.effort = effort;
        self
    }
}

/// Auteur d'un message. Les résultats d'outils sont dans un message `user` (comme l'API
/// d'Anthropic) ; chaque API les place à sa façon.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    User,
    Assistant,
}

/// Appel d'outil demandé par le modèle.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolCall {
    /// Identifiant de l'appel, à rendre avec son résultat (inventé pour Gemini, qui n'en a pas).
    pub id: String,
    pub name: String,
    /// Arguments (objet JSON ; `{}` si le modèle n'en a écrit aucun, la chaîne reçue s'ils
    /// sont illisibles).
    pub arguments: Value,
    /// Signature opaque de la réflexion (Gemini, `thoughtSignature`), à renvoyer telle quelle
    /// avec l'appel au tour suivant.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signature: Option<String>,
}

/// Résultat d'un outil, rendu au modèle.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolResult {
    /// Identifiant de l'appel ([`ToolCall::id`]).
    pub id: String,
    /// Nom de l'outil (exigé par Gemini).
    pub name: String,
    /// Texte du résultat (JSON ou texte libre), masqué par l'application s'il le faut.
    pub content: String,
    /// L'outil a échoué : `content` explique pourquoi.
    #[serde(default)]
    pub is_error: bool,
}

/// Morceau d'un message.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Part {
    Text { text: String },
    ToolCall(ToolCall),
    ToolResult(ToolResult),
}

/// Message de la conversation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Message {
    pub role: Role,
    pub content: Vec<Part>,
}

impl Message {
    pub fn user(text: impl Into<String>) -> Self {
        Self {
            role: Role::User,
            content: vec![Part::Text { text: text.into() }],
        }
    }

    pub fn assistant(text: impl Into<String>) -> Self {
        Self {
            role: Role::Assistant,
            content: vec![Part::Text { text: text.into() }],
        }
    }

    /// Résultats d'outils, à envoyer après la réponse qui les a demandés.
    pub fn tool_results(results: impl IntoIterator<Item = ToolResult>) -> Self {
        Self {
            role: Role::User,
            content: results.into_iter().map(Part::ToolResult).collect(),
        }
    }

    /// Texte du message, morceaux mis bout à bout.
    pub fn text(&self) -> String {
        self.content
            .iter()
            .filter_map(|p| match p {
                Part::Text { text } => Some(text.as_str()),
                _ => None,
            })
            .collect()
    }

    pub(crate) fn tool_calls(&self) -> impl Iterator<Item = &ToolCall> {
        self.content.iter().filter_map(|p| match p {
            Part::ToolCall(call) => Some(call),
            _ => None,
        })
    }

    pub(crate) fn tool_results_iter(&self) -> impl Iterator<Item = &ToolResult> {
        self.content.iter().filter_map(|p| match p {
            Part::ToolResult(result) => Some(result),
            _ => None,
        })
    }
}

/// Outil proposé au modèle : nom, description et paramètres en JSON Schema.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Tool {
    pub name: String,
    pub description: String,
    /// JSON Schema des arguments (`{"type": "object", "properties": {…}}`).
    pub input_schema: Value,
}

/// Demande complète : consigne, conversation, outils, longueur et effort.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Request {
    #[serde(default)]
    pub system: String,
    pub messages: Vec<Message>,
    #[serde(default)]
    pub tools: Vec<Tool>,
    pub max_tokens: u32,
    #[serde(default)]
    pub effort: Effort,
}

impl From<&Prompt> for Request {
    fn from(prompt: &Prompt) -> Self {
        Request {
            system: prompt.system.clone(),
            messages: vec![Message::user(prompt.user.clone())],
            tools: Vec::new(),
            max_tokens: prompt.max_tokens,
            effort: prompt.effort,
        }
    }
}

impl From<Prompt> for Request {
    fn from(prompt: Prompt) -> Self {
        Request::from(&prompt)
    }
}

/// Évènement du flux, transmis à l'interface au fur et à mesure.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum StreamEvent {
    /// Texte à ajouter à la réponse.
    Text { text: String },
    /// Le modèle commence un appel d'outil (ses arguments arrivent ensuite).
    ToolCallStart { id: String, name: String },
    /// Appel d'outil complet.
    ToolCall(ToolCall),
}

/// Raison de la fin de la réponse.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum StopReason {
    /// Réponse finie.
    #[default]
    End,
    /// Longueur maximale atteinte : la réponse est coupée.
    MaxTokens,
    /// Le modèle attend le résultat de ses appels d'outils.
    ToolUse,
    /// Interrompue par l'utilisateur.
    Cancelled,
}

/// Jetons comptés par le service (quand il les donne).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Usage {
    pub input_tokens: u64,
    pub output_tokens: u64,
}

/// Réponse complète (ou son début, si elle a été interrompue).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Reply {
    pub text: String,
    #[serde(default)]
    pub tool_calls: Vec<ToolCall>,
    #[serde(default)]
    pub stop: StopReason,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub usage: Option<Usage>,
    /// Interrompue par l'utilisateur : le texte déjà reçu est gardé.
    #[serde(default)]
    pub cancelled: bool,
}

impl Reply {
    /// Message de l'assistant, à ajouter à la conversation (texte puis appels d'outils).
    pub fn message(&self) -> Message {
        let mut content = Vec::new();
        if !self.text.is_empty() {
            content.push(Part::Text {
                text: self.text.clone(),
            });
        }
        content.extend(self.tool_calls.iter().cloned().map(Part::ToolCall));
        Message {
            role: Role::Assistant,
            content,
        }
    }

    pub(crate) fn cancelled() -> Self {
        Reply {
            stop: StopReason::Cancelled,
            cancelled: true,
            ..Reply::default()
        }
    }
}

/// Texte reçu, et s'il a été interrompu par l'utilisateur : réponse des aides des
/// applications (même forme que dans Gitsune, Loginu, Makeneko et Inkoi).
#[derive(Debug, Default, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AiText {
    pub text: String,
    pub cancelled: bool,
}

impl From<Reply> for AiText {
    fn from(reply: Reply) -> Self {
        AiText {
            text: reply.text,
            cancelled: reply.cancelled,
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn serialisation_du_contrat() {
        let call = ToolCall {
            id: "t1".into(),
            name: "read_file".into(),
            arguments: json!({ "path": "a.cs" }),
            signature: None,
        };
        assert_eq!(
            serde_json::to_value(Part::ToolCall(call.clone())).unwrap(),
            json!({ "type": "toolCall", "id": "t1", "name": "read_file", "arguments": { "path": "a.cs" } })
        );
        assert_eq!(
            serde_json::to_value(StreamEvent::Text { text: "a".into() }).unwrap(),
            json!({ "type": "text", "text": "a" })
        );
        let request: Request = serde_json::from_value(json!({
            "messages": [
                { "role": "user", "content": [{ "type": "text", "text": "Bonjour" }] },
                { "role": "assistant", "content": [{ "type": "toolCall", "id": "t1", "name": "read_file", "arguments": {} }] },
                { "role": "user", "content": [{ "type": "toolResult", "id": "t1", "name": "read_file", "content": "…" }] }
            ],
            "tools": [{ "name": "read_file", "description": "Lit un fichier", "inputSchema": { "type": "object" } }],
            "maxTokens": 100
        }))
        .unwrap();
        assert_eq!(request.effort, Effort::Medium);
        assert_eq!(request.messages[2].tool_results_iter().count(), 1);
        assert_eq!(serde_json::to_value(StopReason::MaxTokens).unwrap(), "max-tokens");
    }

    #[test]
    fn message_de_la_reponse() {
        let reply = Reply {
            text: "Je lis le fichier.".into(),
            tool_calls: vec![ToolCall {
                id: "t1".into(),
                name: "read_file".into(),
                arguments: json!({}),
                signature: None,
            }],
            stop: StopReason::ToolUse,
            ..Reply::default()
        };
        let message = reply.message();
        assert_eq!(message.role, Role::Assistant);
        assert_eq!(message.text(), "Je lis le fichier.");
        assert_eq!(message.tool_calls().count(), 1);
        let prompt = Prompt::new("s", "u").max_tokens(10).effort(Effort::Low);
        let request = Request::from(&prompt);
        assert_eq!((request.max_tokens, request.effort), (10, Effort::Low));
        assert_eq!(request.messages, vec![Message::user("u")]);
    }
}
