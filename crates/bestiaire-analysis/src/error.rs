//! Erreurs codées des analyses, sur le modèle de `bestiaire-net` et `bestiaire-connectors` : un
//! code stable que l'interface de chaque application traduit, le sujet (fichier, projet,
//! serveur…) et un détail technique éventuel. Sérialisée telle quelle pour Tauri :
//! `{ code, subject?, detail? }`.

use std::fmt;

use serde::{Deserialize, Serialize};

/// Ce qui s'est mal passé, du point de vue de l'utilisateur.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ErrorCode {
    /// Paramètre absent ou invalide ; `subject` : son nom, `detail` : la valeur reçue.
    InvalidInput,
    /// Fichier SARIF illisible (pas du JSON, pas de liste `runs`) ; `detail` : l'erreur.
    InvalidSarif,
    /// Sortie d'un outil illisible (`codeql version`…) ; `subject` : la commande.
    UnexpectedOutput,
    /* SonarQube / SonarCloud */
    /// Projet inconnu du serveur, ou invisible pour ce jeton ; `subject` : sa clé.
    ProjectNotFound,
    /// Issue ou hotspot inconnu ; `subject` : sa clé.
    IssueNotFound,
    /// Tâche d'analyse du serveur (`api/ce/task`) pas terminée dans le délai ; `subject` : son
    /// identifiant, `detail` : son dernier état.
    TaskTimeout,
    /// Réponse illisible ou incomplète ; `subject` : le serveur.
    UnexpectedResponse,
    /* Réseau (mêmes codes que `bestiaire-net`, `subject` : le serveur) */
    InvalidUrl,
    /// Adresse locale ou privée refusée : pour un serveur du réseau local, le déclarer comme tel
    /// (`localNetwork`).
    Blocked,
    Timeout,
    Network,
    /// 401 : jeton refusé (SonarQube antérieur à la 10 : authentification `basic`).
    TokenRejected,
    /// 403 : jeton valide sans le droit demandé (« Browse », « Administer Issues »…).
    Forbidden,
    NotFound,
    RateLimited,
    /// Toute autre réponse en erreur ; `detail` : le statut et le message de l'API.
    Api,
}

impl ErrorCode {
    /// Nom du code tel qu'il est sérialisé (`projectNotFound`…).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::InvalidInput => "invalidInput",
            Self::InvalidSarif => "invalidSarif",
            Self::UnexpectedOutput => "unexpectedOutput",
            Self::ProjectNotFound => "projectNotFound",
            Self::IssueNotFound => "issueNotFound",
            Self::TaskTimeout => "taskTimeout",
            Self::UnexpectedResponse => "unexpectedResponse",
            Self::InvalidUrl => "invalidUrl",
            Self::Blocked => "blocked",
            Self::Timeout => "timeout",
            Self::Network => "network",
            Self::TokenRejected => "tokenRejected",
            Self::Forbidden => "forbidden",
            Self::NotFound => "notFound",
            Self::RateLimited => "rateLimited",
            Self::Api => "api",
        }
    }

    /// Tous les codes, pour vérifier qu'une application les traduit tous.
    pub const ALL: [ErrorCode; 16] = [
        Self::InvalidInput,
        Self::InvalidSarif,
        Self::UnexpectedOutput,
        Self::ProjectNotFound,
        Self::IssueNotFound,
        Self::TaskTimeout,
        Self::UnexpectedResponse,
        Self::InvalidUrl,
        Self::Blocked,
        Self::Timeout,
        Self::Network,
        Self::TokenRejected,
        Self::Forbidden,
        Self::NotFound,
        Self::RateLimited,
        Self::Api,
    ];
}

/// Erreur d'une analyse : code, sujet et détail technique.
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

    /// Paramètre `name` absent ou invalide.
    pub fn invalid_input(name: impl Into<String>) -> Self {
        Self::new(ErrorCode::InvalidInput).subject(name)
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

/// Erreur réseau de `bestiaire-net` : même code, même sujet (l'hôte), même détail.
impl From<bestiaire_net::Error> for Error {
    fn from(e: bestiaire_net::Error) -> Self {
        use bestiaire_net::ErrorCode as Net;
        let code = match e.code {
            Net::InvalidUrl => ErrorCode::InvalidUrl,
            Net::Blocked => ErrorCode::Blocked,
            Net::Timeout => ErrorCode::Timeout,
            Net::Network => ErrorCode::Network,
            Net::TokenRejected => ErrorCode::TokenRejected,
            Net::Forbidden => ErrorCode::Forbidden,
            Net::NotFound => ErrorCode::NotFound,
            Net::RateLimited => ErrorCode::RateLimited,
            Net::Api => ErrorCode::Api,
        };
        Error {
            code,
            subject: e.subject,
            detail: e.detail,
        }
    }
}

impl std::error::Error for Error {}

/// Forme technique, pour les journaux et les tests (`projectNotFound (acme:api)`) ; l'interface
/// traduit le code.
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

/// Construit une erreur : `err!(Code)` ou `err!(Code, sujet)`.
macro_rules! err {
    ($code:ident) => {
        $crate::Error::new($crate::ErrorCode::$code)
    };
    ($code:ident, $subject:expr) => {
        $crate::Error::new($crate::ErrorCode::$code).subject($subject)
    };
}
pub(crate) use err;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serialisation() {
        let e = err!(ProjectNotFound, "acme:api").detail("404 Component key 'acme:api' not found");
        assert_eq!(
            serde_json::to_value(&e).unwrap(),
            serde_json::json!({
                "code": "projectNotFound", "subject": "acme:api", "detail": "404 Component key 'acme:api' not found"
            })
        );
        assert_eq!(
            e.to_string(),
            "projectNotFound (acme:api) : 404 Component key 'acme:api' not found"
        );
        for code in ErrorCode::ALL {
            assert_eq!(serde_json::to_value(code).unwrap(), code.as_str());
        }
    }

    #[test]
    fn erreurs_reseau_converties() {
        let net = bestiaire_net::Error::new(bestiaire_net::ErrorCode::TokenRejected)
            .subject("sonar.acme.fr")
            .detail("401");
        let e: Error = net.into();
        assert_eq!(e.to_string(), "tokenRejected (sonar.acme.fr) : 401");
    }
}
