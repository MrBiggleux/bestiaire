//! Événements d'un agent, communs à Copilot CLI (ACP) et Claude Code : l'application les
//! affiche et les enregistre tels quels (sérialisés en camelCase, `type` en kebab-case).

use serde::{Deserialize, Serialize};

/// Ce que l'agent fait savoir, au fil de la session.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "kebab-case", rename_all_fields = "camelCase")]
pub enum AgentEvent {
    /// Session ouverte (`resumed` : reprise d'une session précédente de l'agent).
    Ready { session_id: String, resumed: bool },
    /// Morceau de la réponse (Markdown), à ajouter au précédent.
    Message { text: String },
    /// Morceau de réflexion de l'agent, à ajouter au précédent.
    Thought { text: String },
    /// Appel d'outil, nouveau ou mis à jour (les champs absents ne changent pas).
    Tool(ToolCall),
    /// Plan de l'agent (remplace le précédent).
    Plan { entries: Vec<PlanEntry> },
    /// L'agent demande l'autorisation d'agir ; réponse par [`crate::AgentSession::respond`].
    Permission {
        request_id: String,
        tool_call_id: Option<String>,
        title: String,
        /// Commande, fichier ou adresse visés, tels quels.
        detail: Option<String>,
        diffs: Vec<FileDiff>,
        options: Vec<PermissionOption>,
    },
    /// Demande d'autorisation retirée par l'agent (tour interrompu).
    PermissionCancelled { request_id: String },
    /// Fin d'un tour : `stopReason` de l'agent (`end_turn`, `cancelled`, `max_tokens`,
    /// `refusal`, `error`…), coût s'il est connu.
    TurnEnded { stop_reason: String, cost_usd: Option<f64> },
    /// Erreur codée (rien de traduit) ; `detail` : message de l'agent ou de son processus.
    Error {
        code: AgentErrorCode,
        detail: Option<String>,
    },
    /// Processus de l'agent terminé (`code` : sa sortie, si connue).
    Exited { code: Option<i32> },
}

/// Erreurs d'un agent, codées : chaque application les traduit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AgentErrorCode {
    /// CLI introuvable.
    NotInstalled,
    /// Le processus n'a pas pu être lancé.
    SpawnFailed,
    /// Connexion de la CLI à faire (`copilot login`, compte Claude).
    AuthRequired,
    /// Réponse illisible ou inattendue de l'agent.
    Protocol,
    /// Erreur rapportée par l'agent (son message en détail).
    Agent,
    /// Processus terminé de façon inattendue (fin de sa sortie d'erreur en détail).
    Exited,
}

/// Appel d'outil de l'agent (lecture, modification, commande…).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolCall {
    pub id: String,
    pub title: Option<String>,
    pub kind: Option<ToolKind>,
    pub status: Option<ToolStatus>,
    /// Commande, fichier, motif ou adresse, tels quels.
    pub detail: Option<String>,
    /// Modifications de fichiers proposées ou faites.
    pub diffs: Option<Vec<FileDiff>>,
    /// Sortie (coupée), quand l'outil en a une.
    pub output: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ToolKind {
    Read,
    Edit,
    Delete,
    Move,
    Search,
    Execute,
    Think,
    Fetch,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ToolStatus {
    Pending,
    InProgress,
    Completed,
    Failed,
}

/// Modification d'un fichier : `oldText` absent pour un fichier nouveau.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileDiff {
    pub path: String,
    pub old_text: Option<String>,
    pub new_text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanEntry {
    pub content: String,
    pub status: PlanStatus,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlanStatus {
    Pending,
    InProgress,
    Completed,
}

/// Choix proposé pour une autorisation ; l'application le traduit d'après `kind` (`name` :
/// libellé de l'agent, en anglais).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PermissionOption {
    pub id: String,
    pub kind: PermissionKind,
    pub name: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PermissionKind {
    AllowOnce,
    AllowAlways,
    RejectOnce,
    RejectAlways,
}

/// Coupe un texte à `max` caractères (sorties d'outils), sur une limite de caractère.
pub(crate) fn clip(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_string();
    }
    let mut out: String = text.chars().take(max).collect();
    out.push('…');
    out
}
