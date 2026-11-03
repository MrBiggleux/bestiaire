//! Socle commun de Jira et Confluence : sites, identifiants, hébergement (Cloud ou
//! auto-hébergé), adresses et requêtes.
//!
//! Repris d'Inkoi `crates/notylus-connectors/src/jira/config.rs` et `refs.rs` (d5ddf2a), et de
//! Gitsune, branche `claude/jolly-turing-klsrc2` (2bfee43) `src-tauri/src/jira.rs` : erreurs
//! codées, **hébergement choisi explicitement** par l'utilisateur (Cloud ou Server / Data
//! Center) au lieu d'être deviné d'après l'hôte, adresse normalisée. Écarts : un seul client
//! HTTP (`bestiaire-net` : reprises, `Retry-After`, protection contre la SSRF), et un serveur
//! du réseau local seulement si l'utilisateur l'a déclaré (`localNetwork` sur le site).

use bestiaire_net::reqwest::{Method, RequestBuilder, StatusCode, Url, header};
use bestiaire_net::{ClientConfig, HttpClient, api_message, status_code};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::err;
use crate::{Error, Result};

/// Hébergement d'un site, choisi par l'utilisateur. Absent des anciens réglages : Cloud.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Deployment {
    /// Hébergé par Atlassian (`*.atlassian.net`).
    #[default]
    Cloud,
    /// Jira ou Confluence Server / Data Center, hébergé par l'entreprise.
    Server,
}

/// Identifiants d'un compte Atlassian, communs à Jira et Confluence.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum AtlassianAuth {
    /// Instance publique, lisible sans compte.
    None,
    /// Cloud : adresse e-mail et jeton d'API. Auto-hébergé : identifiant et mot de passe.
    Basic {
        username: String,
        #[serde(default)]
        token: String,
    },
    /// Auto-hébergé : jeton d'accès personnel (Jira 8.14, Confluence 7.9 et suivants).
    Bearer {
        #[serde(default)]
        token: String,
    },
}

impl AtlassianAuth {
    pub(crate) fn token_mut(&mut self) -> Option<&mut String> {
        match self {
            Self::None => None,
            Self::Basic { token, .. } | Self::Bearer { token } => Some(token),
        }
    }

    pub fn token(&self) -> Option<&str> {
        match self {
            Self::None => None,
            Self::Basic { token, .. } | Self::Bearer { token } => Some(token),
        }
    }

    pub fn is_anonymous(&self) -> bool {
        matches!(self, Self::None)
    }

    fn apply(&self, request: RequestBuilder) -> RequestBuilder {
        match self {
            Self::None => request,
            Self::Basic { username, token } => request.basic_auth(username, Some(token)),
            Self::Bearer { token } => request.bearer_auth(token),
        }
    }
}

/// Ce qu'une requête doit savoir d'un site Jira ou Confluence.
pub trait AtlassianSite {
    fn id(&self) -> &str;
    /// Nom affiché, sujet des erreurs.
    fn name(&self) -> &str;
    fn deployment(&self) -> Deployment;
    fn auth(&self) -> &AtlassianAuth;
    /// Serveur du réseau local déclaré par l'utilisateur : la protection contre la SSRF est
    /// levée pour ce site seulement.
    fn local_network(&self) -> bool;
}

/// `acme.atlassian.net/` → `https://acme.atlassian.net` ; seules les adresses http(s) sont
/// admises ([`crate::ErrorCode::InvalidUrl`], sujet : le texte saisi).
pub fn normalize_base_url(input: &str) -> Result<String> {
    let trimmed = input.trim();
    let with_scheme = if trimmed.contains("://") {
        trimmed.to_owned()
    } else {
        format!("https://{trimmed}")
    };
    let url = Url::parse(&with_scheme).map_err(|_| err!(InvalidUrl, input))?;
    if !matches!(url.scheme(), "http" | "https") || url.host_str().is_none_or(str::is_empty) {
        return Err(err!(InvalidUrl, input));
    }
    Ok(format!(
        "{}{}",
        url.origin().ascii_serialization(),
        url.path().trim_end_matches('/')
    ))
}

/// Une adresse est rattachée à un site si elle partage son hôte, son port et commence par son
/// chemin (`https://exemple.org/jira` couvre `https://exemple.org/jira/browse/X-1`).
pub fn url_belongs_to(url: &Url, base_url: &str) -> bool {
    let Ok(base) = Url::parse(base_url) else {
        return false;
    };
    let same_host = url.host_str().map(str::to_ascii_lowercase) == base.host_str().map(str::to_ascii_lowercase);
    let base_path = base.path().trim_end_matches('/');
    same_host && url.port_or_known_default() == base.port_or_known_default() && url.path().starts_with(base_path)
}

/// Hôte d'une adresse déjà normalisée (vide si illisible).
pub(crate) fn host_of(base_url: &str) -> String {
    Url::parse(base_url)
        .ok()
        .and_then(|u| u.host_str().map(str::to_owned))
        .unwrap_or_default()
}

/// Complète un site reçu de l'interface : identifiant et nom tirés de l'hôte s'ils manquent.
pub(crate) fn complete_site(index: usize, base_url: &str, id: &mut String, name: &mut String) {
    let host = host_of(base_url);
    if id.trim().is_empty() {
        *id = format!("{host}-{index}");
    }
    if name.trim().is_empty() {
        *name = host;
    }
}

/// Jeton omis par l'interface (elle ne le voit jamais) : celui du même site, s'il garde le
/// même type d'authentification.
pub(crate) fn keep_token(auth: &mut AtlassianAuth, previous: Option<&AtlassianAuth>) {
    let kept = previous
        .filter(|old| std::mem::discriminant(*old) == std::mem::discriminant(&*auth))
        .and_then(|old| old.token().map(str::to_owned));
    if let Some(token) = auth.token_mut().filter(|t| t.is_empty()) {
        *token = kept.unwrap_or_default();
    }
}

/// Refuse deux sites de même identifiant.
pub(crate) fn check_unique<'a>(ids: impl Iterator<Item = &'a str>) -> Result<()> {
    let mut seen = std::collections::BTreeSet::new();
    for id in ids {
        if !seen.insert(id) {
            return Err(err!(DuplicateSite, id));
        }
    }
    Ok(())
}

/// Réglages sans secrets, pour l'interface : chaque jeton est remplacé par `hasToken` (un
/// jeton laissé vide à l'enregistrement conserve l'ancien).
pub(crate) fn redact_sites(mut value: Value) -> Value {
    if let Some(sites) = value["sites"].as_array_mut() {
        for site in sites {
            let auth = &mut site["auth"];
            if let Some(token) = auth.get("token").and_then(Value::as_str) {
                let has_token = !token.is_empty();
                auth["token"] = Value::String(String::new());
                auth["hasToken"] = Value::Bool(has_token);
            }
        }
    }
    value
}

/// Réponse d'un site : statut, corps JSON (`null` s'il est illisible) et, en cas d'échec, le
/// code d'erreur et le message de l'API.
#[derive(Debug)]
pub(crate) struct Reply {
    pub status: StatusCode,
    pub body: Value,
    error: Option<bestiaire_net::ErrorCode>,
    message: String,
    retry_after: Option<String>,
}

impl Reply {
    pub fn is_success(&self) -> bool {
        self.error.is_none()
    }
}

/// Clients HTTP des connecteurs Atlassian : l'un limité à l'internet public (par défaut),
/// l'autre ouvert au réseau local pour les sites déclarés comme tels. Mêmes réglages sinon
/// (user agent de l'application, délais, reprises).
pub(crate) struct Clients {
    public: Result<HttpClient>,
    local: Result<HttpClient>,
}

impl Clients {
    /// `config` tel que donné par l'application ; sa portée sert au client « public » (les
    /// tests y passent `allow_local_network` pour joindre un faux serveur local).
    pub fn new(config: ClientConfig) -> Self {
        Self {
            public: config.clone().build().map_err(Error::from),
            local: config.allow_local_network().build().map_err(Error::from),
        }
    }

    fn for_site(&self, site: &(dyn AtlassianSite + Sync)) -> Result<&HttpClient> {
        let client = if site.local_network() {
            &self.local
        } else {
            &self.public
        };
        client.as_ref().map_err(Clone::clone)
    }

    /// Requête vers un site : rend le statut et le corps, et n'échoue que si le site est
    /// injoignable (sujet : le nom du site). Les lectures sont reprises sur 429 / 503 selon
    /// `Retry-After` ; les écritures partent une fois.
    pub async fn send(
        &self,
        method: Method,
        site: &(dyn AtlassianSite + Sync),
        url: Url,
        headers: &[(&'static str, &'static str)],
    ) -> Result<Reply> {
        self.send_json(method, site, url, headers, None).await
    }

    /// Comme [`Self::send`], avec un corps JSON (écritures : commentaire, transition,
    /// assignation). Un `POST` part une seule fois ; un `PUT` est repris comme une lecture.
    pub async fn send_json(
        &self,
        method: Method,
        site: &(dyn AtlassianSite + Sync),
        url: Url,
        headers: &[(&'static str, &'static str)],
        body: Option<&Value>,
    ) -> Result<Reply> {
        let client = self.for_site(site)?;
        let mut request = client.request(method, url).header(header::ACCEPT, "application/json");
        for (name, value) in headers {
            request = request.header(*name, *value);
        }
        if let Some(body) = body {
            request = request.json(body);
        }
        let response = client
            .send_unchecked(site.auth().apply(request))
            .await
            .map_err(|e| Error::from(e).subject(site.name()))?;
        let status = response.status();
        let error = status_code(status, response.headers());
        let retry_after = response
            .headers()
            .get(header::RETRY_AFTER)
            .and_then(|v| v.to_str().ok())
            .map(str::to_owned);
        let text = response.text().await.unwrap_or_default();
        let message = if error.is_some() {
            api_message(&text)
        } else {
            String::new()
        };
        Ok(Reply {
            status,
            body: serde_json::from_str(&text).unwrap_or(Value::Null),
            error,
            message,
            retry_after,
        })
    }
}

/// Erreur codée d'une réponse en échec : code selon le statut (`tokenRejected`, `forbidden`,
/// `notFound`, `rateLimited`, `api`), nom du site en sujet, statut et message de l'API en détail.
pub(crate) fn http_error(site: &dyn AtlassianSite, reply: &Reply) -> Error {
    let code = reply.error.unwrap_or(bestiaire_net::ErrorCode::Api);
    let mut detail = format!("{} {}", reply.status.as_u16(), reply.message);
    if let Some(retry_after) = &reply.retry_after {
        detail.push_str(&format!(" (retry-after: {retry_after})"));
    }
    Error::from(bestiaire_net::Error::new(code))
        .subject(site.name())
        .detail(detail)
}

/// Adresse d'un point d'accès : `base` (adresse du site ou de son API) + `path`, avec `query`.
pub(crate) fn endpoint(base: &str, path: &str, query: &[(&str, &str)]) -> Result<Url> {
    let mut url = Url::parse(&format!("{base}{path}")).map_err(|e| err!(InvalidUrl, base).detail(e))?;
    if !query.is_empty() {
        url.query_pairs_mut().extend_pairs(query);
    }
    Ok(url)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ErrorCode;

    #[test]
    fn adresses_normalisees() {
        assert_eq!(
            normalize_base_url("acme.atlassian.net/").unwrap(),
            "https://acme.atlassian.net"
        );
        assert_eq!(
            normalize_base_url("https://issues.apache.org/jira/").unwrap(),
            "https://issues.apache.org/jira"
        );
        assert_eq!(
            normalize_base_url("http://jira.local:8080").unwrap(),
            "http://jira.local:8080"
        );
        assert_eq!(
            normalize_base_url("file:///etc/passwd").unwrap_err().code,
            ErrorCode::InvalidUrl
        );
        assert_eq!(normalize_base_url("").unwrap_err(), err!(InvalidUrl, ""));
    }

    #[test]
    fn rattachement_d_une_adresse_a_un_site() {
        let url = Url::parse("https://issues.apache.org/jira/browse/HADOOP-1").unwrap();
        assert!(url_belongs_to(&url, "https://issues.apache.org/jira"));
        assert!(url_belongs_to(&url, "https://ISSUES.apache.org/jira/"));
        assert!(!url_belongs_to(&url, "https://issues.apache.org/other"));
        assert!(!url_belongs_to(&url, "https://acme.atlassian.net"));
        assert!(!url_belongs_to(&url, "https://issues.apache.org:8443/jira"));
    }

    #[test]
    fn jeton_garde_si_meme_type() {
        let old = AtlassianAuth::Bearer { token: "pat".into() };
        let mut same = AtlassianAuth::Bearer { token: String::new() };
        keep_token(&mut same, Some(&old));
        assert_eq!(same.token(), Some("pat"));
        let mut other = AtlassianAuth::Basic {
            username: "a".into(),
            token: String::new(),
        };
        keep_token(&mut other, Some(&old));
        assert_eq!(other.token(), Some(""));
        assert_eq!(
            check_unique(["a", "b", "a"].into_iter()).unwrap_err(),
            err!(DuplicateSite, "a")
        );
    }
}
