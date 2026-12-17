//! Erreurs codées, comme le reste du kit : un code stable que l'interface traduit, le sujet
//! (le programme lancé, le plus souvent) et un détail technique. Sérialisée telle quelle pour
//! Tauri : `{ code, subject?, detail? }`.

use std::fmt;

use serde::{Deserialize, Serialize};

/// Ce qui s'est mal passé, du point de vue de l'utilisateur.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ErrorCode {
    /// Pseudo-terminal impossible à ouvrir (ConPTY absent : Windows 10 1809 au moins).
    Pty,
    /// Programme introuvable ou impossible à lancer (sujet : le programme).
    Spawn,
    /// Écriture ou redimensionnement refusés par le pseudo-terminal.
    Io,
    /// Terminal déjà fermé (programme terminé ou session arrêtée).
    Closed,
}

impl ErrorCode {
    /// Nom du code tel qu'il est sérialisé.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pty => "pty",
            Self::Spawn => "spawn",
            Self::Io => "io",
            Self::Closed => "closed",
        }
    }
}

/// Erreur d'un terminal : code, sujet et détail technique.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Error {
    pub code: ErrorCode,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

pub type Result<T, E = Error> = std::result::Result<T, E>;

impl Error {
    pub fn new(code: ErrorCode) -> Self {
        Self {
            code,
            subject: None,
            detail: None,
        }
    }

    pub fn subject(mut self, subject: impl Into<String>) -> Self {
        let subject = subject.into();
        if !subject.is_empty() {
            self.subject = Some(subject);
        }
        self
    }

    pub fn detail(mut self, detail: impl fmt::Display) -> Self {
        let text = detail.to_string();
        if !text.trim().is_empty() {
            self.detail = Some(text.trim().to_string());
        }
        self
    }
}

impl From<ErrorCode> for Error {
    fn from(code: ErrorCode) -> Self {
        Self::new(code)
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code.as_str())?;
        if let Some(subject) = &self.subject {
            write!(f, " ({subject})")?;
        }
        if let Some(detail) = &self.detail {
            write!(f, ": {detail}")?;
        }
        Ok(())
    }
}

impl std::error::Error for Error {}
