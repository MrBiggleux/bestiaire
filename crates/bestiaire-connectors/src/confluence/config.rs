//! Sites Confluence configurés par l'utilisateur : Cloud (`*.atlassian.net`, API sous `/wiki`)
//! ou auto-hébergés (Server / Data Center), avec les mêmes identifiants que Jira.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::atlassian::{
    AtlassianAuth, AtlassianSite, Deployment, check_unique, complete_site, keep_token, normalize_base_url, redact_sites,
};
use crate::{Error, Result};

/// Identifiants d'un compte Atlassian : les mêmes formes que pour Jira (anonyme, e-mail + jeton
/// d'API ou identifiant + mot de passe, jeton d'accès personnel).
pub type ConfluenceAuth = AtlassianAuth;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfluenceSite {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    /// Adresse du site, sans `/wiki` sur Cloud : `https://acme.atlassian.net`.
    pub base_url: String,
    #[serde(default)]
    pub deployment: Deployment,
    pub auth: ConfluenceAuth,
    /// Serveur du réseau local (Data Center interne), déclaré par l'utilisateur.
    #[serde(default)]
    pub local_network: bool,
}

impl ConfluenceSite {
    /// Racine de l'API REST v1 : `…/wiki/rest/api` sur Cloud, `…/rest/api` en auto-hébergé.
    pub fn api(&self) -> String {
        format!("{}/rest/api", self.web_base())
    }

    /// Racine des pages web : `…/wiki` sur Cloud, l'adresse du site en auto-hébergé.
    pub fn web_base(&self) -> String {
        match self.deployment {
            Deployment::Cloud => format!("{}/wiki", self.base_url),
            Deployment::Server => self.base_url.clone(),
        }
    }
}

impl AtlassianSite for ConfluenceSite {
    fn id(&self) -> &str {
        &self.id
    }
    fn name(&self) -> &str {
        &self.name
    }
    fn deployment(&self) -> Deployment {
        self.deployment
    }
    fn auth(&self) -> &AtlassianAuth {
        &self.auth
    }
    fn local_network(&self) -> bool {
        self.local_network
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfluenceConfig {
    #[serde(default)]
    pub sites: Vec<ConfluenceSite>,
}

/// `acme.atlassian.net/wiki/` → `https://acme.atlassian.net` sur Cloud ; en auto-hébergé, le
/// chemin de base (`/confluence`) est gardé.
pub fn normalize_site_url(input: &str, deployment: Deployment) -> Result<String> {
    let url = normalize_base_url(input)?;
    Ok(match deployment {
        Deployment::Cloud => url.strip_suffix("/wiki").unwrap_or(&url).to_owned(),
        Deployment::Server => url,
    })
}

impl ConfluenceConfig {
    /// Configuration sans secrets, pour l'interface : chaque jeton est remplacé par `hasToken`.
    pub fn redacted(&self) -> Value {
        redact_sites(serde_json::to_value(self).unwrap_or_default())
    }

    /// Valide une configuration reçue de l'interface et complète les jetons omis à partir de
    /// la configuration précédente (même site, même type d'authentification).
    pub fn from_input(input: Value, previous: &ConfluenceConfig) -> Result<ConfluenceConfig> {
        let mut config: ConfluenceConfig =
            serde_json::from_value(input).map_err(|e| Error::invalid_input("sites").detail(e))?;
        for (index, site) in config.sites.iter_mut().enumerate() {
            site.base_url = normalize_site_url(&site.base_url, site.deployment)?;
            complete_site(index, &site.base_url, &mut site.id, &mut site.name);
            let old = previous.sites.iter().find(|old| old.id == site.id).map(|old| &old.auth);
            keep_token(&mut site.auth, old);
        }
        check_unique(config.sites.iter().map(|s| s.id.as_str()))?;
        Ok(config)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ErrorCode;
    use serde_json::json;

    #[test]
    fn site_urls() {
        assert_eq!(
            normalize_site_url("acme.atlassian.net/wiki/", Deployment::Cloud).unwrap(),
            "https://acme.atlassian.net"
        );
        assert_eq!(
            normalize_site_url("https://intranet.fr/confluence/", Deployment::Server).unwrap(),
            "https://intranet.fr/confluence"
        );
        assert_eq!(
            normalize_site_url("file:///etc/passwd", Deployment::Server)
                .unwrap_err()
                .code,
            ErrorCode::InvalidUrl
        );
        let site = |deployment| ConfluenceSite {
            id: "x".into(),
            name: "x".into(),
            base_url: "https://acme.atlassian.net".into(),
            deployment,
            auth: ConfluenceAuth::None,
            local_network: false,
        };
        assert_eq!(
            site(Deployment::Cloud).api(),
            "https://acme.atlassian.net/wiki/rest/api"
        );
        assert_eq!(site(Deployment::Server).api(), "https://acme.atlassian.net/rest/api");
    }

    #[test]
    fn secrets_are_redacted_and_kept() {
        let input = json!({ "sites": [{
            "id": "acme", "baseUrl": "acme.atlassian.net/wiki",
            "auth": { "type": "basic", "username": "moi@acme.fr", "token": "secret" }
        }]});
        let config = ConfluenceConfig::from_input(input, &ConfluenceConfig::default()).unwrap();
        assert_eq!(config.sites[0].base_url, "https://acme.atlassian.net");
        let redacted = config.redacted();
        assert_eq!(redacted["sites"][0]["auth"]["hasToken"], true);
        assert!(!redacted.to_string().contains("secret"));
        let again = ConfluenceConfig::from_input(redacted, &config).unwrap();
        assert_eq!(again, config);
    }

    #[test]
    fn duplicate_ids_are_rejected() {
        let site = json!({ "id": "x", "baseUrl": "a.atlassian.net", "auth": { "type": "none" } });
        let error =
            ConfluenceConfig::from_input(json!({ "sites": [site.clone(), site] }), &ConfluenceConfig::default());
        assert_eq!(error.unwrap_err(), crate::error::err!(DuplicateSite, "x"));
    }
}
