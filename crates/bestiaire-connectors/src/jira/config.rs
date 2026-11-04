//! Sites Jira configurés par l'utilisateur : Cloud ou auto-hébergés (Server / Data Center),
//! avec leurs identifiants. L'hébergement est un choix explicite du site (`deployment`).

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::atlassian::{
    AtlassianAuth, AtlassianSite, Deployment, check_unique, complete_site, keep_token, normalize_base_url, redact_sites,
};
use crate::{Error, Result};

/// Identifiants d'un site Jira (ceux d'un compte Atlassian).
pub type JiraAuth = AtlassianAuth;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JiraSite {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    pub base_url: String,
    #[serde(default)]
    pub deployment: Deployment,
    pub auth: JiraAuth,
    /// Projet utilisé pour les recherches sans précision (facultatif).
    #[serde(default)]
    pub default_project: Option<String>,
    /// Serveur du réseau local (Data Center interne) : l'utilisateur lève pour ce site la
    /// protection contre les adresses locales et privées.
    #[serde(default)]
    pub local_network: bool,
}

impl AtlassianSite for JiraSite {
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
pub struct JiraConfig {
    #[serde(default)]
    pub sites: Vec<JiraSite>,
}

impl JiraConfig {
    /// Configuration sans secrets, pour l'interface : chaque jeton est remplacé par
    /// `hasToken` (un jeton laissé vide à l'enregistrement conserve l'ancien).
    pub fn redacted(&self) -> Value {
        redact_sites(serde_json::to_value(self).unwrap_or_default())
    }

    /// Valide une configuration reçue de l'interface et complète les jetons omis
    /// à partir de la configuration précédente (même site, même type d'authentification).
    pub fn from_input(input: Value, previous: &JiraConfig) -> Result<JiraConfig> {
        let mut config: JiraConfig =
            serde_json::from_value(input).map_err(|e| Error::invalid_input("sites").detail(e))?;
        for (index, site) in config.sites.iter_mut().enumerate() {
            site.base_url = normalize_base_url(&site.base_url)?;
            complete_site(index, &site.base_url, &mut site.id, &mut site.name);
            site.default_project = site
                .default_project
                .take()
                .map(|p| p.trim().to_ascii_uppercase())
                .filter(|p| !p.is_empty());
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
    fn secrets_masques_et_gardes() {
        let input = json!({ "sites": [{
            "id": "acme", "baseUrl": "acme.atlassian.net",
            "auth": { "type": "basic", "username": "moi@acme.fr", "token": "secret" }
        }]});
        let config = JiraConfig::from_input(input, &JiraConfig::default()).unwrap();
        assert_eq!(config.sites[0].name, "acme.atlassian.net");
        assert_eq!(config.sites[0].deployment, Deployment::Cloud);
        assert!(!config.sites[0].local_network);
        let redacted = config.redacted();
        assert_eq!(redacted["sites"][0]["auth"]["token"], "");
        assert_eq!(redacted["sites"][0]["auth"]["hasToken"], true);
        assert!(!redacted.to_string().contains("secret"));

        // L'interface renvoie la version masquée : le jeton est conservé…
        let again = JiraConfig::from_input(redacted, &config).unwrap();
        assert_eq!(again, config);
        // …sauf si le type d'authentification change.
        let bearer =
            json!({ "sites": [{ "id": "acme", "baseUrl": "acme.atlassian.net", "auth": { "type": "bearer" } }]});
        let changed = JiraConfig::from_input(bearer, &config).unwrap();
        assert_eq!(changed.sites[0].auth, JiraAuth::Bearer { token: String::new() });
    }

    #[test]
    fn identifiants_en_double_et_adresses_invalides_refuses() {
        let site = json!({ "id": "x", "baseUrl": "a.atlassian.net", "auth": { "type": "none" } });
        let error = JiraConfig::from_input(json!({ "sites": [site.clone(), site] }), &JiraConfig::default());
        assert_eq!(error.unwrap_err().code, ErrorCode::DuplicateSite);
        let bad = json!({ "sites": [{ "baseUrl": "file:///etc", "auth": { "type": "none" } }] });
        assert_eq!(
            JiraConfig::from_input(bad, &JiraConfig::default()).unwrap_err().code,
            ErrorCode::InvalidUrl
        );
        let unreadable = json!({ "sites": [{ "auth": { "type": "magie" } }] });
        assert_eq!(
            JiraConfig::from_input(unreadable, &JiraConfig::default())
                .unwrap_err()
                .code,
            ErrorCode::InvalidInput
        );
    }
}
