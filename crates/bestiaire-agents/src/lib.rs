//! Agents de code locaux pilotés par une application de la suite : GitHub Copilot CLI par
//! l'Agent Client Protocol (`copilot --acp --stdio`) et Claude Code par son flux JSON
//! (`claude --input-format stream-json --output-format stream-json`, autorisations par le
//! protocole de contrôle, comme les Agent SDK). Sans Tauri et sans texte traduit.
//!
//! - [`AgentEvent`] : une seule forme pour les deux agents (texte, réflexion, appels d'outils
//!   avec leurs diffs, plan, demandes d'autorisation, fin de tour, erreurs codées) ;
//!   l'application l'affiche et l'enregistre telle quelle.
//! - [`AgentSession`] : un agent lancé dans un dossier (un worktree, de préférence), à qui
//!   l'on envoie des demandes ([`AgentSession::prompt`]), les réponses aux autorisations
//!   ([`AgentSession::respond`]), une interruption ([`AgentSession::cancel`]).
//! - [`status`] / [`program`] : CLI installée, sa version.
//!
//! Rien n'est autorisé d'office : chaque demande d'autorisation de l'agent remonte à
//! l'application, qui la montre à l'utilisateur. Les identifiants restent ceux des CLI
//! (`copilot login`, compte Claude) : l'application n'en voit aucun.

mod acp;
mod claude;
mod detect;
mod event;
mod session;

pub use detect::{AgentKind, AgentStatus, program, search_path, status};
pub use event::{
    AgentErrorCode, AgentEvent, FileDiff, PermissionKind, PermissionOption, PlanEntry, PlanStatus, ToolCall, ToolKind,
    ToolStatus,
};
pub use session::{AgentSession, StartOptions, start};

#[cfg(test)]
mod tests;
