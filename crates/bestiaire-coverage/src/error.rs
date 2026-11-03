//! Erreurs codées de la couverture, sur le modèle des autres crates du kit : un code stable que
//! l'interface de chaque application traduit, le sujet (le fichier du rapport) et un détail
//! technique éventuel. Sérialisée telle quelle pour Tauri : `{ code, subject?, detail? }`.

use std::fmt;

use serde::{Deserialize, Serialize};

/// Ce qui s'est mal passé, du point de vue de l'utilisateur.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ErrorCode {
    /// Rapport illisible dans son format (XML ou JSON invalide, élément racine inattendu) ;
    /// `subject` : le fichier, `detail` : l'erreur.
    InvalidReport,
    /// Contenu d'aucun format connu (ni Cobertura, ni OpenCover, ni LCOV, ni Istanbul) ;
    /// `subject` : le fichier.
    UnknownFormat,
    /// Fichier illisible ou impossible à écrire ; `subject` : son chemin, `detail` : l'erreur.
    Io,
}

impl ErrorCode {
    /// Nom du code tel qu'il est sérialisé (`invalidReport`…).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::InvalidReport => "invalidReport",
            Self::UnknownFormat => "unknownFormat",
            Self::Io => "io",
        }
    }

    /// Tous les codes, pour vérifier qu'une application les traduit tous.
    pub const ALL: [ErrorCode; 3] = [Self::InvalidReport, Self::UnknownFormat, Self::Io];
}

/// Erreur de lecture ou d'écriture d'un rapport : code, sujet et détail technique.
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
            self.detail = Some(text.trim().to_owned());
        }
        self
    }

    /// Rapport illisible : `detail` donne la raison.
    pub(crate) fn invalid(detail: impl fmt::Display) -> Self {
        Self::new(ErrorCode::InvalidReport).detail(detail)
    }

    pub fn is(&self, code: ErrorCode) -> bool {
        self.code == code
    }
}

impl From<ErrorCode> for Error {
    fn from(code: ErrorCode) -> Self {
        Self::new(code)
    }
}

impl std::error::Error for Error {}

/// Forme technique, pour les journaux et les tests (`invalidReport (coverage.xml) : …`) ;
/// l'interface traduit le code.
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code.as_str())?;
        if let Some(subject) = &self.subject {
            write!(f, " ({subject})")?;
        }
        if let Some(detail) = &self.detail {
            write!(f, " : {detail}")?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serialisation() {
        let error = Error::new(ErrorCode::InvalidReport)
            .subject("coverage.xml")
            .detail("  balise fermante attendue  ");
        assert_eq!(
            serde_json::to_value(&error).unwrap(),
            serde_json::json!({ "code": "invalidReport", "subject": "coverage.xml", "detail": "balise fermante attendue" })
        );
        assert_eq!(
            error.to_string(),
            "invalidReport (coverage.xml) : balise fermante attendue"
        );
        for code in ErrorCode::ALL {
            assert_eq!(serde_json::to_value(code).unwrap(), code.as_str());
        }
    }
}
