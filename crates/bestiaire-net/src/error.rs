//! Erreurs codées, sur le modèle de Gitsune (`gitsune_core::error`, `providers/mod.rs` :
//! `check_status`, `net_error`). Aucune phrase : un code stable que l'interface traduit, le
//! sujet (l'hôte) et un détail technique éventuel. Sérialisée telle quelle pour Tauri :
//! `{ code, subject?, detail? }`.

use std::fmt;

use serde::{Deserialize, Serialize};

/// Ce qui s'est mal passé, du point de vue de l'utilisateur.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ErrorCode {
    /// Adresse illisible, sans hôte ou d'un autre protocole que `http` / `https`.
    InvalidUrl,
    /// Adresse locale ou privée refusée (protection contre la SSRF, voir [`crate::Scope`]).
    Blocked,
    /// Pas de réponse dans le délai.
    Timeout,
    /// Serveur injoignable (DNS, connexion refusée, TLS, coupure).
    Network,
    /// 401 : jeton absent, expiré ou révoqué.
    TokenRejected,
    /// 403 : jeton valide sans le droit demandé.
    Forbidden,
    /// 404.
    NotFound,
    /// 429, ou 403 / 503 avec `Retry-After` : limite de débit atteinte.
    RateLimited,
    /// Toute autre réponse en erreur, ou réponse illisible.
    Api,
}

impl ErrorCode {
    /// Nom du code tel qu'il est sérialisé (`rateLimited`…).
    pub fn as_str(self) -> &'static str {
        match self {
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
}

/// Erreur d'une requête : code, sujet (l'hôte, le plus souvent) et détail technique.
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
}

impl From<ErrorCode> for Error {
    fn from(code: ErrorCode) -> Self {
        Self::new(code)
    }
}

impl std::error::Error for Error {}

/// Forme technique, pour les journaux et les tests (`rateLimited (api.github.com) : 429`) ;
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

/// Construit une erreur : `err!(Code)` ou `err!(Code, sujet)`, comme Gitsune.
#[macro_export]
macro_rules! err {
    ($code:ident) => {
        $crate::Error::new($crate::ErrorCode::$code)
    };
    ($code:ident, $subject:expr) => {
        $crate::Error::new($crate::ErrorCode::$code).subject($subject)
    };
}

/// Longueur maximale d'un message d'API gardé en détail (une page d'erreur HTML entière
/// n'apprend rien à l'utilisateur).
const MAX_MESSAGE: usize = 300;

/// Message d'erreur d'une API, quelle que soit sa forme : `message` (GitHub, GitLab, Azure
/// DevOps), `errorMessages` / `errors` (Jira), `error_description` / `error` (OAuth),
/// `error.message` (GraphQL, Google…). À défaut, le début du texte s'il n'est pas du HTML.
pub fn api_message(body: &str) -> String {
    let text = match serde_json::from_str::<serde_json::Value>(body) {
        Ok(json) => json_message(&json).unwrap_or_default(),
        Err(_) if body.trim_start().starts_with('<') => String::new(),
        Err(_) => body.trim().to_owned(),
    };
    truncate(text.trim(), MAX_MESSAGE)
}

fn json_message(json: &serde_json::Value) -> Option<String> {
    let text = |v: &serde_json::Value| v.as_str().filter(|s| !s.is_empty()).map(str::to_owned);
    text(&json["message"])
        .or_else(|| text(&json["error_description"]))
        .or_else(|| text(&json["error"]))
        .or_else(|| text(&json["error"]["message"]))
        .or_else(|| {
            let list = json["errorMessages"].as_array().or_else(|| json["errors"].as_array())?;
            let messages: Vec<_> = list
                .iter()
                .filter_map(|e| text(e).or_else(|| text(&e["message"])))
                .collect();
            (!messages.is_empty()).then(|| messages.join(" ; "))
        })
        .or_else(|| {
            // Jira : `errors` est aussi un objet { champ: message }.
            let fields = json["errors"].as_object()?;
            let messages: Vec<_> = fields.values().filter_map(text).collect();
            (!messages.is_empty()).then(|| messages.join(" ; "))
        })
}

fn truncate(text: &str, max: usize) -> String {
    match text.char_indices().nth(max) {
        Some((end, _)) => format!("{}…", &text[..end]),
        None => text.to_owned(),
    }
}

/// Code d'une réponse en erreur, d'après son statut et ses en-têtes. `None` si elle a réussi.
pub fn status_code(status: reqwest::StatusCode, headers: &reqwest::header::HeaderMap) -> Option<ErrorCode> {
    if status.is_success() {
        return None;
    }
    let retry_after = headers.contains_key(reqwest::header::RETRY_AFTER);
    // GitHub : limite primaire épuisée (403 + `x-ratelimit-remaining: 0`) ou limite
    // secondaire (403 + `Retry-After`).
    let exhausted = headers
        .get("x-ratelimit-remaining")
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.trim() == "0");
    Some(match status.as_u16() {
        401 => ErrorCode::TokenRejected,
        403 if retry_after || exhausted => ErrorCode::RateLimited,
        403 => ErrorCode::Forbidden,
        404 => ErrorCode::NotFound,
        429 => ErrorCode::RateLimited,
        503 if retry_after => ErrorCode::RateLimited,
        _ => ErrorCode::Api,
    })
}

/// Erreur structurée d'une réponse en échec : code selon le statut, hôte en sujet, statut et
/// message de l'API en détail. Rend la réponse telle quelle si elle a réussi.
pub async fn check_status(response: reqwest::Response) -> Result<reqwest::Response> {
    let Some(code) = status_code(response.status(), response.headers()) else {
        return Ok(response);
    };
    let status = response.status().as_u16();
    let host = response.url().host_str().unwrap_or_default().to_owned();
    let retry_after = response
        .headers()
        .get(reqwest::header::RETRY_AFTER)
        .and_then(|v| v.to_str().ok())
        .map(str::to_owned);
    let body = response.text().await.unwrap_or_default();
    let mut detail = format!("{status} {}", api_message(&body));
    if let Some(retry_after) = retry_after {
        detail.push_str(&format!(" (retry-after: {retry_after})"));
    }
    Err(Error::new(code).subject(host).detail(detail))
}

/// Erreur structurée d'un échec de transport (délai, connexion, adresse refusée…). Un refus
/// de la protection contre la SSRF garde l'hôte refusé en sujet et ses adresses en détail
/// ([`crate::ssrf::refused_detail`]). L'adresse entière ne part jamais dans le détail : le chemin
/// d'un webhook ou un paramètre est parfois le secret, et le détail finit à l'écran et dans les
/// journaux. L'hôte reste le sujet.
pub fn net_error(e: reqwest::Error) -> Error {
    let host = e.url().and_then(|u| u.host_str()).unwrap_or_default().to_owned();
    // reqwest ajoute « for url (…) » à son message : retirée avant la mise en forme.
    let e = e.without_url();
    if let Some(blocked) = crate::ssrf::blocked_cause(&e) {
        let mut error = blocked.to_error();
        if error.subject.is_none() {
            error = error.subject(host);
        }
        return match error.detail {
            Some(_) => error,
            // Résolution sans aucune adresse : la chaîne des causes reste le seul indice.
            None => error.detail(chain(&e)),
        };
    }
    let code = if let Some(inner) = own_error(&e) {
        // Refus de la politique de redirection (trop de redirections…).
        inner.code
    } else if e.is_timeout() {
        ErrorCode::Timeout
    } else if e.is_builder() {
        ErrorCode::InvalidUrl
    } else if e.is_decode() {
        ErrorCode::Api
    } else {
        ErrorCode::Network
    };
    Error::new(code).subject(host).detail(chain(&e))
}

/// Erreur de ce crate glissée dans une erreur de reqwest (politique de redirection).
fn own_error(e: &reqwest::Error) -> Option<&Error> {
    let mut source = std::error::Error::source(e);
    while let Some(cause) = source {
        if let Some(own) = cause.downcast_ref::<Error>() {
            return Some(own);
        }
        source = cause.source();
    }
    None
}

/// Message d'une erreur et de ses causes (`error sending request: … : connection refused`).
fn chain(e: &dyn std::error::Error) -> String {
    let mut text = e.to_string();
    let mut source = e.source();
    while let Some(cause) = source {
        let message = cause.to_string();
        if !text.contains(&message) {
            text.push_str(" : ");
            text.push_str(&message);
        }
        source = cause.source();
    }
    text
}

#[cfg(test)]
mod tests {
    use reqwest::StatusCode;
    use reqwest::header::{HeaderMap, HeaderValue};

    use super::*;

    #[test]
    fn serialisation() {
        let e = err!(RateLimited, "api.github.com").detail("429");
        assert_eq!(
            serde_json::to_value(&e).unwrap(),
            serde_json::json!({ "code": "rateLimited", "subject": "api.github.com", "detail": "429" })
        );
        assert_eq!(
            serde_json::to_value(err!(InvalidUrl)).unwrap(),
            serde_json::json!({ "code": "invalidUrl" })
        );
        assert_eq!(e.to_string(), "rateLimited (api.github.com) : 429");
        for code in [ErrorCode::TokenRejected, ErrorCode::NotFound, ErrorCode::Blocked] {
            assert_eq!(serde_json::to_value(code).unwrap(), code.as_str());
        }
    }

    #[test]
    fn sujet_et_detail_vides_ignores() {
        let e = err!(Network, "").detail("  ");
        assert_eq!(e, Error::new(ErrorCode::Network));
    }

    #[test]
    fn codes_selon_le_statut() {
        let none = HeaderMap::new();
        let code = |status: u16, headers: &HeaderMap| status_code(StatusCode::from_u16(status).unwrap(), headers);
        assert_eq!(code(200, &none), None);
        assert_eq!(code(204, &none), None);
        assert_eq!(code(401, &none), Some(ErrorCode::TokenRejected));
        assert_eq!(code(403, &none), Some(ErrorCode::Forbidden));
        assert_eq!(code(404, &none), Some(ErrorCode::NotFound));
        assert_eq!(code(429, &none), Some(ErrorCode::RateLimited));
        assert_eq!(code(500, &none), Some(ErrorCode::Api));
        assert_eq!(code(503, &none), Some(ErrorCode::Api));

        let mut retry = HeaderMap::new();
        retry.insert("retry-after", HeaderValue::from_static("30"));
        assert_eq!(code(403, &retry), Some(ErrorCode::RateLimited));
        assert_eq!(code(503, &retry), Some(ErrorCode::RateLimited));

        let mut exhausted = HeaderMap::new();
        exhausted.insert("x-ratelimit-remaining", HeaderValue::from_static("0"));
        assert_eq!(code(403, &exhausted), Some(ErrorCode::RateLimited));
    }

    #[test]
    fn messages_des_api() {
        assert_eq!(api_message(r#"{"message":"Bad credentials"}"#), "Bad credentials");
        assert_eq!(
            api_message(r#"{"errorMessages":["Issue does not exist"],"errors":{}}"#),
            "Issue does not exist"
        );
        assert_eq!(
            api_message(r#"{"errorMessages":[],"errors":{"summary":"required"}}"#),
            "required"
        );
        assert_eq!(api_message(r#"{"error":{"message":"quota"}}"#), "quota");
        assert_eq!(
            api_message(r#"{"error":"invalid_grant","error_description":"expired"}"#),
            "expired"
        );
        assert_eq!(api_message(r#"{"errors":[{"message":"a"},{"message":"b"}]}"#), "a ; b");
        assert_eq!(api_message("<html><body>Bad gateway</body></html>"), "");
        assert_eq!(api_message(" Service Unavailable \n"), "Service Unavailable");
        assert_eq!(api_message(&"é".repeat(400)).chars().count(), MAX_MESSAGE + 1);
    }
}
