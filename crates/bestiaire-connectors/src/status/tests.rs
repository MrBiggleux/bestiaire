use serde_json::{Value, json};

use super::*;
use crate::ErrorCode;
use crate::testing::serve;
use bestiaire_net::AppIdentity;

fn fixture(name: &str) -> Value {
    let path = format!("{}/fixtures/status/{name}.json", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn service<'a>(status: &'a HostStatus, name: &str) -> &'a ServiceStatus {
    status.services.iter().find(|s| s.name == name).unwrap()
}

#[test]
fn github_during_an_incident() {
    // Réponse réelle du 25/11/2026 : panne partielle, Issues et Pull Requests hors service.
    let status = parse_statuspage(StatusSource::Github, &fixture("github"));
    assert_eq!(status.health, Health::MajorOutage);
    assert_eq!(status.summary.as_deref(), Some("Partial System Outage"));
    assert_eq!(service(&status, "Git Operations").health, Health::Operational);
    assert_eq!(service(&status, "Pull Requests").health, Health::MajorOutage);
    assert_eq!(service(&status, "Actions").health, Health::PartialOutage);
    assert_eq!(service(&status, "Webhooks").health, Health::Degraded);
    // La ligne d'information n'est pas un service.
    assert!(status.services.iter().all(|s| !s.name.starts_with("Visit ")));
    assert_eq!(status.incidents.len(), 1);
    let incident = &status.incidents[0];
    assert_eq!(incident.impact, Health::MajorOutage);
    assert_eq!(incident.stage, "investigating");
    assert!(incident.update.as_deref().unwrap().contains("recovery"));
    assert_eq!(incident.url.as_deref(), Some("https://stspg.io/5qj9j0p5g4cr"));
    assert!(incident.updated_at.is_some());
    assert_eq!(status.page_url, "https://www.githubstatus.com");
}

#[test]
fn bitbucket_operational() {
    let status = parse_statuspage(StatusSource::Bitbucket, &fixture("bitbucket"));
    assert_eq!(status.health, Health::Operational);
    assert_eq!(status.summary.as_deref(), Some("All Systems Operational"));
    assert!(status.services.iter().any(|s| s.name == "Git via SSH"));
    assert!(status.incidents.is_empty());
}

#[test]
fn azure_devops_maintenance_advisory() {
    let status = parse_azure(&fixture("azure-devops"));
    assert_eq!(status.source, StatusSource::AzureDevops);
    assert_eq!(status.health, Health::Maintenance);
    assert_eq!(status.summary.as_deref(), Some("Service maintenance is in effect"));
    assert!(status.services.iter().any(|s| s.name == "Repos"));
    // Une région en panne fait le service, et elle est citée.
    let mut degraded = fixture("azure-devops");
    degraded["services"][2]["geographies"][3]["health"] = json!("unhealthy");
    let status = parse_azure(&degraded);
    let repos = &status.services[2];
    assert_eq!(repos.health, Health::MajorOutage);
    assert_eq!(repos.regions, ["EU"]);
    assert_eq!(status.health, Health::MajorOutage);
}

#[test]
fn gitlab_operational_then_incident() {
    let status = parse_statusio(&fixture("gitlab"));
    assert_eq!(status.health, Health::Operational);
    assert!(status.services.iter().any(|s| s.name == "Website"));
    let mut incident = fixture("gitlab");
    incident["result"]["incidents"] = json!([{
        "name": "Slow Git operations",
        "messages": [{ "details": "Investigating.", "state": 100, "status": 300,
                       "datetime": "2026-11-25T10:00:00Z" }]
    }]);
    incident["result"]["status"][1]["status_code"] = json!(400);
    let status = parse_statusio(&incident);
    assert_eq!(status.health, Health::PartialOutage);
    assert_eq!(status.incidents[0].impact, Health::Degraded);
    assert_eq!(status.incidents[0].update.as_deref(), Some("Investigating."));
}

#[test]
fn sources_from_hosts() {
    assert_eq!(StatusSource::of_host("github.com"), Some(StatusSource::Github));
    assert_eq!(StatusSource::of_host("WWW.GitHub.com"), Some(StatusSource::Github));
    assert_eq!(StatusSource::of_host("dev.azure.com"), Some(StatusSource::AzureDevops));
    assert_eq!(
        StatusSource::of_host("contoso.visualstudio.com"),
        Some(StatusSource::AzureDevops)
    );
    assert_eq!(StatusSource::of_host("bitbucket.org"), Some(StatusSource::Bitbucket));
    assert_eq!(StatusSource::of_host("gitlab.com"), Some(StatusSource::Gitlab));
    // Serveurs auto-hébergés : pas de page publique.
    assert_eq!(StatusSource::of_host("github.contoso.com"), None);
    assert_eq!(StatusSource::of_host("gitlab.interne"), None);
}

#[tokio::test]
async fn reads_a_source_and_reports_errors() {
    let (base, seen) = serve(vec![
        ("GET /api/v2/summary.json", 200, fixture("github")),
        ("GET /_apis/status/health", 503, json!({})),
    ])
    .await;
    let config = ClientConfig::new(AppIdentity::new("Bestiaire", "1.0"));
    let client = StatusClient::local(config, base).unwrap();
    let status = client.status(StatusSource::Github).await.unwrap();
    assert_eq!(status.health, Health::MajorOutage);
    // Aucun identifiant envoyé.
    assert!(seen.lock().unwrap()[0].contains("| Bestiaire/1.0 |"));
    let error = client.status(StatusSource::AzureDevops).await.unwrap_err();
    assert_ne!(error.code, ErrorCode::UnexpectedResponse);
}
