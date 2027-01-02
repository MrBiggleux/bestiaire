//! Connecteur Webhook : envoie une page (ou n'importe quel JSON) vers une URL : Zapier, n8n,
//! Make, Home Assistant, un script maison… (`post`), ou une notification mise en forme pour
//! Teams, Slack, Discord, Google Chat ou Mattermost (`send`, [`message`]).
//!
//! Repris d'Inkoi `crates/notylus-connectors/src/webhook.rs` (d5ddf2a). Écarts : client de
//! `bestiaire-net` gardé d'un envoi à l'autre (user agent de l'application), erreurs codées.

mod message;

/// Détail de l'erreur `invalidUrl` d'un webhook entrant de connecteur Office 365 (Teams),
/// retiré par Microsoft : passer par un webhook Workflows.
pub const RETIRED_TEAMS_CONNECTOR: &str = "office365-connector";

pub use message::{Fact, WebhookLevel, WebhookMessage, WebhookService, parse_facts, payload, retired_teams_connector};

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
                actions: vec![
                    ActionSpec::new(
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
                    ),
                    ActionSpec::new(
                        "send",
                        "Notifier",
                        "Notification mise en forme pour le service (carte adaptative Teams, Slack, Discord, Google Chat, Mattermost, JSON générique)",
                        json!({
                            "type": "object",
                            "required": ["url", "service", "message"],
                            "properties": {
                                "url": {"type": "string", "format": "uri"},
                                "service": {"enum": ["teams", "slack", "discord", "google-chat", "mattermost", "generic"]},
                                "message": {
                                    "type": "object",
                                    "properties": {
                                        "level": {"enum": ["info", "success", "warning", "error"]},
                                        "title": {"type": "string"},
                                        "text": {"type": "string"},
                                        "facts": {"type": "array", "items": {"type": "object", "properties": {"name": {"type": "string"}, "value": {"type": "string"}}}},
                                        "link": {"type": "string"},
                                        "linkText": {"type": "string"},
                                        "source": {"type": "string"},
                                        "context": {"type": "object"}
                                    }
                                }
                            }
                        }),
                    ),
                ],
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
        let body = match action {
            "post" => input["payload"].clone(),
            "send" => {
                let service: WebhookService = serde_json::from_value(input["service"].clone())
                    .map_err(|e| Error::invalid_input("service").detail(e))?;
                let message: WebhookMessage = serde_json::from_value(input["message"].clone())
                    .map_err(|e| Error::invalid_input("message").detail(e))?;
                let url = input["url"].as_str().unwrap_or_default();
                if service == WebhookService::Teams && retired_teams_connector(url) {
                    // Jamais l'adresse entière : son chemin porte la signature du webhook.
                    let host = Url::parse(url).ok().and_then(|u| u.host_str().map(str::to_owned));
                    return Err(err!(InvalidUrl, host.unwrap_or_default()).detail(RETIRED_TEAMS_CONNECTOR));
                }
                payload(service, &message)
            }
            other => return Err(err!(UnknownAction, other)),
        };
        let status = self
            .post(input["url"].as_str().ok_or_else(|| Error::invalid_input("url"))?, &body)
            .await?;
        Ok(json!({ "status": status }))
    }
}

impl WebhookConnector {
    /// Envoie `body` en JSON ; rend le statut tel quel, même en erreur : c'est au service d'en
    /// juger. Jamais répété.
    pub async fn post(&self, url: &str, body: &Value) -> Result<u16> {
        let parsed = Url::parse(url).ok();
        // Jamais l'adresse entière, là non plus : l'hôte seul, ou rien si elle est illisible.
        let host = parsed
            .as_ref()
            .and_then(|u| u.host_str())
            .unwrap_or_default()
            .to_owned();
        let url = parsed
            .filter(|u| matches!(u.scheme(), "http" | "https"))
            .ok_or_else(|| err!(InvalidUrl, host))?;
        let client = self.client.as_ref().map_err(Clone::clone)?;
        let response = client.send_unchecked(client.post(url).json(body)).await?;
        Ok(response.status().as_u16())
    }

    /// Notification mise en forme pour `service`, envoyée une fois ; rend le statut.
    pub async fn send(&self, url: &str, service: WebhookService, message: &WebhookMessage) -> Result<u16> {
        self.invoke("send", json!({ "url": url, "service": service, "message": message }))
            .await
            .map(|r| r["status"].as_u64().unwrap_or_default() as u16)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ErrorCode;
    use crate::error::err;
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
    async fn never_reports_the_whole_address() {
        // Le chemin d'un webhook est son secret : aucune erreur ne doit le porter.
        let free = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .unwrap()
            .local_addr()
            .unwrap();
        let webhook = WebhookConnector::local(config());
        for (url, code, subject) in [
            (
                format!("http://{free}/services/T0/secret-path?sig=secret-param"),
                ErrorCode::Network,
                Some("127.0.0.1"),
            ),
            (
                "ftp://example.com/secret-path".to_owned(),
                ErrorCode::InvalidUrl,
                Some("example.com"),
            ),
            ("hooks example com secret-path".to_owned(), ErrorCode::InvalidUrl, None),
        ] {
            let error = webhook.post(&url, &json!({})).await.unwrap_err();
            assert_eq!(error.code, code, "{error}");
            assert_eq!(error.subject.as_deref(), subject, "{error}");
            let text = format!("{} {error}", serde_json::to_string(&error).unwrap());
            assert!(!text.contains("secret"), "{text}");
        }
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

    #[tokio::test]
    async fn sends_a_formatted_notification() {
        let (base, seen) = serve_replies(vec![("POST /slack", vec![Reply::json(200, "{}")])]).await;
        let webhook = WebhookConnector::local(config());
        let message = WebhookMessage {
            level: WebhookLevel::Error,
            title: "Build de Shop.sln en échec".into(),
            text: "3 erreurs".into(),
            ..Default::default()
        };
        let status = webhook
            .send(&format!("{base}/slack"), WebhookService::Slack, &message)
            .await
            .unwrap();
        assert_eq!(status, 200);
        let request = seen.lock().unwrap()[0].clone();
        assert!(request.contains(r##""color":"#E01E5A""##), "{request}");
        assert!(request.contains("❌ Build de Shop.sln en échec"), "{request}");

        let retired = webhook
            .invoke(
                "send",
                json!({ "url": "https://contoso.webhook.office.com/webhookb2/x", "service": "teams", "message": {} }),
            )
            .await;
        assert_eq!(
            retired.unwrap_err(),
            err!(InvalidUrl, "contoso.webhook.office.com").detail(RETIRED_TEAMS_CONNECTOR)
        );
        let unknown = webhook
            .invoke("send", json!({ "url": base, "service": "fax", "message": {} }))
            .await;
        assert_eq!(unknown.unwrap_err().subject.as_deref(), Some("service"));
        // Rien d'autre n'est parti.
        assert_eq!(seen.lock().unwrap().len(), 1);
    }
}
