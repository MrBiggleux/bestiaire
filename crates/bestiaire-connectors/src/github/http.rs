//! Requêtes vers GitHub : REST (pagination par l'en-tête `Link`), GraphQL (erreurs et données
//! partielles), limites de débit (`X-RateLimit-*`) et diagnostic des refus (portée absente,
//! SSO SAML).
//!
//! Les reprises sont celles de `bestiaire-net` : requêtes idempotentes et lectures GraphQL
//! reprises sur 429 / 502 / 503 / 504 et sur le 403 d'une limite secondaire, `Retry-After`
//! respecté jusqu'à 20 s ; au-delà, l'erreur [`crate::ErrorCode::RateLimited`] revient tout
//! de suite (détail : statut, message, `retry-after` ou `reset`).
//!
//! Repris de Gitsune ae9906a (`providers/github.rs` : `get` ; `github_issues.rs` : `query`,
//! `graphql_error`, `required_scope` ; `github_org.rs` : `errors`). Écarts : un seul client
//! (`bestiaire-net`), erreurs codées du kit, pagination générique.

use std::collections::HashMap;
use std::sync::Mutex;

use bestiaire_net::reqwest::header::{self, HeaderMap};
use bestiaire_net::reqwest::{Method, RequestBuilder, StatusCode, Url};
use bestiaire_net::{ClientConfig, HttpClient, status_code};
use futures_util::future::join_all;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::account::GitHubAccount;
use super::scopes::covers;
use super::util::{UnixTime, text};
use crate::atlassian::endpoint;
use crate::error::err;
use crate::{Error, ErrorCode, Result};

/// Version de l'API REST demandée (en-tête `X-GitHub-Api-Version`).
pub const API_VERSION: &str = "2022-11-28";
/// Éléments par page REST : le maximum de GitHub.
pub const PER_PAGE: usize = 100;
/// Pages REST lues en même temps quand leur nombre est connu (`rel="last"`).
const PARALLEL_PAGES: usize = 4;

/// Limite de débit d'après les en-têtes `X-RateLimit-*` de la dernière réponse.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RateLimit {
    pub limit: u64,
    pub remaining: u64,
    pub used: u64,
    /// Remise à zéro (secondes Unix).
    pub reset: UnixTime,
    /// `core`, `graphql`, `search`…
    pub resource: Option<String>,
}

impl RateLimit {
    pub fn from_headers(headers: &HeaderMap) -> Option<Self> {
        let number = |name: &str| headers.get(name)?.to_str().ok()?.trim().parse::<u64>().ok();
        Some(Self {
            limit: number("x-ratelimit-limit")?,
            remaining: number("x-ratelimit-remaining")?,
            used: number("x-ratelimit-used").unwrap_or_default(),
            reset: number("x-ratelimit-reset").unwrap_or_default() as UnixTime,
            resource: headers
                .get("x-ratelimit-resource")
                .and_then(|v| v.to_str().ok())
                .map(str::to_owned),
        })
    }
}

/// Liste REST lue page par page.
#[derive(Debug, Default)]
pub(crate) struct Pages {
    pub items: Vec<Value>,
    /// Il restait des pages au-delà du plafond.
    pub truncated: bool,
    /// `total_count` de la première page, quand GitHub le donne (exécutions, jobs).
    pub total: Option<u64>,
}

/// Réponse brute : statut, en-têtes, corps.
#[derive(Debug)]
pub(crate) struct Reply {
    pub status: StatusCode,
    pub headers: HeaderMap,
    pub text: String,
}

impl Reply {
    pub fn is_success(&self) -> bool {
        self.status.is_success()
    }

    /// Corps JSON (`null` s'il est vide ou illisible).
    pub fn json(&self) -> Value {
        serde_json::from_str(&self.text).unwrap_or(Value::Null)
    }

    fn header(&self, name: &str) -> Option<&str> {
        self.headers.get(name).and_then(|v| v.to_str().ok())
    }
}

/// Erreur d'une réponse GraphQL (`errors[]`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GraphqlError {
    pub message: String,
    /// `NOT_FOUND`, `FORBIDDEN`, `INSUFFICIENT_SCOPES`, `RATE_LIMITED`…
    pub kind: Option<String>,
    /// Premier élément du chemin : l'alias concerné (`r3`, `i42`).
    pub alias: Option<String>,
}

/// Réponse GraphQL : données (éventuellement partielles) et erreurs.
#[derive(Debug, Clone, Default)]
pub struct Graphql {
    pub data: Value,
    pub errors: Vec<GraphqlError>,
}

impl Graphql {
    fn parse(body: &Value) -> Self {
        let errors = body["errors"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|e| GraphqlError {
                message: text(&e["message"]).unwrap_or_default(),
                kind: text(&e["type"]),
                alias: e["path"][0].as_str().map(str::to_owned),
            })
            .collect();
        Self {
            data: body["data"].clone(),
            errors,
        }
    }

    /// Erreur de l'alias `alias` (données partielles : un dépôt ou un numéro introuvable).
    pub fn error_of(&self, alias: &str) -> Option<&GraphqlError> {
        self.errors.iter().find(|e| e.alias.as_deref() == Some(alias))
    }
}

/// Client GitHub du kit : un client `bestiaire-net` limité à l'internet public, un autre
/// ouvert au réseau local pour les comptes déclarés comme tels, et la dernière limite de
/// débit vue pour chaque compte. Les fonctions prennent le compte à chaque appel : une
/// application qui garde ses comptes (Gitsune) n'a pas besoin du [`super::GitHubConnector`].
pub struct GitHubApi {
    public: Result<HttpClient>,
    local: Result<HttpClient>,
    rates: Mutex<HashMap<String, RateLimit>>,
}

impl GitHubApi {
    /// `config` : réglages du client HTTP de l'application (user agent, délais, reprises).
    pub fn new(config: ClientConfig) -> Self {
        Self {
            public: config.clone().build().map_err(Error::from),
            local: config.allow_local_network().build().map_err(Error::from),
            rates: Mutex::default(),
        }
    }

    pub(crate) fn client(&self, account: &GitHubAccount) -> Result<&HttpClient> {
        let client = if account.local_network {
            &self.local
        } else {
            &self.public
        };
        client.as_ref().map_err(Clone::clone)
    }

    /// Dernière limite de débit vue pour ce compte (sans requête).
    pub fn last_rate_limit(&self, account: &GitHubAccount) -> Option<RateLimit> {
        self.rates.lock().ok()?.get(&rate_key(account)).cloned()
    }

    /// Envoie une requête et rend la réponse quel que soit son statut ; n'échoue que si GitHub
    /// est injoignable (sujet : le compte). `retry_any` : reprendre aussi un `POST` (lecture
    /// GraphQL).
    pub(crate) async fn execute(
        &self,
        account: &GitHubAccount,
        request: impl FnOnce(&HttpClient) -> RequestBuilder,
        retry_any: bool,
    ) -> Result<Reply> {
        let client = self.client(account)?;
        let request = request(client);
        let response = if retry_any {
            client.send_unchecked_retrying(request).await
        } else {
            client.send_unchecked(request).await
        }
        .map_err(|e| Error::from(e).subject(account.label()))?;
        let status = response.status();
        let headers = response.headers().clone();
        if let Some(rate) = RateLimit::from_headers(&headers) {
            if let Ok(mut rates) = self.rates.lock() {
                rates.insert(rate_key(account), rate);
            }
        }
        let text = response.text().await.unwrap_or_default();
        Ok(Reply { status, headers, text })
    }

    /// Requête REST authentifiée vers une adresse complète.
    pub(crate) async fn rest(
        &self,
        account: &GitHubAccount,
        method: Method,
        url: Url,
        body: Option<&Value>,
    ) -> Result<Reply> {
        self.execute(
            account,
            |client| {
                let mut request = authorize(account, client.request(method, url))
                    .header(header::ACCEPT, "application/vnd.github+json")
                    .header("X-GitHub-Api-Version", API_VERSION);
                if let Some(body) = body {
                    request = request.json(body);
                }
                request
            },
            false,
        )
        .await
    }

    /// `GET` binaire d'un chemin de l'API REST (archive d'un artefact…), `max_bytes` octets au
    /// plus : la lecture s'arrête dès que la limite est dépassée ([`ErrorCode::TooLarge`],
    /// sujet `subject`). Une redirection vers le stockage de GitHub est suivie par
    /// `bestiaire-net` (internet public seulement) et reqwest y retire l'en-tête
    /// `Authorization` : le jeton ne sort jamais de GitHub.
    pub(crate) async fn download(
        &self,
        account: &GitHubAccount,
        path: &str,
        max_bytes: usize,
        subject: &str,
    ) -> Result<Vec<u8>> {
        let url = endpoint(&account.api_url(), path, &[])?;
        let client = self.client(account)?;
        let request = authorize(account, client.request(Method::GET, url))
            .header(header::ACCEPT, "application/vnd.github+json")
            .header("X-GitHub-Api-Version", API_VERSION);
        let mut response = client
            .send_unchecked(request)
            .await
            .map_err(|e| Error::from(e).subject(account.label()))?;
        let status = response.status();
        if !status.is_success() {
            let headers = response.headers().clone();
            let text = response.text().await.unwrap_or_default();
            return Err(http_error(account, &Reply { status, headers, text }));
        }
        let too_large = || err!(TooLarge, subject).detail(max_bytes);
        if response.content_length().is_some_and(|n| n > max_bytes as u64) {
            return Err(too_large());
        }
        let mut bytes = Vec::new();
        while let Some(chunk) = response
            .chunk()
            .await
            .map_err(|e| err!(Network, account.label()).detail(e.without_url()))?
        {
            if bytes.len() + chunk.len() > max_bytes {
                return Err(too_large());
            }
            bytes.extend_from_slice(&chunk);
        }
        Ok(bytes)
    }

    /// `GET` d'un chemin de l'API REST (`/repos/o/r`), corps JSON ou erreur codée.
    pub(crate) async fn get(&self, account: &GitHubAccount, path: &str, query: &[(&str, &str)]) -> Result<Value> {
        let url = endpoint(&account.api_url(), path, query)?;
        let reply = self.rest(account, Method::GET, url, None).await?;
        checked(account, reply).map(|r| r.json())
    }

    /// Écriture REST (`POST`, `PATCH`, `PUT`, `DELETE`) avec un corps JSON ; jamais reprise
    /// sauf `PUT` / `DELETE` (idempotents).
    pub(crate) async fn send_json(
        &self,
        account: &GitHubAccount,
        method: Method,
        path: &str,
        body: &Value,
    ) -> Result<Value> {
        let url = endpoint(&account.api_url(), path, &[])?;
        let reply = self.rest(account, method, url, Some(body)).await?;
        checked(account, reply).map(|r| r.json())
    }

    /// Liste REST paginée : éléments de chaque page (le tableau lui-même, ou son champ
    /// `field` : `workflow_runs`, `jobs`…), jusqu'à `max_pages` pages de [`PER_PAGE`]. Quand
    /// GitHub donne la dernière page (`rel="last"`), les suivantes partent par vagues
    /// parallèles ; sinon les liens `rel="next"` sont suivis un à un. Rend aussi s'il en
    /// restait au-delà de `max_pages` et le total annoncé. Un lien vers un autre hôte n'est jamais suivi (le jeton
    /// n'en sortirait pas, mais la liste s'arrête).
    pub(crate) async fn list(
        &self,
        account: &GitHubAccount,
        path: &str,
        query: &[(&str, &str)],
        field: Option<&str>,
        max_pages: usize,
    ) -> Result<Pages> {
        let per_page = PER_PAGE.to_string();
        let mut params = query.to_vec();
        params.push(("per_page", &per_page));
        let first = endpoint(&account.api_url(), path, &params)?;
        let reply = checked(account, self.rest(account, Method::GET, first.clone(), None).await?)?;
        let body = reply.json();
        let total = body["total_count"].as_u64();
        let mut items = page_items(&body, field);
        let links = parse_link(reply.header("link").unwrap_or_default());
        let max_pages = max_pages.max(1);

        let last_page = links
            .iter()
            .find(|(rel, _)| rel == "last")
            .and_then(|(_, url)| same_origin(url, &first))
            .and_then(|url| page_number(&url));
        if let Some(last) = last_page {
            // Pages 2…N connues : lues par vagues, dans l'ordre.
            let wanted = last.min(max_pages);
            let urls: Vec<Url> = (2..=wanted).map(|n| with_page(&first, n)).collect();
            for wave in urls.chunks(PARALLEL_PAGES) {
                let replies = join_all(
                    wave.iter()
                        .map(|url| self.rest(account, Method::GET, url.clone(), None)),
                )
                .await;
                for reply in replies {
                    items.extend(page_items(&checked(account, reply?)?.json(), field));
                }
            }
            return Ok(Pages {
                items,
                truncated: last > max_pages,
                total,
            });
        }

        // Pagination par curseur (`after=`…) : liens suivis un à un.
        let mut next = links
            .into_iter()
            .find(|(rel, _)| rel == "next")
            .and_then(|(_, url)| same_origin(&url, &first));
        let mut pages = 1;
        while let Some(url) = next.take() {
            if pages >= max_pages {
                return Ok(Pages {
                    items,
                    truncated: true,
                    total,
                });
            }
            let reply = checked(account, self.rest(account, Method::GET, url, None).await?)?;
            items.extend(page_items(&reply.json(), field));
            pages += 1;
            next = parse_link(reply.header("link").unwrap_or_default())
                .into_iter()
                .find(|(rel, _)| rel == "next")
                .and_then(|(_, url)| same_origin(&url, &first));
        }
        Ok(Pages {
            items,
            truncated: false,
            total,
        })
    }

    /// Requête GraphQL. Les lectures (`query`) sont reprises comme un `GET`, les mutations
    /// partent une fois. Rend les données, même partielles, avec les erreurs ; une réponse HTTP
    /// en échec est une erreur codée.
    pub async fn graphql(&self, account: &GitHubAccount, query: &str, variables: Value) -> Result<Graphql> {
        let read = !query.trim_start().starts_with("mutation");
        let url = account.graphql_url();
        let body = json!({ "query": query, "variables": variables });
        let reply = self
            .execute(account, |client| authorize(account, client.post(url)).json(&body), read)
            .await?;
        let reply = checked(account, reply)?;
        let body = reply.json();
        if !body.is_object() || (body.get("data").is_none() && body.get("errors").is_none()) {
            return Err(err!(UnexpectedResponse, account.label()));
        }
        Ok(Graphql::parse(&body))
    }

    /// Requête GraphQL stricte : la moindre erreur devient une erreur codée ([`graphql_error`]).
    /// `scope` : portée à signaler si GitHub refuse l'accès sans la nommer (projets).
    pub async fn graphql_data(
        &self,
        account: &GitHubAccount,
        query: &str,
        variables: Value,
        scope: Option<&str>,
    ) -> Result<Value> {
        let reply = self.graphql(account, query, variables).await?;
        match graphql_error(account, &reply.errors, scope) {
            Some(error) => Err(error),
            None => Ok(reply.data),
        }
    }
}

/// Clé de la limite de débit d'un compte : son hôte et son identifiant.
fn rate_key(account: &GitHubAccount) -> String {
    format!("{}|{}", account.host, account.id)
}

/// Ajoute le jeton du compte (`Authorization: Bearer`), s'il en a un.
pub(crate) fn authorize(account: &GitHubAccount, request: RequestBuilder) -> RequestBuilder {
    match account.auth.token() {
        Some(token) => request.bearer_auth(token),
        None => request,
    }
}

/// La réponse si elle a réussi, l'erreur codée sinon.
pub(crate) fn checked(account: &GitHubAccount, reply: Reply) -> Result<Reply> {
    if reply.is_success() {
        Ok(reply)
    } else {
        Err(http_error(account, &reply))
    }
}

/// Erreur codée d'une réponse en échec, avec le diagnostic propre à GitHub :
///
/// - 403 + `X-GitHub-SSO: required; url=…` → [`ErrorCode::SsoRequired`] (détail : l'adresse) ;
/// - 403 / 404 d'un jeton classique (`X-OAuth-Scopes`) auquel manque toute portée de
///   `X-Accepted-OAuth-Scopes` → [`ErrorCode::MissingScope`] (GitHub répond 404, pas 403,
///   pour un dépôt privé hors de portée) ;
/// - sinon le code de `bestiaire-net` (`tokenRejected`, `forbidden`, `notFound`,
///   `rateLimited` : 429, ou 403 avec `Retry-After` ou `X-RateLimit-Remaining: 0`, `api`).
///
/// Sujet : le compte ; détail : statut, message de l'API, `retry-after` ou `reset`.
pub(crate) fn http_error(account: &GitHubAccount, reply: &Reply) -> Error {
    let status = reply.status.as_u16();
    let message = api_message(&reply.text);
    if status == 403 {
        if let Some(sso) = reply.header("x-github-sso").filter(|v| v.contains("required")) {
            let url = sso.split_once("url=").map_or("", |(_, url)| url.trim());
            return err!(SsoRequired, account.host_name()).detail(url);
        }
    }
    if matches!(status, 403 | 404) {
        if let (Some(granted), Some(accepted)) =
            (reply.header("x-oauth-scopes"), reply.header("x-accepted-oauth-scopes"))
        {
            let granted: Vec<&str> = granted.split(',').map(str::trim).collect();
            let accepted: Vec<&str> = accepted.split(',').map(str::trim).filter(|s| !s.is_empty()).collect();
            if let Some(first) = accepted.first() {
                if !accepted.iter().any(|scope| covers(&granted, scope)) {
                    return err!(MissingScope, *first).detail(format!("{status} {message}"));
                }
            }
        }
    }
    let code = status_code(reply.status, &reply.headers).unwrap_or(bestiaire_net::ErrorCode::Api);
    let mut detail = format!("{status} {message}");
    if let Some(retry_after) = reply.header("retry-after") {
        detail.push_str(&format!(" (retry-after: {retry_after})"));
    } else if code == bestiaire_net::ErrorCode::RateLimited {
        if let Some(reset) = reply.header("x-ratelimit-reset") {
            detail.push_str(&format!(" (reset: {reset})"));
        }
    }
    Error::from(bestiaire_net::Error::new(code))
        .subject(account.label())
        .detail(detail)
}

/// Erreur des erreurs d'une réponse GraphQL : portée absente (`INSUFFICIENT_SCOPES`, ou
/// accès refusé à un projet), limite de débit, accès refusé, introuvable, ou message de
/// l'API. `None` s'il n'y en a pas.
pub fn graphql_error(account: &GitHubAccount, errors: &[GraphqlError], scope: Option<&str>) -> Option<Error> {
    if errors.is_empty() {
        return None;
    }
    // GitHub renvoie une erreur par champ refusé : messages identiques dédoublonnés.
    let mut messages: Vec<&str> = Vec::new();
    for e in errors {
        if !messages.contains(&e.message.as_str()) {
            messages.push(&e.message);
        }
    }
    let message = messages.join(" ; ");
    let has = |kind: &str| errors.iter().any(|e| e.kind.as_deref() == Some(kind));
    if has("INSUFFICIENT_SCOPES")
        || messages
            .iter()
            .any(|m| m.contains("has not been granted the required scopes"))
    {
        let wanted = messages
            .iter()
            .find_map(|m| required_scope(m))
            .or(scope.map(str::to_owned))
            .unwrap_or_default();
        return Some(err!(MissingScope, wanted).detail(message));
    }
    if has("RATE_LIMITED") || has("RATE_LIMIT") {
        return Some(err!(RateLimited, account.label()).detail(message));
    }
    if has("FORBIDDEN") {
        // Jeton à granularité fine sans la permission voulue : aucune portée nommée.
        if let Some(scope) = scope {
            return Some(err!(MissingScope, scope).detail(message));
        }
        return Some(err!(Forbidden, account.label()).detail(message));
    }
    if has("NOT_FOUND") {
        return Some(err!(NotFound, account.label()).detail(message));
    }
    Some(err!(Api, account.label()).detail(message))
}

/// Portée citée par GitHub : « … requires one of the following scopes: ['read:project'] … ».
pub fn required_scope(message: &str) -> Option<String> {
    let start = message.find("following scopes: [")? + "following scopes: [".len();
    let scope: String = message[start..]
        .trim_start_matches(['\'', '"'])
        .chars()
        .take_while(|c| !matches!(c, '\'' | '"' | ']' | ','))
        .collect();
    Some(scope.trim().to_owned()).filter(|s| !s.is_empty())
}

/// Éléments d'une page REST : le tableau, ou son champ `field`.
fn page_items(body: &Value, field: Option<&str>) -> Vec<Value> {
    let list = match field {
        Some(field) => &body[field],
        None => body,
    };
    list.as_array().cloned().unwrap_or_default()
}

/// En-tête `Link` (RFC 8288) : `<url>; rel="next", <url>; rel="last"` → `(rel, url)`.
pub fn parse_link(header: &str) -> Vec<(String, String)> {
    header
        .split(',')
        .filter_map(|part| {
            let (target, params) = part.split_once(';')?;
            let url = target.trim().strip_prefix('<')?.strip_suffix('>')?;
            let rel = params.split(';').find_map(|p| {
                let (name, value) = p.split_once('=')?;
                (name.trim() == "rel").then(|| value.trim().trim_matches('"').to_owned())
            })?;
            Some((rel, url.to_owned()))
        })
        .collect()
}

/// Lien d'une page, s'il pointe vers la même origine que la première (adresse relative
/// admise).
fn same_origin(link: &str, first: &Url) -> Option<Url> {
    let url = first.join(link).ok()?;
    (url.origin() == first.origin()).then_some(url)
}

fn page_number(url: &Url) -> Option<usize> {
    url.query_pairs().find(|(k, _)| k == "page")?.1.parse().ok()
}

/// La première page avec `page=n`.
fn with_page(first: &Url, n: usize) -> Url {
    let mut url = first.clone();
    let pairs: Vec<(String, String)> = first
        .query_pairs()
        .filter(|(k, _)| k != "page")
        .map(|(k, v)| (k.into_owned(), v.into_owned()))
        .collect();
    url.query_pairs_mut()
        .clear()
        .extend_pairs(pairs)
        .append_pair("page", &n.to_string());
    url
}

/// Message d'une réponse en erreur de GitHub : `message`, complété par `errors[]` (chaînes,
/// ou objets `message` / `code` + `field`) d'un 422 de validation.
pub(crate) fn api_message(body: &str) -> String {
    let message = bestiaire_net::api_message(body);
    let Ok(json) = serde_json::from_str::<Value>(body) else {
        return message;
    };
    if json["message"].as_str().is_none() {
        return message;
    }
    let details: Vec<String> = json["errors"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|e| {
            text(e).or_else(|| text(&e["message"])).or_else(|| {
                let code = e["code"].as_str()?;
                Some(match e["field"].as_str() {
                    Some(field) => format!("{field} {code}"),
                    None => code.to_owned(),
                })
            })
        })
        .collect();
    if details.is_empty() {
        message
    } else {
        format!("{message} : {}", details.join(" ; "))
    }
}

/// Code d'erreur « introuvable » précisé : `NotFound` devient `code` avec `subject`, le détail
/// gardé ; les autres erreurs passent telles quelles.
pub(crate) fn not_found_as(error: Error, code: ErrorCode, subject: impl Into<String>) -> Error {
    if error.code == ErrorCode::NotFound {
        let mut precise = Error::new(code).subject(subject);
        precise.detail = error.detail;
        precise
    } else {
        error
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn en_tete_link() {
        let links = parse_link(
            r#"<https://api.github.com/user/repos?per_page=100&page=2>; rel="next", <https://api.github.com/user/repos?per_page=100&page=7>; rel="last""#,
        );
        assert_eq!(links.len(), 2);
        assert_eq!(links[0].0, "next");
        assert_eq!(
            links[1],
            (
                "last".into(),
                "https://api.github.com/user/repos?per_page=100&page=7".into()
            )
        );
        assert!(parse_link("").is_empty());
        assert!(parse_link("n'importe quoi").is_empty());

        let first = Url::parse("https://api.github.com/user/repos?sort=updated&per_page=100").unwrap();
        let last = same_origin(&links[1].1, &first).unwrap();
        assert_eq!(page_number(&last), Some(7));
        assert_eq!(
            with_page(&first, 3).as_str(),
            "https://api.github.com/user/repos?sort=updated&per_page=100&page=3"
        );
        // Jamais vers un autre hôte.
        assert!(same_origin("https://ailleurs.example/x?page=2", &first).is_none());
        assert_eq!(
            same_origin("/user/repos?page=2", &first).unwrap().as_str(),
            "https://api.github.com/user/repos?page=2"
        );
    }

    #[test]
    fn messages_de_validation() {
        assert_eq!(
            api_message(
                r#"{"message":"Validation Failed","errors":[{"resource":"Issue","code":"missing_field","field":"title"}]}"#
            ),
            "Validation Failed : title missing_field"
        );
        assert_eq!(
            api_message(r#"{"message":"Unprocessable Entity","errors":["Can not approve your own pull request"]}"#),
            "Unprocessable Entity : Can not approve your own pull request"
        );
        assert_eq!(api_message(r#"{"message":"Not Found"}"#), "Not Found");
    }

    #[test]
    fn portee_citee() {
        assert_eq!(
            required_scope("Your token has not been granted the required scopes to execute this query. The 'id' field requires one of the following scopes: ['read:project'], but your token has only been granted the: ['repo'] scopes.").as_deref(),
            Some("read:project")
        );
        assert_eq!(required_scope("autre chose"), None);
    }

    #[test]
    fn limites_lues_dans_les_en_tetes() {
        let mut headers = HeaderMap::new();
        for (name, value) in [
            ("x-ratelimit-limit", "5000"),
            ("x-ratelimit-remaining", "4990"),
            ("x-ratelimit-used", "10"),
            ("x-ratelimit-reset", "1790848800"),
            ("x-ratelimit-resource", "core"),
        ] {
            headers.insert(name, value.parse().unwrap());
        }
        let rate = RateLimit::from_headers(&headers).unwrap();
        assert_eq!(rate.remaining, 4990);
        assert_eq!(rate.reset, 1_790_848_800);
        assert_eq!(rate.resource.as_deref(), Some("core"));
        assert_eq!(RateLimit::from_headers(&HeaderMap::new()), None);
    }
}
