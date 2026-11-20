//! Couche IA commune de la suite Bestiaire, sans Tauri ni texte traduit.
//!
//! Reprise des quatre copies « corriger ensemble » (Gitsune `src-tauri/src/ai.rs` et
//! `copilot.rs`, Loginu et Makeneko `ai.rs`, `copilot.rs`, `assist.rs`, Inkoi
//! `crates/bestiaire-ai`), complétée des appels d'outils, des conversations et de reprises plus
//! sûres. Comparaison des copies : `docs/ai-comparaison.md` ; adoption par chaque application :
//! section « bestiaire-ai » de `docs/KIT.md`.
//!
//! - Fournisseurs ([`Provider`]) : Claude (API Messages), OpenAI (API Responses), Gemini (API
//!   Gemini) en HTTP direct ; GitHub Copilot par la CLI de l'utilisateur ([`copilot`]) ; modèle
//!   local et point d'accès compatible OpenAI (API Chat Completions). Catalogue des modèles
//!   ([`CATALOG`], copié dans `@bestiaire/ai`) et listes lues chez le service
//!   ([`AiClient::models`]).
//! - Flux SSE annulables ([`AiClient::stream`], [`Cancel`], [`AiJobs`]) : texte et appels
//!   d'outils au fur et à mesure ([`StreamEvent`]), reprises sur 429 / 503 / 529 avant le flux
//!   (`bestiaire-net`, `Retry-After` respecté), flux coupé signalé.
//! - Outils ([`Tool`], [`ToolCall`], [`ToolResult`]) : déclarés à chaque API dans sa forme ;
//!   l'application les exécute et renvoie leurs résultats dans la conversation.
//! - Clés au trousseau par `bestiaire-secrets` (`ai:<fournisseur>`), règle du poste
//!   ([`Policy`]), aiguillage complet : [`Ai`].
//! - Consignes : outils communs ([`prompt`]) ; les consignes elles-mêmes restent dans chaque
//!   application.
//! - Masquage des secrets avant l'envoi : [`redact()`], [`Redactor`] (même lecture que
//!   `redact` de `@bestiaire/ai`).
//!
//! ```no_run
//! use std::sync::Arc;
//!
//! use bestiaire_ai::{Ai, AiClient, Policy, Prompt, Provider, Target};
//! use bestiaire_net::AppIdentity;
//! use bestiaire_secrets::KeyringStore;
//!
//! # async fn exemple() -> bestiaire_ai::Result<()> {
//! let client = AiClient::new(AppIdentity::new("Loginu", "0.4.0"))?;
//! let ai = Ai::new(client, Arc::new(KeyringStore::new("loginu"))).with_policy(Policy::from_env("LOGINU_AI"));
//! let target = Target::new(Provider::Anthropic, "claude-haiku-5-5");
//! let prompt = Prompt::new("You explain log events.", "<event>…</event>");
//! let text = ai.complete("op-1", &target, &prompt, |chunk| print!("{chunk}")).await?;
//! # let _ = text;
//! # Ok(())
//! # }
//! ```

mod cancel;
mod client;
pub mod copilot;
mod error;
mod message;
pub mod prompt;
mod provider;
mod redact;
mod service;
pub mod sse;
mod transcribe;
mod wire;

pub use cancel::{AiJobs, Cancel};
pub use client::{AiClient, Target, Timeouts, local_endpoint};
pub use error::{Error, ErrorCode, Result};
pub use message::{
    AiText, Effort, Message, Part, Prompt, Reply, Request, Role, StopReason, StreamEvent, Tool, ToolCall, ToolResult,
    Usage,
};
pub use prompt::AiOptions;
pub use provider::{
    CATALOG, COMPATIBLE_EXAMPLES, COPILOT_AUTO, COPILOT_INSTALL_URL, DEFAULT_BUDGET, KnownModel, LOCAL_BUDGET,
    LOCAL_SERVERS, LocalServer, Provider, ProviderInfo, Tier, catalog_json,
};
pub use redact::{MASK, MIN_LENGTH, Redactor, redact, url_credentials};
pub use service::{Ai, KeyStatus, Policy};
pub use transcribe::{Audio, MAX_AUDIO, Segment, TRANSCRIPTION_MODEL, Transcription};

/// Réexportés : les applications construisent leur client et leur trousseau avec les mêmes
/// versions.
pub use bestiaire_net::{AppIdentity, RetryPolicy};
pub use bestiaire_secrets::SecretStore;
