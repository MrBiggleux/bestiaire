//! Client HTTP commun : identité de l'application (user agent), délais, portée réseau
//! ([`Scope`]), redirections et nouvelles tentatives ([`RetryPolicy`]).

use std::sync::Arc;
use std::time::Duration;

use reqwest::{ClientBuilder, IntoUrl, Method, RequestBuilder, Response};

use crate::retry::RetryPolicy;
use crate::ssrf::{self, PublicResolver, Scope};
use crate::{Result, check_status, net_error};

/// Nom et version de l'application, pour le user agent (`Gitsune/0.4.0`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppIdentity {
    pub name: String,
    pub version: String,
}

impl AppIdentity {
    /// `AppIdentity::new("Gitsune", env!("CARGO_PKG_VERSION"))`.
    pub fn new(name: impl Into<String>, version: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            version: version.into(),
        }
    }

    /// `Nom/version`.
    pub fn user_agent(&self) -> String {
        format!("{}/{}", self.name, self.version)
    }
}

/// Réglages d'un [`HttpClient`]. Par défaut : internet public seulement, 30 s par requête,
/// 10 s pour se connecter, 5 redirections, proxy du système, 3 tentatives.
#[derive(Debug, Clone)]
pub struct ClientConfig {
    identity: AppIdentity,
    timeout: Duration,
    connect_timeout: Duration,
    max_redirects: usize,
    scope: Scope,
    system_proxy: bool,
    retry: RetryPolicy,
}

impl ClientConfig {
    pub fn new(identity: AppIdentity) -> Self {
        Self {
            identity,
            timeout: Duration::from_secs(30),
            connect_timeout: Duration::from_secs(10),
            max_redirects: 5,
            scope: Scope::Public,
            system_proxy: true,
            retry: RetryPolicy::default(),
        }
    }

    /// Délai total d'une requête (réponse lue comprise).
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    pub fn connect_timeout(mut self, timeout: Duration) -> Self {
        self.connect_timeout = timeout;
        self
    }

    pub fn max_redirects(mut self, max: usize) -> Self {
        self.max_redirects = max;
        self
    }

    /// Lève la protection contre la SSRF : l'ordinateur et le réseau local deviennent
    /// joignables. Seulement pour un serveur que l'utilisateur a lui-même déclaré (Jira ou
    /// Confluence Data Center, GitHub Enterprise Server…), jamais pour une adresse venue d'un
    /// document ou d'un lien.
    pub fn allow_local_network(mut self) -> Self {
        self.scope = Scope::LocalNetwork;
        self
    }

    pub fn scope(mut self, scope: Scope) -> Self {
        self.scope = scope;
        self
    }

    /// Ignore le proxy du système (tests contre un faux serveur local, par exemple).
    pub fn no_proxy(mut self) -> Self {
        self.system_proxy = false;
        self
    }

    pub fn retry(mut self, retry: RetryPolicy) -> Self {
        self.retry = retry;
        self
    }

    /// Constructeur reqwest réglé (user agent, délais, résolveur, redirections, proxy).
    fn builder(&self) -> ClientBuilder {
        let mut builder = reqwest::Client::builder()
            .user_agent(self.identity.user_agent())
            .timeout(self.timeout)
            .connect_timeout(self.connect_timeout)
            .redirect(ssrf::redirect_policy(self.max_redirects, self.scope));
        if self.scope == Scope::Public {
            builder = builder.dns_resolver(Arc::new(PublicResolver));
        }
        if !self.system_proxy {
            builder = builder.no_proxy();
        }
        builder
    }

    pub fn build(self) -> Result<HttpClient> {
        self.build_with(|builder| builder)
    }

    /// Comme [`Self::build`], avec des réglages en plus (en-têtes par défaut, certificat d'une
    /// autorité interne…). Ne pas y changer le résolveur ni la politique de redirection : ils
    /// portent la protection contre la SSRF.
    pub fn build_with(self, customize: impl FnOnce(ClientBuilder) -> ClientBuilder) -> Result<HttpClient> {
        let client = customize(self.builder()).build().map_err(net_error)?;
        Ok(HttpClient {
            client,
            scope: self.scope,
            retry: self.retry,
        })
    }
}

/// Client HTTP de la suite : vérifie l'adresse, reprend les requêtes idempotentes et rend des
/// erreurs codées. Bon marché à cloner (le pool de connexions est partagé).
#[derive(Debug, Clone)]
pub struct HttpClient {
    client: reqwest::Client,
    scope: Scope,
    retry: RetryPolicy,
}

impl HttpClient {
    /// Client reqwest sous-jacent, pour un usage que ce crate ne couvre pas (flux…). Les
    /// adresses IP écrites en clair n'y sont pas vérifiées : appeler [`ssrf::check_url`].
    pub fn reqwest(&self) -> &reqwest::Client {
        &self.client
    }

    pub fn scope(&self) -> Scope {
        self.scope
    }

    pub fn request(&self, method: Method, url: impl IntoUrl) -> RequestBuilder {
        self.client.request(method, url)
    }

    pub fn get(&self, url: impl IntoUrl) -> RequestBuilder {
        self.client.get(url)
    }

    pub fn post(&self, url: impl IntoUrl) -> RequestBuilder {
        self.client.post(url)
    }

    pub fn put(&self, url: impl IntoUrl) -> RequestBuilder {
        self.client.put(url)
    }

    pub fn patch(&self, url: impl IntoUrl) -> RequestBuilder {
        self.client.patch(url)
    }

    pub fn delete(&self, url: impl IntoUrl) -> RequestBuilder {
        self.client.delete(url)
    }

    /// Envoie une requête et rend la réponse si elle a réussi (statut 2xx), une erreur codée
    /// sinon. Les requêtes idempotentes sont reprises selon la [`RetryPolicy`] ; les autres
    /// (`POST`, `PATCH`) partent une seule fois.
    pub async fn send(&self, request: RequestBuilder) -> Result<Response> {
        check_status(self.execute(request, false).await?).await
    }

    /// Comme [`Self::send`], mais reprend aussi une requête non idempotente : à réserver à
    /// celles qui ne modifient rien (lecture GraphQL en `POST`).
    pub async fn send_retrying(&self, request: RequestBuilder) -> Result<Response> {
        check_status(self.execute(request, true).await?).await
    }

    /// Comme [`Self::send`] (adresse vérifiée, mêmes reprises), mais rend aussi une réponse en
    /// erreur (4xx, 5xx) : seul un échec de transport est une erreur. Pour un appelant qui lit
    /// le corps d'un refus (clés citées par Jira dans un 400) ou rend le statut tel quel
    /// (webhook) ; [`crate::status_code`] et [`check_status`] restent à sa disposition.
    pub async fn send_unchecked(&self, request: RequestBuilder) -> Result<Response> {
        self.execute(request, false).await
    }

    /// [`Self::send_unchecked`] et [`Self::send_retrying`] à la fois : reprend aussi une requête
    /// non idempotente et rend la réponse quel que soit son statut. Pour une lecture GraphQL
    /// en `POST` dont l'appelant lit lui-même les erreurs (en-têtes de GitHub : portées, SSO).
    pub async fn send_unchecked_retrying(&self, request: RequestBuilder) -> Result<Response> {
        self.execute(request, true).await
    }

    /// Envoie avec les reprises de la [`RetryPolicy`] ; rend la dernière réponse, quel que soit
    /// son statut.
    async fn execute(&self, request: RequestBuilder, retry_any: bool) -> Result<Response> {
        let mut request = request.build().map_err(net_error)?;
        ssrf::check_url(request.url(), self.scope)?;
        let retryable = retry_any || is_idempotent(request.method());
        let mut attempt = 1;
        loop {
            // Copie gardée pour la tentative suivante ; impossible pour un corps en flux.
            let next = if retryable && attempt < self.retry.max_attempts {
                request.try_clone()
            } else {
                None
            };
            let result = self.client.execute(request).await;
            let delay = next.as_ref().and_then(|_| match &result {
                Ok(response) => self.retry.delay_after(attempt, response.status(), response.headers()),
                // Connexion impossible (serveur qui redémarre) : la requête n'est pas partie.
                Err(e) if e.is_connect() && !ssrf::is_blocked(e) => Some(self.retry.backoff(attempt)),
                Err(_) => None,
            });
            match (next, delay) {
                (Some(next), Some(delay)) => {
                    drop(result);
                    tokio::time::sleep(delay).await;
                    request = next;
                    attempt += 1;
                }
                _ => {
                    return result.map_err(net_error);
                }
            }
        }
    }
}

/// Méthodes qu'on peut répéter sans effet de plus (RFC 9110, § 9.2.2).
pub fn is_idempotent(method: &Method) -> bool {
    matches!(
        *method,
        Method::GET | Method::HEAD | Method::OPTIONS | Method::TRACE | Method::PUT | Method::DELETE
    )
}

/// Lit le corps JSON d'une réponse ; un corps illisible donne [`crate::ErrorCode::Api`].
pub async fn read_json<T: serde::de::DeserializeOwned>(response: Response) -> Result<T> {
    response.json().await.map_err(net_error)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn user_agent() {
        assert_eq!(AppIdentity::new("Gitsune", "0.4.0").user_agent(), "Gitsune/0.4.0");
    }

    #[test]
    fn methodes_idempotentes() {
        for m in [Method::GET, Method::HEAD, Method::PUT, Method::DELETE, Method::OPTIONS] {
            assert!(is_idempotent(&m), "{m}");
        }
        for m in [Method::POST, Method::PATCH] {
            assert!(!is_idempotent(&m), "{m}");
        }
    }

    #[test]
    fn reglages_par_defaut() {
        let client = ClientConfig::new(AppIdentity::new("Test", "1.0")).build().unwrap();
        assert_eq!(client.scope(), Scope::Public);
        assert_eq!(client.retry, RetryPolicy::default());
        let local = ClientConfig::new(AppIdentity::new("Test", "1.0"))
            .allow_local_network()
            .build()
            .unwrap();
        assert_eq!(local.scope(), Scope::LocalNetwork);
    }
}
