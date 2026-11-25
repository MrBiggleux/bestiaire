//! Connecteurs de la suite Bestiaire : passerelles entre une application et des services
//! externes (Jira, Confluence, GitHub, webhooks), sans Tauri et sans texte traduit.
//!
//! - [`Connector`] : manifeste (identité, permissions, actions décrites par un schéma JSON,
//!   exposables telles quelles à l'IA), `invoke`, réglages (`config` / `configure`, secrets
//!   masqués) ; [`ConnectorRegistry`] : connecteurs activés explicitement par l'utilisateur ;
//! - [`atlassian`] : sites, identifiants et hébergement communs à Jira et Confluence (Cloud ou
//!   Server / Data Center, **choisi par l'utilisateur**, jamais deviné d'après l'hôte) ;
//! - [`jira`] (lecture, détail, transitions, commentaires, assignation), [`confluence`]
//!   (listes, recherche, corps des pages en Markdown), [`webhook`] (JSON libre ou notification
//!   mise en forme pour Teams, Slack, Discord, Google Chat, Mattermost) ;
//! - [`markup`] : Markdown ↔ ADF et balisage wiki de Jira, stockage Confluence → Markdown ;
//! - [`github`] : github.com et GitHub Enterprise Server (jeton personnel ou connexion par
//!   code), issues, pull requests et revue, GitHub Actions et journaux, Projects v2 ; API
//!   typée ([`github::GitHubApi`]) ou connecteur du registre ([`GitHubConnector`]) ;
//! - [`status`] : état public des hébergeurs (GitHub, Bitbucket, Azure DevOps, GitLab.com),
//!   sans compte ni jeton ;
//! - [`credentials`] : secrets des réglages au trousseau (`bestiaire-secrets`) et reprise d'un
//!   jeton entre connecteurs d'un même compte (`ConnectorManifest::credentials_from`) ;
//! - [`Error`] : erreurs codées `{ code, subject?, detail? }` ([`ErrorCode`]).
//!
//! Réseau : un client `bestiaire-net` par connecteur (user agent de l'application, reprises
//! sur 429 / 503 avec `Retry-After`), limité à l'internet public ; un site Jira ou Confluence
//! du réseau local doit être déclaré comme tel (`localNetwork`).
//!
//! Sources : Inkoi `crates/notylus-connectors` (d5ddf2a) et Gitsune, branche
//! `claude/jolly-turing-klsrc2` (2bfee43) `src-tauri/src/jira.rs`, et ae9906a
//! `src-tauri/src/providers/github*.rs` pour GitHub. Corriger ici, puis monter
//! le sous-module dans chaque application (docs/KIT.md).

pub mod atlassian;
pub mod confluence;
mod connector;
pub mod credentials;
mod error;
pub mod github;
pub mod jira;
pub mod markup;
pub mod status;
#[cfg(test)]
mod testing;
pub mod webhook;

pub use confluence::ConfluenceConnector;
pub use connector::{
    ActionSpec, Connector, ConnectorInfo, ConnectorManifest, ConnectorRegistry, ConnectorUpdates, Host, Permission,
};
pub use error::{Error, ErrorCode, Result};
pub use github::GitHubConnector;
pub use jira::JiraConnector;
pub use webhook::WebhookConnector;

/// async-trait réexporté : les connecteurs des applications implémentent [`Connector`] avec la
/// même version.
pub use async_trait::async_trait;
