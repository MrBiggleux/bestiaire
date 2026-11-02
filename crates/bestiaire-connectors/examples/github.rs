//! Essai du connecteur GitHub sur un vrai compte (lecture seulement).
//!
//! ```sh
//! GITHUB_TOKEN=ghp_… cargo run -p bestiaire-connectors --example github -- MrBiggleux/bestiaire
//! GITHUB_TOKEN=ghp_… cargo run -p bestiaire-connectors --example github -- MrBiggleux/bestiaire 6
//! GITHUB_TOKEN=ghp_… cargo run -p bestiaire-connectors --example github -- MrBiggleux/bestiaire runs
//! GITHUB_TOKEN=ghp_… cargo run -p bestiaire-connectors --example github -- MrBiggleux/bestiaire log <job>
//! GITHUB_CLIENT_ID=Iv1.… cargo run -p bestiaire-connectors --example github -- login
//! ```
//! `GITHUB_HOST` : hôte d'un GitHub Enterprise Server (github.com par défaut). Sans jeton :
//! lecture anonyme des dépôts publics (REST seulement). `login` essaie la connexion par code
//! avec l'application OAuth `GITHUB_CLIENT_ID` (device flow activé) et affiche le compte,
//! jamais le jeton.

use bestiaire_connectors::github::{GitHubAccount, GitHubApi, GitHubAuth, PrFilter, RepoRef, RunFilter};
use bestiaire_connectors::{Connector, GitHubConnector};
use bestiaire_net::{AppIdentity, ClientConfig};
use serde_json::json;

fn show<T: serde::Serialize>(label: &str, result: Result<T, bestiaire_connectors::Error>) {
    match result {
        Ok(value) => println!("{label} : {}", serde_json::to_string_pretty(&value).unwrap()),
        Err(error) => eprintln!("{label} : erreur {error}"),
    }
}

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let client = ClientConfig::new(AppIdentity::new("Bestiaire", env!("CARGO_PKG_VERSION")));
    let host = std::env::var("GITHUB_HOST").unwrap_or_else(|_| "github.com".into());

    if args.first().map(String::as_str) == Some("login") {
        let Ok(client_id) = std::env::var("GITHUB_CLIENT_ID") else {
            eprintln!("GITHUB_CLIENT_ID manquant");
            std::process::exit(2);
        };
        let github = GitHubConnector::new(client).with_oauth_client_id(client_id);
        let started = github.invoke("login_start", json!({ "host": host })).await;
        let Ok(started) = started else {
            show("connexion", started);
            std::process::exit(1);
        };
        println!(
            "Entrez le code {} sur {}",
            started["userCode"], started["verificationUri"]
        );
        show(
            "compte",
            github
                .invoke("login_wait", json!({ "flowId": started["flowId"] }))
                .await,
        );
        return;
    }

    let Some(repo) = args.first().map(|r| RepoRef::parse(r)) else {
        eprintln!("usage : github <propriétaire/dépôt> [numéro | runs | log <job>] ou github login");
        std::process::exit(2);
    };
    let repo = repo.unwrap_or_else(|e| {
        eprintln!("dépôt : {e}");
        std::process::exit(2);
    });
    let auth = match std::env::var("GITHUB_TOKEN") {
        Ok(token) => GitHubAuth::Pat { token },
        Err(_) => GitHubAuth::None,
    };
    let anonymous = auth.is_anonymous();
    let account = GitHubAccount::new(&host, auth).unwrap_or_else(|e| {
        eprintln!("hôte : {e}");
        std::process::exit(2);
    });
    let api = GitHubApi::new(client);
    if !anonymous {
        show(
            "compte",
            api.check(&account, &["repo", "read:org", "read:project"]).await,
        );
    }
    show("dépôt", api.repository(&account, &repo).await);
    match args.get(1).map(String::as_str) {
        Some("runs") => {
            let filter = RunFilter {
                limit: Some(5),
                ..Default::default()
            };
            let runs = api.workflow_runs(&account, &repo, &filter).await;
            if let Some(run) = runs.as_ref().ok().and_then(|r| r.items.first()) {
                show("jobs", api.run_jobs(&account, &repo, run.id).await);
            }
            show("exécutions", runs);
        }
        Some("log") => {
            let job = args.get(2).and_then(|j| j.parse().ok()).unwrap_or_default();
            match api.job_log(&account, &repo, job).await {
                Ok(log) => println!("{}", log.text.lines().take(40).collect::<Vec<_>>().join("\n")),
                Err(error) => eprintln!("journal : erreur {error}"),
            }
        }
        Some(number) if !anonymous => {
            let number = number.parse().unwrap_or_default();
            show("titres", api.issue_titles(&account, &repo, &[number]).await);
            show("issue", api.issue(&account, &repo, number).await);
        }
        _ if !anonymous => show(
            "pull requests",
            api.pull_requests(&account, &repo, PrFilter::Open).await,
        ),
        _ => {}
    }
    show(
        "limite de débit",
        Ok::<_, bestiaire_connectors::Error>(api.last_rate_limit(&account)),
    );
}
