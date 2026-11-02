//! Contrat d'un connecteur (manifeste, actions, réglages) et registre de l'application.
//!
//! Repris d'Inkoi `crates/notylus-connectors/src/lib.rs` (d5ddf2a). Écarts : erreurs codées,
//! identifiants partagés déclarés dans le manifeste (`credentials_from`, au lieu d'un
//! `if id == "confluence"` dans l'application), connecteurs intégrés construits avec le client
//! de l'application (`with_builtins`).

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use async_trait::async_trait;
use bestiaire_net::ClientConfig;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::err;
use crate::{ConfluenceConnector, GitHubConnector, JiraConnector, Result, WebhookConnector};

/// Permissions déclarées, affichées à l'utilisateur avant activation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Permission {
    /// Accès réseau ; `*` signifie « n'importe quel hôte choisi par l'utilisateur ».
    Network {
        hosts: Vec<String>,
    },
    ReadPages,
    WritePages,
}

/// Action d'un connecteur. Le schéma JSON de ses paramètres permet de l'exposer telle quelle à
/// l'IA sous forme d'outil.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionSpec {
    pub id: String,
    pub title: String,
    pub description: String,
    /// Schéma JSON des paramètres attendus.
    pub input_schema: Value,
}

impl ActionSpec {
    pub fn new(id: &str, title: &str, description: &str, input_schema: Value) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            description: description.into(),
            input_schema,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConnectorManifest {
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    pub permissions: Vec<Permission>,
    pub actions: Vec<ActionSpec>,
    /// Connecteur dont un site peut prêter son jeton à un site de celui-ci, s'ils ont le même
    /// hôte (même compte Atlassian : Confluence ← Jira). Voir [`crate::credentials::borrow_tokens`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credentials_from: Option<String>,
}

#[async_trait]
pub trait Connector: Send + Sync {
    fn manifest(&self) -> &ConnectorManifest;
    async fn invoke(&self, action: &str, input: Value) -> Result<Value>;

    /// Réglages présentés à l'interface, secrets masqués ; `None` si le connecteur n'en a pas.
    fn config(&self) -> Option<Value> {
        None
    }

    /// Applique des réglages (validés par le connecteur) et renvoie la version à enregistrer,
    /// secrets compris, que l'application rechargera au démarrage.
    fn configure(&self, _config: Value) -> Result<Value> {
        Err(err!(NotConfigurable, self.manifest().id.clone()))
    }

    /// Reçoit les services de l'application (ouvrir le navigateur du système…).
    fn attach_host(&self, _host: Arc<dyn Host>) {}

    /// Ce que le connecteur a changé de lui-même pendant une action (compte connecté,
    /// cache), à enregistrer par l'application. Vide par défaut.
    fn take_updates(&self) -> ConnectorUpdates {
        ConnectorUpdates::default()
    }

    /// Cache enregistré à la session précédente (`ConnectorUpdates::cache`).
    fn restore_cache(&self, _cache: Value) {}
}

/// Services de l'application offerts aux connecteurs, qui ne dépendent pas de Tauri.
pub trait Host: Send + Sync {
    /// Ouvre une adresse dans le navigateur du système.
    fn open_url(&self, url: &str) -> std::result::Result<(), String>;
}

/// Changements faits par un connecteur pendant une action, à enregistrer.
#[derive(Debug, Default, PartialEq)]
pub struct ConnectorUpdates {
    /// Nouvelle configuration, secrets compris (comme celle renvoyée par `configure`).
    pub config: Option<Value>,
    /// Cache local (données lisibles hors ligne), sans secret.
    pub cache: Option<Value>,
}

/// État d'un connecteur tel que présenté à l'interface.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConnectorInfo {
    #[serde(flatten)]
    pub manifest: ConnectorManifest,
    pub enabled: bool,
}

/// Connecteurs de l'application : chacun n'est utilisable qu'une fois activé par l'utilisateur.
#[derive(Default)]
pub struct ConnectorRegistry {
    connectors: BTreeMap<String, Arc<dyn Connector>>,
    enabled: BTreeSet<String>,
}

impl ConnectorRegistry {
    /// Registre pré-rempli avec les connecteurs du kit (webhook, Jira, Confluence, GitHub),
    /// tous désactivés. `client` : réglages du client HTTP de l'application (user agent,
    /// délais) ; chaque connecteur garde l'internet public seulement, sauf pour un site
    /// déclaré sur le réseau local (`localNetwork`). La connexion par code de GitHub demande
    /// l'identifiant client de l'application : remplacer le connecteur par
    /// `register(Arc::new(GitHubConnector::new(…).with_oauth_client_id(…)))`.
    pub fn with_builtins(client: &ClientConfig) -> Self {
        let mut registry = Self::default();
        registry.register(Arc::new(WebhookConnector::new(client.clone())));
        registry.register(Arc::new(JiraConnector::new(client.clone())));
        registry.register(Arc::new(ConfluenceConnector::new(client.clone())));
        registry.register(Arc::new(GitHubConnector::new(client.clone())));
        registry
    }

    /// Donne à chaque connecteur les services de l'application.
    pub fn attach_host(&self, host: Arc<dyn Host>) {
        for connector in self.connectors.values() {
            connector.attach_host(host.clone());
        }
    }

    /// Ajoute un connecteur (ou remplace celui de même identifiant).
    pub fn register(&mut self, connector: Arc<dyn Connector>) {
        self.connectors.insert(connector.manifest().id.clone(), connector);
    }

    pub fn list(&self) -> Vec<ConnectorInfo> {
        self.connectors
            .iter()
            .map(|(id, c)| ConnectorInfo {
                manifest: c.manifest().clone(),
                enabled: self.enabled.contains(id),
            })
            .collect()
    }

    pub fn set_enabled(&mut self, id: &str, enabled: bool) -> Result<()> {
        if !self.connectors.contains_key(id) {
            return Err(err!(UnknownConnector, id));
        }
        if enabled {
            self.enabled.insert(id.to_owned());
        } else {
            self.enabled.remove(id);
        }
        Ok(())
    }

    pub fn enabled_ids(&self) -> Vec<String> {
        self.enabled.iter().cloned().collect()
    }

    /// Renvoie un connecteur, activé ou non (pour ses réglages).
    pub fn get(&self, id: &str) -> Result<Arc<dyn Connector>> {
        self.connectors
            .get(id)
            .cloned()
            .ok_or_else(|| err!(UnknownConnector, id))
    }

    /// Renvoie un connecteur activé. Le `Arc` permet d'appeler `invoke` sans garder de verrou
    /// sur le registre pendant l'appel réseau.
    pub fn get_enabled(&self, id: &str) -> Result<Arc<dyn Connector>> {
        let connector = self.get(id)?;
        if !self.enabled.contains(id) {
            return Err(err!(Disabled, id));
        }
        Ok(connector)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ErrorCode;
    use bestiaire_net::AppIdentity;
    use serde_json::json;

    struct Echo(ConnectorManifest);

    #[async_trait]
    impl Connector for Echo {
        fn manifest(&self) -> &ConnectorManifest {
            &self.0
        }
        async fn invoke(&self, action: &str, input: Value) -> Result<Value> {
            match action {
                "echo" => Ok(input),
                other => Err(err!(UnknownAction, other)),
            }
        }
    }

    fn echo() -> Arc<dyn Connector> {
        Arc::new(Echo(ConnectorManifest {
            id: "echo".into(),
            name: "Écho".into(),
            version: "1.0.0".into(),
            description: "Renvoie l'entrée".into(),
            permissions: vec![],
            actions: vec![],
            credentials_from: None,
        }))
    }

    #[tokio::test]
    async fn les_connecteurs_doivent_etre_actives() {
        let mut registry = ConnectorRegistry::default();
        registry.register(echo());
        let error = registry.get_enabled("echo").err().unwrap();
        assert_eq!(error.code, ErrorCode::Disabled);

        registry.set_enabled("echo", true).unwrap();
        let output = registry
            .get_enabled("echo")
            .unwrap()
            .invoke("echo", json!({"a": 1}))
            .await
            .unwrap();
        assert_eq!(output, json!({"a": 1}));
        assert!(registry.list()[0].enabled);
        let error = registry.get("echo").unwrap().configure(json!({})).unwrap_err();
        assert_eq!(error, err!(NotConfigurable, "echo"));
    }

    #[test]
    fn connecteur_inconnu_refuse() {
        let mut registry = ConnectorRegistry::with_builtins(&ClientConfig::new(AppIdentity::new("Test", "1.0")));
        assert_eq!(
            registry.set_enabled("nope", true).unwrap_err(),
            err!(UnknownConnector, "nope")
        );
        let ids: Vec<_> = registry.list().into_iter().map(|c| c.manifest.id).collect();
        assert_eq!(ids, ["confluence", "github", "jira", "webhook"]);
        // Tous désactivés par défaut.
        assert!(registry.list().iter().all(|c| !c.enabled));
    }

    #[test]
    fn identifiants_partages_declares_dans_le_manifeste() {
        let registry = ConnectorRegistry::with_builtins(&ClientConfig::new(AppIdentity::new("Test", "1.0")));
        let confluence = serde_json::to_value(&registry.list()[0]).unwrap();
        assert_eq!(confluence["credentialsFrom"], "jira");
        let jira = serde_json::to_value(&registry.list()[2]).unwrap();
        assert!(jira.get("credentialsFrom").is_none());
    }
}
