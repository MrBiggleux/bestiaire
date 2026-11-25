//! Erreurs codées des connecteurs, sur le modèle de `bestiaire-net` : un code stable que
//! l'interface de chaque application traduit, le sujet concerné (connecteur, site, clé de
//! ticket, adresse…) et un détail technique éventuel. Aucune phrase dans le moteur. Sérialisée
//! telle quelle pour Tauri : `{ code, subject?, detail? }`.

use std::fmt;

use serde::{Deserialize, Serialize};

/// Ce qui s'est mal passé, du point de vue de l'utilisateur.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ErrorCode {
    /* Registre */
    /// `subject` : l'identifiant du connecteur.
    UnknownConnector,
    /// Connecteur pas encore activé par l'utilisateur ; `subject` : son identifiant.
    Disabled,
    /// `subject` : l'action demandée.
    UnknownAction,
    /// Le connecteur n'a pas de réglages ; `subject` : son identifiant.
    NotConfigurable,
    /// Paramètre absent ou invalide ; `subject` : son nom (`key`, `jql`, `since`…), `detail` :
    /// la valeur reçue ou l'erreur de lecture. Transition Jira : `transitionId` (plus possible
    /// depuis le statut du ticket, `detail` : l'identifiant) ou `fields` (champs obligatoires
    /// de son écran, que le kit ne remplit pas ; `detail` : leurs identifiants).
    InvalidInput,
    /// Opération longue annulée par l'utilisateur.
    Cancelled,
    /* Sites (Jira, Confluence) et comptes GitHub */
    /// Aucun site (ou compte GitHub) configuré ; `subject` : le connecteur (`jira`, `github`…).
    NoSite,
    /// `subject` : l'identifiant de site demandé.
    UnknownSite,
    /// Adresse d'un site que l'utilisateur n'a pas ajouté ; `subject` : son hôte.
    SiteNotConfigured,
    /// Deux sites ont le même identifiant ; `subject` : cet identifiant.
    DuplicateSite,
    /* Références */
    /// Ni une clé (`PROJ-123`), ni un identifiant, ni une adresse ; `subject` : le texte reçu.
    InvalidReference,
    /// Adresse d'un site configuré qui ne désigne ni un ticket ni une page ; `subject` : l'adresse.
    UnrecognizedUrl,
    /// Lien court de Confluence (`/x/AbCd`), illisible sans le navigateur ; `subject` : l'adresse.
    ShortLink,
    /// Ticket inexistant ou invisible pour ce compte ; `subject` : sa clé.
    IssueNotFound,
    /// Page inexistante ou invisible pour ce compte ; `subject` : son identifiant ou son titre.
    PageNotFound,
    /// Action qui demande un compte sur un site en lecture anonyme ; `subject` : le connecteur.
    AccountRequired,
    /// Réponse illisible ou incomplète ; `subject` : le site.
    UnexpectedResponse,
    /// Contenu plus gros que la limite de l'appelant (artefact de GitHub Actions…) ; `subject` :
    /// ce qui était lu, `detail` : la limite en octets.
    TooLarge,
    /// Jeton refusé par le trousseau du système (lecture ou écriture) ; `detail`.
    KeyringUnavailable,
    /* GitHub */
    /// Pull request inexistante ou invisible pour ce compte ; `subject` : `owner/repo#42`.
    PullRequestNotFound,
    /// Le jeton n'a pas la portée demandée ; `subject` : la portée (`repo`, `read:project`…),
    /// ou la permission d'un jeton à granularité fine quand GitHub ne nomme aucune portée.
    MissingScope,
    /// Organisation protégée par SAML : le jeton doit y être autorisé ; `subject` : l'hôte,
    /// `detail` : l'adresse d'autorisation donnée par GitHub (`X-GitHub-SSO`).
    SsoRequired,
    /// Approbation ou demande de changements sur sa propre pull request.
    OwnPullRequest,
    /// Connexion par code (« device flow ») : code expiré avant l'autorisation ; recommencer.
    DeviceCodeExpired,
    /// Connexion par code refusée par l'utilisateur sur la page de GitHub.
    AuthorizationDenied,
    /// Connexion par code désactivée pour l'application OAuth (réglage de l'application sur
    /// GitHub) ; `subject` : l'identifiant client.
    DeviceFlowDisabled,
    /* Réseau (mêmes codes que `bestiaire-net`, `subject` : le site ou l'hôte) */
    /// Adresse illisible ou refusée ; `detail` `office365-connector` : webhook entrant d'un
    /// connecteur Office 365 (Teams), retiré par Microsoft (passer par un webhook Workflows).
    InvalidUrl,
    /// Adresse locale ou privée refusée : pour un serveur du réseau local, cocher l'option du
    /// site (`localNetwork`).
    Blocked,
    Timeout,
    Network,
    /// 401 : identifiants refusés (e-mail + jeton d'API sur Cloud, jeton personnel ou mot de
    /// passe en auto-hébergé).
    TokenRejected,
    /// 403 : accès refusé ; après plusieurs échecs, Atlassian peut exiger une connexion dans le
    /// navigateur (captcha).
    Forbidden,
    /// 404 : adresse du site ou ressource introuvable.
    NotFound,
    /// 429 : limite de débit atteinte, même après les reprises.
    RateLimited,
    /// Toute autre réponse en erreur ; `detail` : le statut et le message de l'API.
    Api,
    /* Connecteurs propres à une application */
    /// Échec d'un connecteur de l'application (Notion…) ; `detail` : son message.
    Failed,
}

impl ErrorCode {
    /// Nom du code tel qu'il est sérialisé (`noSite`…).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::UnknownConnector => "unknownConnector",
            Self::Disabled => "disabled",
            Self::UnknownAction => "unknownAction",
            Self::NotConfigurable => "notConfigurable",
            Self::InvalidInput => "invalidInput",
            Self::Cancelled => "cancelled",
            Self::NoSite => "noSite",
            Self::UnknownSite => "unknownSite",
            Self::SiteNotConfigured => "siteNotConfigured",
            Self::DuplicateSite => "duplicateSite",
            Self::InvalidReference => "invalidReference",
            Self::UnrecognizedUrl => "unrecognizedUrl",
            Self::ShortLink => "shortLink",
            Self::IssueNotFound => "issueNotFound",
            Self::PageNotFound => "pageNotFound",
            Self::AccountRequired => "accountRequired",
            Self::UnexpectedResponse => "unexpectedResponse",
            Self::TooLarge => "tooLarge",
            Self::KeyringUnavailable => "keyringUnavailable",
            Self::PullRequestNotFound => "pullRequestNotFound",
            Self::MissingScope => "missingScope",
            Self::SsoRequired => "ssoRequired",
            Self::OwnPullRequest => "ownPullRequest",
            Self::DeviceCodeExpired => "deviceCodeExpired",
            Self::AuthorizationDenied => "authorizationDenied",
            Self::DeviceFlowDisabled => "deviceFlowDisabled",
            Self::InvalidUrl => "invalidUrl",
            Self::Blocked => "blocked",
            Self::Timeout => "timeout",
            Self::Network => "network",
            Self::TokenRejected => "tokenRejected",
            Self::Forbidden => "forbidden",
            Self::NotFound => "notFound",
            Self::RateLimited => "rateLimited",
            Self::Api => "api",
            Self::Failed => "failed",
        }
    }
}

/// Erreur d'un connecteur : code, sujet et détail technique.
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

    /// Échec d'un connecteur propre à l'application, avec son message.
    pub fn failed(detail: impl fmt::Display) -> Self {
        Self::new(ErrorCode::Failed).detail(detail)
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

impl From<bestiaire_secrets::SecretError> for Error {
    fn from(e: bestiaire_secrets::SecretError) -> Self {
        match e {
            bestiaire_secrets::SecretError::Unavailable(detail) => {
                Error::new(ErrorCode::KeyringUnavailable).detail(detail)
            }
        }
    }
}

impl std::error::Error for Error {}

/// Forme technique, pour les journaux et les tests (`issueNotFound (PAY-404)`) ; l'interface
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
        let e = err!(IssueNotFound, "PAY-404");
        assert_eq!(
            serde_json::to_value(&e).unwrap(),
            serde_json::json!({ "code": "issueNotFound", "subject": "PAY-404" })
        );
        assert_eq!(e.to_string(), "issueNotFound (PAY-404)");
        for code in [
            ErrorCode::NoSite,
            ErrorCode::ShortLink,
            ErrorCode::KeyringUnavailable,
            ErrorCode::MissingScope,
            ErrorCode::DeviceCodeExpired,
        ] {
            assert_eq!(serde_json::to_value(code).unwrap(), code.as_str());
        }
        assert_eq!(Error::invalid_input("jql").detail("  "), err!(InvalidInput, "jql"));
    }

    #[test]
    fn erreurs_reseau_converties() {
        let net = bestiaire_net::Error::new(bestiaire_net::ErrorCode::RateLimited)
            .subject("acme.atlassian.net")
            .detail("429");
        let e: Error = net.into();
        assert_eq!(e.to_string(), "rateLimited (acme.atlassian.net) : 429");
    }
}
