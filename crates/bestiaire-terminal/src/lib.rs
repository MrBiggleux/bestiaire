//! Terminaux des applications de la suite Bestiaire (docs/KIT.md) : un programme lancé dans
//! un pseudo-terminal (ConPTY sous Windows, pty sous macOS et Linux, par `portable-pty`), sa
//! sortie remise au fil de l'eau, son entrée et sa taille réglées par l'application.
//!
//! - [`Terminal::spawn`] : lance une [`Command`] ; les [`Event`] arrivent sur un autre fil
//!   (sortie, invite reconnue, fin) ; [`Terminal::write`], [`Terminal::resize`],
//!   [`Terminal::kill`].
//! - [`Prompt`] : secret écrit quand le programme le demande (`Enter password:`), jamais sur
//!   la ligne de commande ni renvoyé à l'interface.
//! - [`Terminals`] : terminaux ouverts d'une application, par identifiant.
//! - [`shells`] : interpréteurs du système et recherche d'un programme dans le `PATH`.
//!
//! Aucun texte : erreurs codées ([`ErrorCode`]). Les profils propres à une application
//! (outils d'une base de données…) restent chez elle.

mod error;
mod prompt;
mod registry;
pub mod shells;
mod terminal;

pub use error::{Error, ErrorCode, Result};
pub use prompt::Prompt;
pub use registry::Terminals;
pub use shells::{Shell, system_shells};
pub use terminal::{Command, Event, ExitStatus, Size, Terminal};
