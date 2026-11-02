//! Connecteur Webhook : envoie une page (ou n'importe quel JSON) vers une URL : Zapier, n8n,
//! Make, Home Assistant, un script maison…
//!
//! Repris d'Inkoi `crates/notylus-connectors/src/webhook.rs` (d5ddf2a). Écarts : client de
//! `bestiaire-net` gardé d'un envoi à l'autre (user agent de l'application), erreurs codées.

use std::time::Duration;

use async_trait::async_trait;
use bestiaire_net::reqwest::Url;
use bestiaire_net::{ClientConfig, HttpClient, Scope};
use serde_json::{Value, json};

use crate::error::err;
use crate::{ActionSpec, Connector, ConnectorManifest, Error, Permission, Result};

/// Délai d'un envoi : un service d'automatisation répond vite, ou traite en différé.
const TIMEOUT: Duration = Duration::from_secs(15);

/// Seules les adresses de l'internet public sont acceptées (`bestiaire-net`) : ni l'ordinateur,
/// ni le réseau local, redirections comprises. Un accès local explicite (n8n auto-hébergé…)
/// demandera un réglage dédié. Un `POST` n'est jamais renvoyé une seconde fois.
pub struct WebhookConnector {
    manifest: ConnectorManifest,
    client: Result<HttpClient>,
}

impl WebhookConnector {
    /// `client` : réglages du client HTTP de l'application ; la portée est toujours ramenée à
    /// l'internet public, le délai à 15 s.
    pub fn new(client: ClientConfig) -> Self {
        Self::with_scope(client, Scope::Public)
    }

    /// Pour les tests : un faux serveur local.
    #[cfg(test)]
    fn local(client: ClientConfig) -> Self {
        Self::with_scope(client, Scope::LocalNetwork)
    }

    fn with_scope(client: ClientConfig, scope: Scope) -> Self {
        Self {
            manifest: ConnectorManifest {
                id: "webhook".into(),
                name: "Webhook".into(),
                version: env!("CARGO_PKG_VERSION").into(),
                description: "Envoie du contenu en JSON vers une URL (n8n, Zapier, Make…)".into(),
                permissions: vec![
                    Permission::Network {
                        hosts: vec!["*".into()],
                    },
                    Permission::ReadPages,
                ],
                actions: vec![ActionSpec::new(
                    "post",
                    "Envoyer",
                    "POST du contenu JSON vers l'URL indiquée",
                    json!({
                        "type": "object",
                        "required": ["url", "payload"],
                        "properties": {
                            "url": {"type": "string", "format": "uri"},
                            "payload": {}
                        }
                    }),
                )],
                credentials_from: None,
            },
            client: client.timeout(TIMEOUT).scope(scope).build().map_err(Error::from),
        }
    }
}

#[async_trait]
impl Connector for WebhookConnector {
    fn manifest(&self) -> &ConnectorManifest {
        &self.manifest
    }

    async fn invoke(&self, action: &str, input: Value) -> Result<Value> {
        if action != "post" {
            return Err(err!(UnknownAction, action));
        }
        let text = input["url"].as_str().ok_or_else(|| Error::invalid_input("url"))?;
        let url = Url::parse(text)
            .ok()
            .filter(|u| matches!(u.scheme(), "http" | "https"))
            .ok_or_else(|| err!(InvalidUrl, text))?;
        let client = self.client.as_ref().map_err(Clone::clone)?;
        // Le statut est rendu tel quel, même en erreur : c'est au service d'en juger.
        let response = client.send_unchecked(client.post(url).json(&input["payload"])).await?;
        Ok(json!({ "status": response.status().as_u16() }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ErrorCode;
    use crate::testing::{Reply, serve_replies};
    use bestiaire_net::AppIdentity;

    fn config() -> ClientConfig {
        ClientConfig::new(AppIdentity::new("Bestiaire", "1.2.3")).no_proxy()
    }

    #[tokio::test]
    async fn rejects_non_http_urls() {
        let result = WebhookConnector::new(config())
            .invoke("post", json!({"url": "file:///etc/passwd", "payload": {}}))
            .await;
        assert_eq!(result.unwrap_err().code, ErrorCode::InvalidUrl);
        let missing = WebhookConnector::new(config()).invoke("post", json!({})).await;
        assert_eq!(missing.unwrap_err(), Error::invalid_input("url"));
    }

    #[tokio::test]
    async fn rejects_local_and_private_addresses() {
        for url in [
            "http://127.0.0.1:5678/webhook",
            "http://[::1]/",
            "http://192.168.1.10/",
            "http://169.254.169.254/latest/meta-data",
        ] {
            let result = WebhookConnector::new(config())
                .invoke("post", json!({"url": url, "payload": {}}))
                .await;
            assert_eq!(result.unwrap_err().code, ErrorCode::Blocked, "{url}");
        }
    }

    #[tokio::test]
    async fn posts_once_and_returns_the_status() {
        let (base, seen) = serve_replies(vec![("POST /hook", vec![Reply::json(503, "{}")])]).await;
        let webhook = WebhookConnector::local(config());
        let result = webhook
            .invoke(
                "post",
                json!({"url": format!("{base}/hook"), "payload": {"titre": "Note"}}),
            )
            .await
            .unwrap();
        assert_eq!(result, json!({ "status": 503 }));
        let seen = seen.lock().unwrap().clone();
        // Un POST n'est pas repris, et le user agent est celui de l'application.
        assert_eq!(seen.len(), 1);
        assert!(seen[0].contains("Bestiaire/1.2.3"), "{}", seen[0]);
        assert!(seen[0].contains(r#"| {"titre":"Note"} |"#), "{}", seen[0]);
    }
}
