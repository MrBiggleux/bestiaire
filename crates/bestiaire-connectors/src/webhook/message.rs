//! Messages de notification mis en forme pour chaque service : Microsoft Teams (webhook
//! Workflows, carte adaptative), Slack, Discord, Google Chat, Mattermost, ou JSON générique.
//!
//! Repris de Makeneko `crates/makeneko-core/src/actions/notify.rs` (cartes, couleurs,
//! détails, lien, longueurs maximales de chaque service) et de Baku
//! `src-tauri/src/connectors/webhooks.rs` (charge générique enrichie par l'application).
//! Écarts : aucun texte de l'interface (le libellé d'un lien sans texte est son hôte),
//! source et champs propres de la charge générique donnés par l'application (`source`,
//! `context`).
//!
//! Teams : les webhooks entrants des connecteurs Office 365 sont retirés (2026) ; le message
//! part vers un webhook **Workflows** (Power Automate, modèle « Envoyer des alertes de webhook à
//! un canal »), en carte adaptative dans l'enveloppe `message` / `attachments`. Une adresse de
//! connecteur retiré est refusée ([`retired_teams_connector`] : erreur `invalidUrl`, détail
//! [`super::RETIRED_TEAMS_CONNECTOR`]).

use bestiaire_net::reqwest::Url;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

/// Service destinataire : la forme du message en dépend.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum WebhookService {
    /// Microsoft Teams, par un webhook Workflows (Power Automate) : carte adaptative.
    #[default]
    Teams,
    Slack,
    Discord,
    GoogleChat,
    Mattermost,
    /// JSON simple (`source`, `level`, `title`, `text`, `facts`, `link`, puis `context`).
    Generic,
}

/// Niveau d'une notification : couleur et pictogramme du message.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum WebhookLevel {
    #[default]
    Info,
    Success,
    Warning,
    Error,
}

/// Détail `nom : valeur` (un nom vide : une valeur seule).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Fact {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub value: String,
}

impl Fact {
    pub fn new(name: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            value: value.into(),
        }
    }
}

/// Message à envoyer, textes déjà traduits par l'application.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct WebhookMessage {
    pub level: WebhookLevel,
    /// Une ligne ; vide : la première ligne du texte en tient lieu.
    pub title: String,
    /// Lignes de plus (Markdown simple pour Teams, Slack, Discord).
    pub text: String,
    pub facts: Vec<Fact>,
    /// Adresse ouverte par le bouton ou le titre.
    pub link: String,
    /// Libellé du lien ; vide : son hôte.
    pub link_text: String,
    /// Application d'origine (`Baku`), dans la charge générique.
    pub source: String,
    /// Champs propres à l'application, ajoutés à la charge générique (`event`, `durationMs`…).
    pub context: Map<String, Value>,
}

/// Détails `Nom: valeur`, un par ligne (une ligne sans `:` devient une valeur sans nom).
pub fn parse_facts(text: &str) -> Vec<Fact> {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|line| match line.split_once(':') {
            // `https://…` est une valeur, pas un nom suivi de `//…`.
            Some((name, value)) if !name.trim().is_empty() && !value.starts_with("//") => {
                Fact::new(name.trim(), value.trim())
            }
            _ => Fact::new("", line),
        })
        .collect()
}

/// Adresse d'un connecteur Office 365 (webhook entrant de Teams, retiré par Microsoft).
pub fn retired_teams_connector(url: &str) -> bool {
    let host = Url::parse(url.trim())
        .ok()
        .and_then(|u| u.host_str().map(str::to_ascii_lowercase))
        .unwrap_or_default();
    host.ends_with(".webhook.office.com") || host == "outlook.office.com"
}

/// Coupe un texte trop long pour le service, en le signalant.
fn clip(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_owned();
    }
    let kept: String = text.chars().take(max.saturating_sub(1)).collect();
    format!("{kept}…")
}

fn icon(level: WebhookLevel) -> &'static str {
    match level {
        WebhookLevel::Info => "ℹ️",
        WebhookLevel::Success => "✅",
        WebhookLevel::Warning => "⚠️",
        WebhookLevel::Error => "❌",
    }
}

/// Couleur du niveau (bandeau Slack, Mattermost, Discord), en RGB.
fn color(level: WebhookLevel) -> u32 {
    match level {
        WebhookLevel::Info => 0x1D9BD1,
        WebhookLevel::Success => 0x2EB67D,
        WebhookLevel::Warning => 0xECB22E,
        WebhookLevel::Error => 0xE01E5A,
    }
}

fn level_name(level: WebhookLevel) -> &'static str {
    match level {
        WebhookLevel::Info => "info",
        WebhookLevel::Success => "success",
        WebhookLevel::Warning => "warning",
        WebhookLevel::Error => "error",
    }
}

impl WebhookMessage {
    /// Titre avec le pictogramme du niveau (ou la première ligne du texte, sans titre).
    fn heading(&self) -> String {
        let title = if self.title.trim().is_empty() {
            self.text.lines().next().unwrap_or_default().trim()
        } else {
            self.title.trim()
        };
        format!("{} {title}", icon(self.level))
    }

    /// Texte sous le titre : vide quand le texte sert de titre.
    fn body(&self) -> &str {
        if self.title.trim().is_empty() {
            ""
        } else {
            self.text.trim()
        }
    }

    /// Libellé du lien : son texte, sinon l'hôte de l'adresse.
    fn link_label(&self) -> String {
        let text = self.link_text.trim();
        if !text.is_empty() {
            return text.to_owned();
        }
        Url::parse(self.link.trim())
            .ok()
            .and_then(|u| u.host_str().map(str::to_owned))
            .unwrap_or_else(|| self.link.trim().to_owned())
    }
}

/// Texte Slack (mrkdwn) : `&`, `<` et `>` échappés.
fn slack_escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// Corps JSON envoyé au service pour un message.
pub fn payload(service: WebhookService, message: &WebhookMessage) -> Value {
    let link = message.link.trim();
    let body = message.body();
    match service {
        WebhookService::Teams => {
            let color = match message.level {
                WebhookLevel::Info => "Accent",
                WebhookLevel::Success => "Good",
                WebhookLevel::Warning => "Warning",
                WebhookLevel::Error => "Attention",
            };
            let mut blocks = vec![json!({
                "type": "TextBlock",
                "text": message.heading(),
                "weight": "Bolder",
                "size": "Medium",
                "color": color,
                "wrap": true,
            })];
            if !body.is_empty() {
                blocks.push(json!({ "type": "TextBlock", "text": clip(body, 20_000), "wrap": true }));
            }
            if !message.facts.is_empty() {
                let facts: Vec<Value> = message
                    .facts
                    .iter()
                    .map(|f| json!({ "title": f.name, "value": f.value }))
                    .collect();
                blocks.push(json!({ "type": "FactSet", "facts": facts }));
            }
            let mut card = json!({
                "$schema": "http://adaptivecards.io/schemas/adaptive-card.json",
                "type": "AdaptiveCard",
                "version": "1.4",
                "msteams": { "width": "Full" },
                "body": blocks,
            });
            if !link.is_empty() {
                card["actions"] = json!([{ "type": "Action.OpenUrl", "title": message.link_label(), "url": link }]);
            }
            json!({
                "type": "message",
                "attachments": [{
                    "contentType": "application/vnd.microsoft.card.adaptive",
                    "contentUrl": null,
                    "content": card,
                }],
            })
        }
        WebhookService::Slack | WebhookService::Mattermost => {
            let slack = service == WebhookService::Slack;
            let fields: Vec<Value> = message
                .facts
                .iter()
                .map(|f| json!({ "title": f.name, "value": f.value, "short": true }))
                .collect();
            let heading = message.heading();
            let heading = if slack { slack_escape(&heading) } else { heading };
            let mut attachment = json!({
                "color": format!("#{:06X}", color(message.level)),
                "fallback": heading,
                "title": heading,
                "fields": fields,
                "mrkdwn_in": ["text"],
            });
            if !body.is_empty() {
                attachment["text"] = Value::String(if slack {
                    clip(&slack_escape(body), 3_000)
                } else {
                    clip(body, 16_000)
                });
            }
            if !link.is_empty() {
                attachment["title_link"] = Value::String(link.to_owned());
                attachment["footer"] = Value::String(message.link_label());
            }
            json!({ "text": heading, "attachments": [attachment] })
        }
        WebhookService::Discord => {
            let fields: Vec<Value> = message
                .facts
                .iter()
                .take(25)
                .map(|f| {
                    let zero_width = |s: &str| {
                        if s.is_empty() {
                            "\u{200b}".to_owned()
                        } else {
                            s.to_owned()
                        }
                    };
                    json!({
                        "name": clip(&zero_width(&f.name), 256),
                        "value": clip(&zero_width(&f.value), 1_024),
                        "inline": true,
                    })
                })
                .collect();
            let mut embed = json!({
                "title": clip(&message.heading(), 256),
                "color": color(message.level),
                "fields": fields,
            });
            if !body.is_empty() {
                embed["description"] = Value::String(clip(body, 4_096));
            }
            if !link.is_empty() {
                embed["url"] = Value::String(link.to_owned());
            }
            // `content` : le texte de la notification du téléphone (comme Baku), l'embed le détail.
            json!({ "content": clip(&message.heading(), 2_000), "embeds": [embed] })
        }
        WebhookService::GoogleChat => {
            let mut widgets = Vec::new();
            if !body.is_empty() {
                widgets.push(json!({ "textParagraph": { "text": clip(body, 4_000) } }));
            }
            for fact in &message.facts {
                widgets.push(json!({ "decoratedText": { "topLabel": fact.name, "text": fact.value } }));
            }
            if !link.is_empty() {
                widgets.push(json!({ "buttonList": { "buttons": [{
                    "text": message.link_label(),
                    "onClick": { "openLink": { "url": link } },
                }] } }));
            }
            let mut card = json!({ "header": { "title": clip(&message.heading(), 200) } });
            if !widgets.is_empty() {
                card["sections"] = json!([{ "widgets": widgets }]);
            }
            let id = if message.source.trim().is_empty() {
                "bestiaire".to_owned()
            } else {
                message.source.trim().to_ascii_lowercase()
            };
            json!({ "text": message.heading(), "cardsV2": [{ "cardId": id, "card": card }] })
        }
        WebhookService::Generic => {
            let facts: Map<String, Value> = message
                .facts
                .iter()
                .map(|f| (f.name.clone(), Value::String(f.value.clone())))
                .collect();
            let mut value = json!({
                "source": message.source.trim(),
                "level": level_name(message.level),
                "title": message.title.trim(),
                "text": message.text,
                "facts": facts,
                "link": link,
            });
            if let Some(object) = value.as_object_mut() {
                for (key, item) in &message.context {
                    object.entry(key.clone()).or_insert_with(|| item.clone());
                }
            }
            value
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn message() -> WebhookMessage {
        WebhookMessage {
            level: WebhookLevel::Error,
            title: "Analyse Veracode".into(),
            text: "2 failles **critiques** <script>".into(),
            facts: parse_facts("Projet: Kinoko\nVersion: 6.2\nsans nom"),
            link: "https://ci.example.com/build/42".into(),
            link_text: "Voir le build".into(),
            source: "Makeneko".into(),
            context: Map::new(),
        }
    }

    #[test]
    fn details_du_message() {
        assert_eq!(
            parse_facts("A: 1\n\n https://x.example.com/a:b \nB:"),
            vec![
                Fact::new("A", "1"),
                Fact::new("", "https://x.example.com/a:b"),
                Fact::new("B", "")
            ]
        );
        assert!(retired_teams_connector(
            "https://contoso.webhook.office.com/webhookb2/x"
        ));
        assert!(!retired_teams_connector(
            "https://prod-12.westeurope.logic.azure.com/workflows/x"
        ));
    }

    #[test]
    fn carte_adaptative_teams() {
        let value = payload(WebhookService::Teams, &message());
        assert_eq!(value["type"], "message");
        let attachment = &value["attachments"][0];
        assert_eq!(attachment["contentType"], "application/vnd.microsoft.card.adaptive");
        let card = &attachment["content"];
        assert_eq!(card["type"], "AdaptiveCard");
        assert_eq!(card["version"], "1.4");
        assert_eq!(card["body"][0]["text"], "❌ Analyse Veracode");
        assert_eq!(card["body"][0]["color"], "Attention");
        assert_eq!(card["body"][1]["text"], "2 failles **critiques** <script>");
        assert_eq!(card["body"][2]["facts"][1]["title"], "Version");
        assert_eq!(card["actions"][0]["type"], "Action.OpenUrl");
        assert_eq!(card["actions"][0]["title"], "Voir le build");
    }

    #[test]
    fn autres_services() {
        let slack = payload(WebhookService::Slack, &message());
        assert_eq!(slack["attachments"][0]["color"], "#E01E5A");
        assert_eq!(
            slack["attachments"][0]["text"],
            "2 failles **critiques** &lt;script&gt;"
        );
        assert_eq!(slack["attachments"][0]["fields"][0]["title"], "Projet");
        let mattermost = payload(WebhookService::Mattermost, &message());
        assert_eq!(mattermost["attachments"][0]["text"], "2 failles **critiques** <script>");
        let discord = payload(WebhookService::Discord, &message());
        assert_eq!(discord["content"], "❌ Analyse Veracode");
        assert_eq!(discord["embeds"][0]["color"], 0xE01E5A);
        assert_eq!(discord["embeds"][0]["fields"][2]["name"], "\u{200b}");
        assert_eq!(discord["embeds"][0]["url"], "https://ci.example.com/build/42");
        let chat = payload(WebhookService::GoogleChat, &message());
        assert_eq!(chat["cardsV2"][0]["cardId"], "makeneko");
        let widgets = &chat["cardsV2"][0]["card"]["sections"][0]["widgets"];
        assert_eq!(widgets[1]["decoratedText"]["topLabel"], "Projet");
        assert_eq!(
            widgets[4]["buttonList"]["buttons"][0]["onClick"]["openLink"]["url"],
            "https://ci.example.com/build/42"
        );
    }

    #[test]
    fn charge_generique_et_message_court() {
        let mut message = message();
        message.context.insert("event".into(), json!("build"));
        message.context.insert("durationMs".into(), json!(1200));
        // Un champ propre ne remplace jamais un champ commun.
        message.context.insert("level".into(), json!("autre"));
        let generic = payload(WebhookService::Generic, &message);
        assert_eq!(generic["source"], "Makeneko");
        assert_eq!(generic["level"], "error");
        assert_eq!(generic["facts"]["Projet"], "Kinoko");
        assert_eq!(generic["event"], "build");
        assert_eq!(generic["durationMs"], 1200);

        // Sans titre : le texte devient le titre ; sans libellé, le lien montre son hôte.
        let short = WebhookMessage {
            text: "Build réussi".into(),
            level: WebhookLevel::Success,
            link: "https://ci.example.com/42".into(),
            ..Default::default()
        };
        let card = payload(WebhookService::Teams, &short);
        let content = &card["attachments"][0]["content"];
        assert_eq!(content["body"][0]["text"], "✅ Build réussi");
        assert_eq!(content["body"].as_array().map(Vec::len), Some(1));
        assert_eq!(content["actions"][0]["title"], "ci.example.com");
        // Message reçu en JSON (camelCase, niveaux en kebab-case).
        let parsed: WebhookMessage = serde_json::from_value(json!({
            "level": "warning", "title": "T", "facts": [{ "name": "a", "value": "b" }], "linkText": "Ouvrir"
        }))
        .unwrap();
        assert_eq!(parsed.level, WebhookLevel::Warning);
        assert_eq!(parsed.link_text, "Ouvrir");
        assert_eq!(serde_json::to_value(WebhookService::GoogleChat).unwrap(), "google-chat");
    }
}
