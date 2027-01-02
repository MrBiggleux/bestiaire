//! État des hébergeurs de code (pages de statut publiques, sans compte ni jeton) : GitHub et
//! Bitbucket (Statuspage d'Atlassian), Azure DevOps (API de santé de Microsoft), GitLab.com
//! (status.io). Une même forme pour tous : santé globale, services, incidents en cours.
//!
//! Rien de traduit : santés et étapes codées, noms des services et textes des incidents tels
//! que l'hébergeur les publie (en anglais). Une requête par lecture, à l'application de
//! l'espacer et de la mettre en cache (quelques minutes suffisent). GitHub Enterprise Server
//! et les GitLab auto-hébergés n'ont pas de page publique : pas de source.

use bestiaire_net::{ClientConfig, HttpClient, Scope};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::err;
use crate::github::UnixTime;
use crate::github::util::rfc3339;
use crate::{Error, Result};

/// Page de statut connue.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum StatusSource {
    Github,
    Bitbucket,
    AzureDevops,
    Gitlab,
}

impl StatusSource {
    pub const ALL: [Self; 4] = [Self::Github, Self::Bitbucket, Self::AzureDevops, Self::Gitlab];

    /// Adresse de l'API lue.
    pub fn api_url(self) -> &'static str {
        match self {
            Self::Github => "https://www.githubstatus.com/api/v2/summary.json",
            Self::Bitbucket => "https://bitbucket.status.atlassian.com/api/v2/summary.json",
            Self::AzureDevops => "https://status.dev.azure.com/_apis/status/health?api-version=7.1-preview.1",
            Self::Gitlab => "https://api.status.io/1.0/status/5b36dc6502d06804c08349f7",
        }
    }

    /// Page à ouvrir dans le navigateur.
    pub fn page_url(self) -> &'static str {
        match self {
            Self::Github => "https://www.githubstatus.com",
            Self::Bitbucket => "https://bitbucket.status.atlassian.com",
            Self::AzureDevops => "https://status.dev.azure.com",
            Self::Gitlab => "https://status.gitlab.com",
        }
    }

    /// Source d'un hébergeur d'après l'hôte de son adresse (`github.com`, `dev.azure.com`,
    /// `*.visualstudio.com`, `bitbucket.org`, `gitlab.com`) ; `None` pour un serveur
    /// auto-hébergé (GitHub Enterprise Server, GitLab, Bitbucket Data Center…).
    pub fn of_host(host: &str) -> Option<Self> {
        let host = host.trim().trim_end_matches('.').to_ascii_lowercase();
        let host = host.strip_prefix("www.").unwrap_or(&host);
        match host {
            "github.com" | "api.github.com" | "ssh.github.com" => Some(Self::Github),
            "bitbucket.org" | "api.bitbucket.org" => Some(Self::Bitbucket),
            "dev.azure.com" | "ssh.dev.azure.com" | "vs-ssh.visualstudio.com" => Some(Self::AzureDevops),
            h if h.ends_with(".visualstudio.com") => Some(Self::AzureDevops),
            "gitlab.com" => Some(Self::Gitlab),
            _ => None,
        }
    }
}

/// Santé d'un hébergeur, d'un service ou d'un incident, de la meilleure à la pire.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Health {
    Operational,
    /// Maintenance prévue en cours.
    Maintenance,
    /// Lenteurs ou incident mineur.
    Degraded,
    PartialOutage,
    MajorOutage,
}

/// Un service de l'hébergeur (Git Operations, API, Actions, Pipelines…).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServiceStatus {
    pub name: String,
    pub health: Health,
    /// Régions touchées (Azure DevOps : `EU`, `US`…), sinon rien.
    pub regions: Vec<String>,
}

/// Incident ou maintenance en cours.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Incident {
    pub name: String,
    pub impact: Health,
    /// Étape publiée (`investigating`, `identified`, `monitoring`, `in_progress`…).
    pub stage: String,
    /// Dernière mise à jour publiée, telle quelle.
    pub update: Option<String>,
    pub updated_at: Option<UnixTime>,
    pub url: Option<String>,
}

/// État d'un hébergeur.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HostStatus {
    pub source: StatusSource,
    /// La pire santé : indicateur global, services et incidents.
    pub health: Health,
    /// Résumé publié (« Partial System Outage »…).
    pub summary: Option<String>,
    pub services: Vec<ServiceStatus>,
    pub incidents: Vec<Incident>,
    pub page_url: String,
    pub updated_at: Option<UnixTime>,
}

fn text(value: &Value) -> Option<String> {
    value
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

fn time(value: &Value) -> Option<UnixTime> {
    value.as_str().and_then(rfc3339)
}

/// État d'un service Statuspage (`operational`, `degraded_performance`…).
fn statuspage_health(status: &str) -> Health {
    match status {
        "under_maintenance" => Health::Maintenance,
        "degraded_performance" => Health::Degraded,
        "partial_outage" => Health::PartialOutage,
        "major_outage" => Health::MajorOutage,
        _ => Health::Operational,
    }
}

/// Indicateur ou impact Statuspage (`none`, `minor`, `major`, `critical`, `maintenance`).
fn statuspage_impact(indicator: &str) -> Health {
    match indicator {
        "maintenance" => Health::Maintenance,
        "minor" => Health::Degraded,
        "major" => Health::PartialOutage,
        "critical" => Health::MajorOutage,
        _ => Health::Operational,
    }
}

/// Réponse `summary.json` d'une page Statuspage (GitHub, Bitbucket). Les groupes et la ligne
/// d'information de GitHub (« Visit www.githubstatus.com… ») ne sont pas des services.
pub fn parse_statuspage(source: StatusSource, v: &Value) -> HostStatus {
    let services: Vec<ServiceStatus> = v["components"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|c| !c["group"].as_bool().unwrap_or(false))
        .filter_map(|c| {
            let name = text(&c["name"])?;
            (!name.starts_with("Visit ")).then(|| ServiceStatus {
                name,
                health: statuspage_health(c["status"].as_str().unwrap_or_default()),
                regions: Vec::new(),
            })
        })
        .collect();
    let incident = |i: &Value, maintenance: bool| {
        let latest = i["incident_updates"].as_array().and_then(|u| u.first());
        Some(Incident {
            name: text(&i["name"])?,
            impact: if maintenance {
                Health::Maintenance
            } else {
                statuspage_impact(i["impact"].as_str().unwrap_or_default())
            },
            stage: text(&i["status"]).unwrap_or_default(),
            update: latest.and_then(|u| text(&u["body"])),
            updated_at: time(&i["updated_at"]),
            url: text(&i["shortlink"]),
        })
    };
    let mut incidents: Vec<Incident> = v["incidents"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|i| i["status"].as_str() != Some("resolved"))
        .filter_map(|i| incident(i, false))
        .collect();
    incidents.extend(
        v["scheduled_maintenances"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|m| m["status"].as_str() == Some("in_progress"))
            .filter_map(|m| incident(m, true)),
    );
    let indicator = statuspage_impact(v["status"]["indicator"].as_str().unwrap_or_default());
    HostStatus {
        source,
        health: worst(indicator, &services, &incidents),
        summary: text(&v["status"]["description"]),
        services,
        incidents,
        page_url: text(&v["page"]["url"]).unwrap_or_else(|| source.page_url().into()),
        updated_at: time(&v["page"]["updated_at"]),
    }
}

/// Santé Azure DevOps (`healthy`, `advisory`, `degraded`, `unhealthy`) ; `advisory` est une
/// information, souvent une maintenance (`message`).
fn azure_health(health: &str, message: Option<&str>) -> Health {
    match health {
        "advisory" if message.is_some_and(|m| m.to_ascii_lowercase().contains("maintenance")) => Health::Maintenance,
        "advisory" | "degraded" => Health::Degraded,
        "unhealthy" => Health::MajorOutage,
        _ => Health::Operational,
    }
}

/// Réponse de `status.dev.azure.com/_apis/status/health` : santé de chaque service par
/// région ; un service vaut sa pire région, et liste les régions touchées.
pub fn parse_azure(v: &Value) -> HostStatus {
    let message = text(&v["status"]["message"]);
    let services = v["services"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|s| {
            let name = text(&s["id"])?;
            let mut health = Health::Operational;
            let mut regions = Vec::new();
            for g in s["geographies"].as_array().into_iter().flatten() {
                // Une région en `advisory` pendant une maintenance annoncée : maintenance.
                let h = azure_health(g["health"].as_str().unwrap_or_default(), message.as_deref());
                if h > Health::Operational {
                    regions.extend(text(&g["id"]));
                }
                health = health.max(h);
            }
            Some(ServiceStatus { name, health, regions })
        })
        .collect::<Vec<_>>();
    let overall = azure_health(v["status"]["health"].as_str().unwrap_or_default(), message.as_deref());
    HostStatus {
        source: StatusSource::AzureDevops,
        health: worst(overall, &services, &[]),
        summary: message,
        services,
        incidents: Vec::new(),
        page_url: StatusSource::AzureDevops.page_url().into(),
        updated_at: time(&v["lastUpdated"]),
    }
}

/// Code status.io : 100 opérationnel, 200 maintenance, 300 dégradé, 400 perturbation
/// partielle, 500 perturbation, 600 incident de sécurité.
fn statusio_health(code: i64) -> Health {
    match code {
        200 => Health::Maintenance,
        300 => Health::Degraded,
        400 => Health::PartialOutage,
        c if c >= 500 => Health::MajorOutage,
        _ => Health::Operational,
    }
}

/// Réponse status.io (GitLab.com) : `result.status_overall`, services et incidents ouverts.
pub fn parse_statusio(v: &Value) -> HostStatus {
    let r = &v["result"];
    let services = r["status"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|s| {
            Some(ServiceStatus {
                name: text(&s["name"])?,
                health: statusio_health(s["status_code"].as_i64().unwrap_or(100)),
                regions: Vec::new(),
            })
        })
        .collect::<Vec<_>>();
    let open = |i: &Value, maintenance: bool| {
        let latest = i["messages"].as_array().and_then(|m| m.last());
        Some(Incident {
            name: text(&i["name"])?,
            impact: if maintenance {
                Health::Maintenance
            } else {
                latest
                    .and_then(|m| m["status"].as_i64())
                    .map_or(Health::Degraded, statusio_health)
            },
            stage: latest.and_then(|m| text(&m["state"])).unwrap_or_default(),
            update: latest.and_then(|m| text(&m["details"])),
            updated_at: latest.and_then(|m| time(&m["datetime"])),
            url: None,
        })
    };
    let mut incidents: Vec<Incident> = r["incidents"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|i| open(i, false))
        .collect();
    incidents.extend(
        r["maintenance"]["active"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|m| open(m, true)),
    );
    let overall = &r["status_overall"];
    HostStatus {
        source: StatusSource::Gitlab,
        health: worst(
            statusio_health(overall["status_code"].as_i64().unwrap_or(100)),
            &services,
            &incidents,
        ),
        summary: text(&overall["status"]),
        services,
        incidents,
        page_url: StatusSource::Gitlab.page_url().into(),
        updated_at: time(&overall["updated"]),
    }
}

fn worst(overall: Health, services: &[ServiceStatus], incidents: &[Incident]) -> Health {
    services
        .iter()
        .map(|s| s.health)
        .chain(incidents.iter().map(|i| i.impact))
        .fold(overall, Health::max)
}

/// Réponse d'une source, quelle que soit sa forme.
pub fn parse(source: StatusSource, v: &Value) -> HostStatus {
    match source {
        StatusSource::Github | StatusSource::Bitbucket => parse_statuspage(source, v),
        StatusSource::AzureDevops => parse_azure(v),
        StatusSource::Gitlab => parse_statusio(v),
    }
}

/// Lecteur des pages de statut : un client `bestiaire-net` limité à l'internet public, sans
/// identifiant (aucune donnée de l'utilisateur n'est envoyée).
#[derive(Debug, Clone)]
pub struct StatusClient {
    client: HttpClient,
    /// Adresse remplaçant celle des API (tests).
    base: Option<String>,
}

impl StatusClient {
    pub fn new(config: ClientConfig) -> Result<Self> {
        Ok(Self {
            client: config.scope(Scope::Public).build()?,
            base: None,
        })
    }

    /// Pour les tests : toutes les sources sur un faux serveur local.
    #[cfg(test)]
    fn local(config: ClientConfig, base: String) -> Result<Self> {
        Ok(Self {
            client: config.scope(Scope::LocalNetwork).no_proxy().build()?,
            base: Some(base),
        })
    }

    /// État de `source`.
    pub async fn status(&self, source: StatusSource) -> Result<HostStatus> {
        let url = match &self.base {
            Some(base) => {
                let api = source.api_url();
                let path = &api[api.find("://").map_or(0, |i| i + 3)..];
                format!("{base}/{}", &path[path.find('/').map_or(path.len(), |i| i + 1)..])
            }
            None => source.api_url().to_string(),
        };
        let subject = source.page_url();
        let reply = self.client.send(self.client.get(&url)).await.map_err(Error::from)?;
        let bytes = reply
            .bytes()
            .await
            .map_err(|e| err!(Network, subject).detail(e.without_url()))?;
        let value: Value = serde_json::from_slice(&bytes).map_err(|e| err!(UnexpectedResponse, subject).detail(e))?;
        Ok(parse(source, &value))
    }
}

#[cfg(test)]
mod tests;
