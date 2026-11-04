//! Erreurs codées de la couche IA, sur le modèle des autres crates du kit : un code stable que
//! l'interface de chaque application traduit, le sujet (fournisseur, modèle, adresse) et un
//! détail technique. Sérialisée telle quelle pour Tauri : `{ code, subject?, detail? }`.
//!
//! Noms repris de Gitsune et d'Inkoi (`aiKeyRejected`, `aiBusy`…) pour que les traductions
//! existantes servent telles quelles ; `aiProvider` (Loginu, Makeneko) remplace `providerApi`
//! (Gitsune, Inkoi), `processFailed` (Makeneko) remplace `commandFailed` et `internal`
//! remplace `task`.

use std::fmt;

use serde::{Deserialize, Serialize};

/// Ce qui s'est mal passé, du point de vue de l'utilisateur.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ErrorCode {
    /// Aides IA désactivées par la règle du poste ; `subject` : la variable (`LOGINU_AI`).
    AiDisabled,
    /// Aucune clé enregistrée ; `subject` : le fournisseur.
    AiKeyMissing,
    /// Clé refusée ; `subject` : le fournisseur ou l'hôte du point d'accès.
    AiKeyRejected,
    /// Trousseau du système indisponible ; `detail` : l'erreur.
    AiKeystore,
    /// Service saturé, limite de débit ou quota ; `subject` : le fournisseur ou l'hôte.
    AiBusy,
    /// Demande trop longue pour le modèle ; `subject` : le modèle.
    AiContextExceeded,
    /// Modèle inconnu du service ou absent du serveur ; `subject` : le modèle.
    AiModelMissing,
    /// Serveur local arrêté ou adresse invalide ; `subject` : l'adresse.
    AiServerUnreachable,
    /// Réponse refusée par le modèle ; `subject` : la catégorie (`cyber`, `SAFETY`…).
    AiRefused,
    /// Autre erreur du service, ou réponse illisible ; `subject` : l'hôte.
    AiProvider,
    /// Demande impossible : paramètre absent ou non pris en charge par le fournisseur ;
    /// `subject` : le paramètre (`model`, `tools`, `endpoint`), `detail` : le fournisseur.
    InvalidInput,
    /// GitHub Copilot CLI introuvable.
    CopilotMissing,
    /// Copilot CLI n'est connectée à aucun compte, ou son jeton est refusé.
    CopilotLogin,
    /// Programme externe impossible à lancer ou en échec ; `subject` : la commande.
    ProcessFailed,
    /// Lecture ou écriture d'un fichier (dossier de travail de Copilot CLI).
    Io,
    /// Tâche interrompue (fil de travail arrêté).
    Internal,
    /* Réseau (mêmes codes que `bestiaire-net`, `subject` : l'hôte) */
    InvalidUrl,
    /// Adresse locale ou privée refusée (protection contre la SSRF).
    Blocked,
    Timeout,
    Network,
}

impl ErrorCode {
    /// Nom du code tel qu'il est sérialisé (`aiKeyRejected`…).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::AiDisabled => "aiDisabled",
            Self::AiKeyMissing => "aiKeyMissing",
            Self::AiKeyRejected => "aiKeyRejected",
            Self::AiKeystore => "aiKeystore",
            Self::AiBusy => "aiBusy",
            Self::AiContextExceeded => "aiContextExceeded",
            Self::AiModelMissing => "aiModelMissing",
            Self::AiServerUnreachable => "aiServerUnreachable",
            Self::AiRefused => "aiRefused",
            Self::AiProvider => "aiProvider",
            Self::InvalidInput => "invalidInput",
            Self::CopilotMissing => "copilotMissing",
            Self::CopilotLogin => "copilotLogin",
            Self::ProcessFailed => "processFailed",
            Self::Io => "io",
            Self::Internal => "internal",
            Self::InvalidUrl => "invalidUrl",
            Self::Blocked => "blocked",
            Self::Timeout => "timeout",
            Self::Network => "network",
        }
    }

    /// Tous les codes, pour vérifier qu'une application les traduit tous.
    pub const ALL: [ErrorCode; 20] = [
        Self::AiDisabled,
        Self::AiKeyMissing,
        Self::AiKeyRejected,
        Self::AiKeystore,
        Self::AiBusy,
        Self::AiContextExceeded,
        Self::AiModelMissing,
        Self::AiServerUnreachable,
        Self::AiRefused,
        Self::AiProvider,
        Self::InvalidInput,
        Self::CopilotMissing,
        Self::CopilotLogin,
        Self::ProcessFailed,
        Self::Io,
        Self::Internal,
        Self::InvalidUrl,
        Self::Blocked,
        Self::Timeout,
        Self::Network,
    ];
}

/// Erreur d'une demande : code, sujet et détail technique.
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

    /// Sujet du message (ignoré s'il est vide).
    pub fn subject(mut self, subject: impl Into<String>) -> Self {
        let subject = subject.into();
        if !subject.is_empty() {
            self.subject = Some(subject);
        }
        self
    }

    /// Détail technique (ignoré s'il est vide).
    pub fn detail(mut self, detail: impl fmt::Display) -> Self {
        let text = detail.to_string();
        if !text.trim().is_empty() {
            self.detail = Some(text.trim().to_owned());
        }
        self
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

/// Erreur de transport de `bestiaire-net` : les codes du réseau gardés, les refus HTTP
/// rapportés à l'IA (jeton refusé : clé refusée, limite : service saturé).
impl From<bestiaire_net::Error> for Error {
    fn from(e: bestiaire_net::Error) -> Self {
        use bestiaire_net::ErrorCode as Net;
        let code = match e.code {
            Net::InvalidUrl => ErrorCode::InvalidUrl,
            Net::Blocked => ErrorCode::Blocked,
            Net::Timeout => ErrorCode::Timeout,
            Net::Network => ErrorCode::Network,
            Net::TokenRejected | Net::Forbidden => ErrorCode::AiKeyRejected,
            Net::RateLimited => ErrorCode::AiBusy,
            Net::NotFound | Net::Api => ErrorCode::AiProvider,
        };
        Error {
            code,
            subject: e.subject,
            detail: e.detail,
        }
    }
}

/// Trousseau indisponible (`bestiaire-secrets`).
impl From<bestiaire_secrets::SecretError> for Error {
    fn from(e: bestiaire_secrets::SecretError) -> Self {
        Error::new(ErrorCode::AiKeystore).detail(e)
    }
}

impl std::error::Error for Error {}

/// Forme technique, pour les journaux et les tests (`aiBusy (Claude) : 529`) ; l'interface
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
        let e = err!(AiBusy, "Claude").detail("529");
        assert_eq!(
            serde_json::to_value(&e).unwrap(),
            serde_json::json!({ "code": "aiBusy", "subject": "Claude", "detail": "529" })
        );
        assert_eq!(e.to_string(), "aiBusy (Claude) : 529");
        for code in ErrorCode::ALL {
            assert_eq!(serde_json::to_value(code).unwrap(), code.as_str());
        }
    }

    /// `@bestiaire/ai` connaît tous les codes (`AI_ERROR_CODES`).
    #[test]
    fn codes_connus_de_l_interface() {
        let types = include_str!("../../../packages/ai/src/types.ts");
        for code in ErrorCode::ALL {
            assert!(types.contains(&format!("'{}'", code.as_str())), "{code:?}");
        }
    }

    #[test]
    fn erreurs_du_reseau() {
        let net = bestiaire_net::Error::new(bestiaire_net::ErrorCode::RateLimited).subject("api.openai.com");
        let e = Error::from(net);
        assert_eq!(
            (e.code, e.subject.as_deref()),
            (ErrorCode::AiBusy, Some("api.openai.com"))
        );
        let e = Error::from(bestiaire_net::Error::new(bestiaire_net::ErrorCode::Blocked));
        assert_eq!(e.code, ErrorCode::Blocked);
    }
}
