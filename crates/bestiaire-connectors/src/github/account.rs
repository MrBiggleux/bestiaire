//! Comptes GitHub : hôte (github.com ou GitHub Enterprise Server), identifiants (jeton
//! d'accès personnel ou jeton OAuth obtenu par connexion par code) et adresses des API.
//!
//! Repris de Gitsune ae9906a (`src-tauri/src/accounts.rs` : `Account`, hôte normalisé ;
//! `providers/github.rs` : `api`, `graphql`). Écarts : l'adresse de l'API se déduit de l'hôte
//! sans `gitsune_core`, un serveur interne n'est joignable que déclaré `localNetwork`, et
//! l'authentification distingue le jeton personnel du jeton OAuth.

use bestiaire_net::reqwest::Url;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::atlassian::check_unique;
use crate::error::err;
use crate::{Error, Result};

/// Hôte de GitHub « public » (API sur `api.github.com`).
pub const GITHUB_COM: &str = "github.com";

/// Identifiants d'un compte GitHub. Le jeton ne quitte jamais le moteur : l'interface reçoit
/// `hasToken` ([`GitHubConfig::redacted`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum GitHubAuth {
    /// Lecture anonyme des dépôts publics (60 requêtes par heure, ni GraphQL ni journaux).
    None,
    /// Jeton d'accès personnel, classique (`ghp_…`) ou à granularité fine (`github_pat_…`).
    Pat {
        #[serde(default)]
        token: String,
    },
    /// Jeton OAuth (`gho_…`) obtenu par la connexion par code ([`super::device`]), avec les
    /// portées accordées.
    Oauth {
        #[serde(default)]
        token: String,
        #[serde(default)]
        scopes: Vec<String>,
    },
}

impl GitHubAuth {
    /// Jeton, s'il y en a un (vide : aucun).
    pub fn token(&self) -> Option<&str> {
        match self {
            Self::None => None,
            Self::Pat { token } | Self::Oauth { token, .. } => Some(token.as_str()).filter(|t| !t.is_empty()),
        }
    }

    fn token_mut(&mut self) -> Option<&mut String> {
        match self {
            Self::None => None,
            Self::Pat { token } | Self::Oauth { token, .. } => Some(token),
        }
    }

    pub fn is_anonymous(&self) -> bool {
        self.token().is_none()
    }
}

/// Compte GitHub configuré par l'utilisateur.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GitHubAccount {
    #[serde(default)]
    pub id: String,
    /// Nom affiché, sujet des erreurs (l'hôte par défaut).
    #[serde(default)]
    pub name: String,
    /// `github.com`, l'hôte d'un GitHub Enterprise Server (`ghe.acme.fr`, port admis), ou
    /// une origine `http://…` pour un serveur interne sans TLS.
    #[serde(default = "default_host")]
    pub host: String,
    pub auth: GitHubAuth,
    /// Identifiant du compte chez GitHub, lu à la vérification ou à la connexion.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub login: Option<String>,
    /// Serveur du réseau local (GitHub Enterprise Server interne) : l'utilisateur lève pour
    /// ce compte la protection contre les adresses locales et privées.
    #[serde(default)]
    pub local_network: bool,
    /// Application OAuth de la connexion par code sur ce serveur (GitHub Enterprise Server :
    /// une application enregistrée sur le serveur) ; à défaut, celle de l'application.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub oauth_client_id: Option<String>,
    /// Racine de l'API REST imposée, quand elle ne se déduit pas de l'hôte (adresse d'API
    /// saisie telle quelle : proxy d'API, serveur de test) ; voir [`GitHubAccount::from_api_url`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub api_root: Option<String>,
}

fn default_host() -> String {
    GITHUB_COM.into()
}

impl GitHubAccount {
    /// Compte réduit à un hôte et des identifiants : ce qu'une application qui garde ses
    /// propres comptes (Gitsune) passe à chaque appel.
    pub fn new(host: &str, auth: GitHubAuth) -> Result<Self> {
        let host = normalize_host(host)?;
        Ok(Self {
            id: host.clone(),
            name: String::new(),
            host,
            auth,
            login: None,
            local_network: false,
            oauth_client_id: None,
            api_root: None,
        })
    }

    /// Compte d'après l'adresse de son API REST, telle qu'un utilisateur la saisit :
    /// `https://api.github.com` (ou vide) → github.com, `https://ghe.acme.fr/api/v3` →
    /// `ghe.acme.fr` ; toute autre adresse est gardée comme racine de l'API ([`Self::api_root`]),
    /// son origine comme hôte. Protocole autre que `http(s)` : [`crate::ErrorCode::InvalidUrl`].
    pub fn from_api_url(api_url: &str, auth: GitHubAuth) -> Result<Self> {
        let url = api_url.trim().trim_end_matches('/');
        if url.is_empty() || url.eq_ignore_ascii_case("https://api.github.com") {
            return Self::new(GITHUB_COM, auth);
        }
        let parsed = Url::parse(url).map_err(|_| err!(InvalidUrl, api_url))?;
        let host = parsed
            .host_str()
            .filter(|h| !h.is_empty())
            .ok_or_else(|| err!(InvalidUrl, api_url))?;
        let origin = match parsed.port() {
            Some(port) => format!("{}://{host}:{port}", parsed.scheme()),
            None => format!("{}://{host}", parsed.scheme()),
        };
        let mut account = Self::new(&origin, auth)?;
        let normalized = parsed.as_str().trim_end_matches('/');
        if account.api_url() != normalized {
            account.api_root = Some(normalized.to_owned());
        }
        Ok(account)
    }

    /// Compte de github.com avec un jeton (personnel ou OAuth, peu importe pour les appels).
    pub fn with_token(host: &str, token: impl Into<String>) -> Result<Self> {
        Self::new(host, GitHubAuth::Pat { token: token.into() })
    }

    pub fn local_network(mut self, local: bool) -> Self {
        self.local_network = local;
        self
    }

    /// Nom affiché, sinon l'hôte : sujet des erreurs.
    pub fn label(&self) -> &str {
        if self.name.is_empty() {
            self.host_name()
        } else {
            &self.name
        }
    }

    /// Hôte sans protocole (`ghe.acme.fr:8443`).
    pub fn host_name(&self) -> &str {
        self.host.split_once("://").map_or(&self.host, |(_, h)| h)
    }

    pub fn is_dotcom(&self) -> bool {
        self.host == GITHUB_COM
    }

    /// Adresse du site web (`https://github.com`, `https://ghe.acme.fr`).
    pub fn web_url(&self) -> String {
        if self.host.contains("://") {
            self.host.clone()
        } else {
            format!("https://{}", self.host)
        }
    }

    /// Racine de l'API REST : `https://api.github.com`, `https://<hôte>/api/v3` (GHES), ou la
    /// racine imposée ([`Self::api_root`]).
    pub fn api_url(&self) -> String {
        if let Some(root) = self.api_root.as_deref().filter(|r| !r.is_empty()) {
            return root.trim_end_matches('/').to_owned();
        }
        if self.is_dotcom() {
            "https://api.github.com".into()
        } else {
            format!("{}/api/v3", self.web_url())
        }
    }

    /// Point d'accès GraphQL : `https://api.github.com/graphql`, `https://<hôte>/api/graphql` ;
    /// avec une racine imposée, `<racine>/graphql`.
    pub fn graphql_url(&self) -> String {
        if let Some(root) = self.api_root.as_deref().filter(|r| !r.is_empty()) {
            return format!("{}/graphql", root.trim_end_matches('/'));
        }
        if self.is_dotcom() {
            "https://api.github.com/graphql".into()
        } else {
            format!("{}/api/graphql", self.web_url())
        }
    }
}

/// `https://GitHub.com/moi` → `github.com` ; `api.github.com` et `www.github.com` →
/// `github.com` ; `ghe.acme.fr:8443/` → `ghe.acme.fr:8443`. Une origine `http://` est gardée
/// telle quelle (serveur interne sans TLS). Autre protocole ou hôte vide :
/// [`crate::ErrorCode::InvalidUrl`].
pub fn normalize_host(input: &str) -> Result<String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Ok(GITHUB_COM.into());
    }
    let with_scheme = if trimmed.contains("://") {
        trimmed.to_owned()
    } else {
        format!("https://{trimmed}")
    };
    let url = Url::parse(&with_scheme).map_err(|_| err!(InvalidUrl, input))?;
    let host = url
        .host_str()
        .filter(|h| !h.is_empty())
        .ok_or_else(|| err!(InvalidUrl, input))?;
    let host = host.to_ascii_lowercase();
    let host = match host.as_str() {
        "api.github.com" | "www.github.com" => GITHUB_COM.to_owned(),
        _ => host,
    };
    let with_port = match url.port() {
        Some(port) => format!("{host}:{port}"),
        None => host,
    };
    match url.scheme() {
        "https" => Ok(with_port),
        "http" if with_port != GITHUB_COM => Ok(format!("http://{with_port}")),
        _ => Err(err!(InvalidUrl, input)),
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GitHubConfig {
    #[serde(default)]
    pub accounts: Vec<GitHubAccount>,
}

impl GitHubConfig {
    /// Configuration sans secrets, pour l'interface : chaque jeton est remplacé par
    /// `hasToken` (un jeton laissé vide à l'enregistrement conserve l'ancien).
    pub fn redacted(&self) -> Value {
        let mut value = serde_json::to_value(self).unwrap_or_default();
        for account in value["accounts"].as_array_mut().into_iter().flatten() {
            let auth = &mut account["auth"];
            if let Some(token) = auth.get("token").and_then(Value::as_str) {
                let has_token = !token.is_empty();
                auth["token"] = Value::String(String::new());
                auth["hasToken"] = Value::Bool(has_token);
            }
        }
        value
    }

    /// Valide une configuration reçue de l'interface : hôtes normalisés, identifiants et noms
    /// complétés, jetons omis repris de la configuration précédente (même compte, même type
    /// d'authentification).
    pub fn from_input(input: Value, previous: &GitHubConfig) -> Result<GitHubConfig> {
        let mut config: GitHubConfig =
            serde_json::from_value(input).map_err(|e| Error::invalid_input("accounts").detail(e))?;
        for (index, account) in config.accounts.iter_mut().enumerate() {
            account.host = normalize_host(&account.host)?;
            if account.id.trim().is_empty() {
                account.id = format!("{}-{index}", account.host_name());
            }
            if account.name.trim().is_empty() {
                account.name = account.host_name().to_owned();
            }
            account.oauth_client_id = account.oauth_client_id.take().filter(|c| !c.trim().is_empty());
            account.api_root = account
                .api_root
                .take()
                .map(|r| r.trim().trim_end_matches('/').to_owned())
                .filter(|r| !r.is_empty());
            let old = previous.accounts.iter().find(|old| old.id == account.id);
            keep_token(&mut account.auth, old.map(|o| &o.auth));
        }
        check_unique(config.accounts.iter().map(|a| a.id.as_str()))?;
        Ok(config)
    }
}

/// Jeton omis par l'interface (elle ne le voit jamais) : celui du même compte, s'il garde le
/// même type d'authentification.
fn keep_token(auth: &mut GitHubAuth, previous: Option<&GitHubAuth>) {
    let previous = previous.filter(|old| std::mem::discriminant(*old) == std::mem::discriminant(&*auth));
    if let (Some(token), Some(old)) = (auth.token_mut().filter(|t| t.is_empty()), previous) {
        *token = old.token().unwrap_or_default().to_owned();
        if let (GitHubAuth::Oauth { scopes, .. }, GitHubAuth::Oauth { scopes: old, .. }) = (auth, old) {
            if scopes.is_empty() {
                scopes.clone_from(old);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ErrorCode;
    use serde_json::json;

    #[test]
    fn hotes_normalises() {
        assert_eq!(normalize_host("").unwrap(), "github.com");
        assert_eq!(normalize_host("https://GitHub.com/MrBiggleux").unwrap(), "github.com");
        assert_eq!(normalize_host("api.github.com").unwrap(), "github.com");
        assert_eq!(normalize_host("ghe.acme.fr:8443/").unwrap(), "ghe.acme.fr:8443");
        assert_eq!(normalize_host("http://ghe.interne").unwrap(), "http://ghe.interne");
        assert_eq!(
            normalize_host("http://github.com").unwrap_err().code,
            ErrorCode::InvalidUrl
        );
        assert_eq!(normalize_host("ftp://ghe").unwrap_err().code, ErrorCode::InvalidUrl);
    }

    #[test]
    fn adresses_des_api() {
        let dotcom = GitHubAccount::with_token("github.com", "t").unwrap();
        assert_eq!(dotcom.api_url(), "https://api.github.com");
        assert_eq!(dotcom.graphql_url(), "https://api.github.com/graphql");
        assert_eq!(dotcom.web_url(), "https://github.com");
        let ghes = GitHubAccount::with_token("ghe.acme.fr", "t").unwrap();
        assert_eq!(ghes.api_url(), "https://ghe.acme.fr/api/v3");
        assert_eq!(ghes.graphql_url(), "https://ghe.acme.fr/api/graphql");
        let internal = GitHubAccount::with_token("http://ghe.interne:8080", "t").unwrap();
        assert_eq!(internal.api_url(), "http://ghe.interne:8080/api/v3");
        assert_eq!(internal.label(), "ghe.interne:8080");
    }

    #[test]
    fn adresse_d_api_saisie() {
        let auth = || GitHubAuth::Pat { token: "t".into() };
        let dotcom = GitHubAccount::from_api_url("https://api.github.com/", auth()).unwrap();
        assert!(dotcom.is_dotcom());
        assert_eq!(dotcom.api_root, None);
        assert!(GitHubAccount::from_api_url("", auth()).unwrap().is_dotcom());
        let ghes = GitHubAccount::from_api_url("https://GHE.acme.fr/api/v3", auth()).unwrap();
        assert_eq!((ghes.host.as_str(), ghes.api_root.as_deref()), ("ghe.acme.fr", None));
        assert_eq!(ghes.graphql_url(), "https://ghe.acme.fr/api/graphql");
        // Adresse qui ne se déduit pas de l'hôte : gardée telle quelle.
        let mock = GitHubAccount::from_api_url("http://127.0.0.1:8080/", auth()).unwrap();
        assert_eq!(mock.host, "http://127.0.0.1:8080");
        assert_eq!(mock.api_url(), "http://127.0.0.1:8080");
        assert_eq!(mock.graphql_url(), "http://127.0.0.1:8080/graphql");
        assert_eq!(
            GitHubAccount::from_api_url("ftp://ghe", auth()).unwrap_err().code,
            ErrorCode::InvalidUrl
        );
        assert_eq!(
            GitHubAccount::from_api_url("pas une adresse", auth()).unwrap_err().code,
            ErrorCode::InvalidUrl
        );
    }

    #[test]
    fn secrets_masques_et_gardes() {
        let input = json!({ "accounts": [{
            "id": "perso", "auth": { "type": "oauth", "token": "gho_secret", "scopes": ["repo"] }
        }]});
        let config = GitHubConfig::from_input(input, &GitHubConfig::default()).unwrap();
        assert_eq!(config.accounts[0].host, "github.com");
        assert_eq!(config.accounts[0].name, "github.com");
        let redacted = config.redacted();
        assert_eq!(redacted["accounts"][0]["auth"]["token"], "");
        assert_eq!(redacted["accounts"][0]["auth"]["hasToken"], true);
        assert!(!redacted.to_string().contains("gho_secret"));
        // L'interface renvoie la version masquée : jeton et portées conservés…
        let again = GitHubConfig::from_input(redacted, &config).unwrap();
        assert_eq!(again, config);
        // …sauf si le type d'authentification change.
        let pat = json!({ "accounts": [{ "id": "perso", "auth": { "type": "pat" } }]});
        let changed = GitHubConfig::from_input(pat, &config).unwrap();
        assert_eq!(changed.accounts[0].auth, GitHubAuth::Pat { token: String::new() });
        assert!(changed.accounts[0].auth.is_anonymous());

        let twice = json!({ "accounts": [
            { "id": "a", "auth": { "type": "none" } }, { "id": "a", "auth": { "type": "none" } }
        ]});
        assert_eq!(
            GitHubConfig::from_input(twice, &GitHubConfig::default())
                .unwrap_err()
                .code,
            ErrorCode::DuplicateSite
        );
    }
}
