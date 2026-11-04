//! Réseau commun de la suite Bestiaire : un seul client HTTP pour les connecteurs et les
//! hébergeurs (GitHub, Jira, Confluence, webhooks…).
//!
//! - [`ClientConfig`] / [`HttpClient`] : reqwest 0.13 avec rustls, user agent `Nom/version`
//!   ([`AppIdentity`]), délais, proxy du système ;
//! - [`ssrf`] : internet public seulement par défaut (adresses IP en clair, résolution DNS et
//!   redirections vérifiées), levée explicite pour un serveur du réseau local
//!   ([`ClientConfig::allow_local_network`]) ;
//! - [`RetryPolicy`] : nouvelles tentatives bornées, attente exponentielle, `Retry-After`
//!   respecté sur 429 / 503, requêtes idempotentes seulement par défaut ;
//! - [`Error`] : erreurs codées `{ code, subject?, detail? }` ([`ErrorCode`]), sans texte
//!   traduit : l'interface de chaque application traduit le code.
//!
//! Sources : Inkoi `crates/notylus-net` (d5ddf2a) pour la SSRF, Gitsune
//! `src-tauri/src/providers/mod.rs` (`client`, `check_status`, `net_error`) pour le client et
//! les erreurs. Corriger ici, puis monter le sous-module dans chaque application (docs/KIT.md).
//!
//! ```no_run
//! use bestiaire_net::{AppIdentity, ClientConfig, read_json};
//!
//! # async fn exemple() -> bestiaire_net::Result<()> {
//! let client = ClientConfig::new(AppIdentity::new("Gitsune", "0.4.0")).build()?;
//! let response = client.send(client.get("https://api.github.com/rate_limit")).await?;
//! let limits: serde_json::Value = read_json(response).await?;
//! # let _ = limits;
//! # Ok(())
//! # }
//! ```

mod client;
mod error;
mod retry;
pub mod ssrf;

pub use client::{AppIdentity, ClientConfig, HttpClient, is_idempotent, read_json};
pub use error::{Error, ErrorCode, Result, api_message, check_status, net_error, status_code};
pub use retry::{RetryPolicy, parse_retry_after};
pub use ssrf::Scope;

/// reqwest réexporté : les applications construisent leurs requêtes avec la même version.
pub use reqwest;
