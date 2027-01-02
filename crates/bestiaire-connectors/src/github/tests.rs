//! Tests du module GitHub contre un faux serveur local (GitHub Enterprise Server : `/api/v3`,
//! `/api/graphql`, `/login/…`) : connexion par code, pagination, limites de débit, erreurs et
//! données partielles de GraphQL, diagnostic des portées, écritures.

use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::*;
use crate::ErrorCode;
use crate::jira::tests::test_client;
use crate::testing::{Reply, serve, serve_replies};

fn api() -> GitHubApi {
    GitHubApi::new(test_client())
}

/// Compte du faux serveur, avec un jeton personnel.
fn account(base: &str) -> GitHubAccount {
    GitHubAccount::with_token(base, "ghp_jeton").unwrap()
}

fn repo() -> RepoRef {
    RepoRef::parse("acme/api").unwrap()
}

fn connector(accounts: Value) -> GitHubConnector {
    let github = GitHubConnector::new(test_client()).with_oauth_client_id("Iv1.bestiaire");
    github.configure(json!({ "accounts": accounts })).unwrap();
    github
}

fn requests(seen: &crate::testing::Seen) -> Vec<String> {
    seen.lock().unwrap().clone()
}

#[tokio::test]
async fn rest_requests_carry_the_token_and_the_app() {
    let (base, seen) = serve(vec![(
        "GET /api/v3/repos/acme/api",
        200,
        json!({ "full_name": "acme/api", "name": "api", "owner": { "login": "acme" }, "private": true,
                "clone_url": "https://ghe/acme/api.git", "html_url": "https://ghe/acme/api",
                "default_branch": "main", "pushed_at": "2026-10-01T10:00:00Z" }),
    )])
    .await;
    let found = api().repository(&account(&base), &repo()).await.unwrap();
    assert_eq!(found.full_name, "acme/api");
    assert!(found.private);
    assert_eq!(found.pushed_at, Some(1_790_848_800));
    let request = &requests(&seen)[0];
    assert!(request.contains("| Bestiaire/1.2.3 |"), "{request}");
    assert!(request.contains("| Bearer ghp_jeton |"), "{request}");

    // Lecture anonyme : aucun en-tête d'authentification.
    let anonymous = GitHubAccount::new(&base, GitHubAuth::None).unwrap();
    api().repository(&anonymous, &repo()).await.unwrap();
    assert!(requests(&seen)[1].ends_with("| - | -"), "{}", requests(&seen)[1]);

    let missing = api()
        .repository(&account(&base), &RepoRef::parse("acme/nope").unwrap())
        .await
        .unwrap_err();
    assert_eq!(missing.code, ErrorCode::NotFound);
    assert_eq!(missing.subject.as_deref(), Some("acme/nope"));
}

#[tokio::test]
async fn device_flow_waits_slows_down_then_saves_the_account() {
    let (base, seen) = serve_replies(vec![
        (
            "POST /login/device/code",
            vec![Reply::value(
                200,
                json!({ "device_code": "dc-1", "user_code": "WDJB-MJHT", "verification_uri": "{base}/login/device",
                        "expires_in": 900, "interval": 1 }),
            )],
        ),
        (
            "POST /login/oauth/access_token",
            vec![
                Reply::value(200, json!({ "error": "authorization_pending" })),
                Reply::value(200, json!({ "error": "slow_down", "interval": 2 })),
                Reply::value(
                    200,
                    json!({ "access_token": "gho_secret", "token_type": "bearer", "scope": "repo,read:org,read:project" }),
                ),
            ],
        ),
        (
            "GET /api/v3/user",
            vec![
                Reply::value(200, json!({ "login": "camille", "name": "Camille", "avatar_url": "a" }))
                    .header("X-OAuth-Scopes", "repo, read:org, read:project"),
            ],
        ),
    ])
    .await;
    let github = connector(json!([]));
    let started = github
        .invoke("login_start", json!({ "host": base, "name": "GHE Acme" }))
        .await
        .unwrap();
    assert_eq!(started["userCode"], "WDJB-MJHT");
    assert_eq!(started["verificationUri"], format!("{base}/login/device"));
    // Le code de l'appareil reste dans le moteur.
    assert!(!started.to_string().contains("dc-1"));

    let start = Instant::now();
    let done = github
        .invoke("login_wait", json!({ "flowId": started["flowId"] }))
        .await
        .unwrap();
    // Une seconde d'attente, puis `slow_down` : l'intervalle passe à celui que GitHub demande
    // (2 s).
    assert!(start.elapsed() >= Duration::from_secs(3), "{:?}", start.elapsed());
    assert_eq!(done["check"]["login"], "camille");
    assert_eq!(done["check"]["missingScopes"], json!([]));
    assert_eq!(done["account"]["auth"]["type"], "oauth");
    assert_eq!(done["account"]["auth"]["hasToken"], true);
    assert!(!done.to_string().contains("gho_secret"));

    // Le compte est enregistré : configuration complète (jeton compris) à garder par
    // l'application, sans jeton pour l'interface.
    let saved = github.take_updates().config.unwrap();
    assert_eq!(saved["accounts"][0]["auth"]["token"], "gho_secret");
    assert_eq!(
        saved["accounts"][0]["auth"]["scopes"],
        json!(["repo", "read:org", "read:project"])
    );
    assert_eq!(saved["accounts"][0]["name"], "GHE Acme");
    assert_eq!(saved["accounts"][0]["login"], "camille");
    assert!(github.take_updates().config.is_none());
    assert!(!github.config().unwrap().to_string().contains("gho_secret"));
    let account_id = saved["accounts"][0]["id"].as_str().unwrap().to_owned();
    assert!(account_id.ends_with("-camille"), "{account_id}");

    let seen = requests(&seen);
    let polls: Vec<_> = seen
        .iter()
        .filter(|r| r.starts_with("POST /login/oauth/access_token"))
        .collect();
    assert_eq!(polls.len(), 3);
    assert!(
        polls[0].contains(
            "client_id=Iv1.bestiaire&device_code=dc-1&grant_type=urn%3Aietf%3Aparams%3Aoauth%3Agrant-type%3Adevice_code"
        ),
        "{}",
        polls[0]
    );
    assert!(
        seen[0].contains("client_id=Iv1.bestiaire&scope=repo+read%3Aorg+read%3Aproject"),
        "{}",
        seen[0]
    );
    // Aucun secret client, aucun jeton avant d'en avoir un.
    assert!(seen.iter().all(|r| !r.contains("client_secret")));
    assert!(seen[0].ends_with("| - | -"));
    assert!(seen.last().unwrap().contains("| Bearer gho_secret |"));
}

#[tokio::test]
async fn device_flow_failures_are_coded() {
    let code =
        json!({ "device_code": "dc", "user_code": "U", "verification_uri": "v", "expires_in": 900, "interval": 0 });
    let (base, _) = serve(vec![
        ("POST /login/device/code", 200, code.clone()),
        (
            "POST /login/oauth/access_token",
            200,
            json!({ "error": "expired_token", "error_description": "The device code has expired." }),
        ),
    ])
    .await;
    let account = GitHubAccount::new(&base, GitHubAuth::None).unwrap();
    let started = api().device_start(&account, "Iv1.x", &["repo"]).await.unwrap();
    // `interval: 0` du serveur : l'intervalle par défaut de GitHub (5 s), pas une boucle serrée.
    assert_eq!(started.interval, 5);
    let error = api().device_wait(&account, "Iv1.x", &started, None).await.unwrap_err();
    assert_eq!(error.code, ErrorCode::DeviceCodeExpired);

    let (base, _) = serve(vec![(
        "POST /login/oauth/access_token",
        200,
        json!({ "error": "access_denied" }),
    )])
    .await;
    let account = GitHubAccount::new(&base, GitHubAuth::None).unwrap();
    let error = api().device_poll(&account, "Iv1.x", "dc").await.unwrap_err();
    assert_eq!(error.code, ErrorCode::AuthorizationDenied);

    let (base, _) = serve(vec![(
        "POST /login/device/code",
        400,
        json!({ "error": "device_flow_disabled", "error_description": "Device Flow must be explicitly enabled" }),
    )])
    .await;
    let account = GitHubAccount::new(&base, GitHubAuth::None).unwrap();
    let error = api().device_start(&account, "Iv1.x", &["repo"]).await.unwrap_err();
    assert_eq!(
        error,
        err!(DeviceFlowDisabled, "Iv1.x").detail("Device Flow must be explicitly enabled")
    );

    // Code expiré sans réponse `expired_token` : la durée de validité suffit.
    let (base, _) = serve(vec![(
        "POST /login/oauth/access_token",
        200,
        json!({ "error": "authorization_pending" }),
    )])
    .await;
    let account = GitHubAccount::new(&base, GitHubAuth::None).unwrap();
    let short = DeviceCode {
        expires_in: 1,
        interval: 1,
        ..started.clone()
    };
    let error = api().device_wait(&account, "Iv1.x", &short, None).await.unwrap_err();
    assert_eq!(error.code, ErrorCode::DeviceCodeExpired);

    // Intervalle nul dans un code bâti par l'application : une seconde au moins entre deux
    // interrogations (deux en 2 s de validité, pas des milliers).
    let (base, seen) = serve(vec![(
        "POST /login/oauth/access_token",
        200,
        json!({ "error": "authorization_pending" }),
    )])
    .await;
    let account = GitHubAccount::new(&base, GitHubAuth::None).unwrap();
    let hasty = DeviceCode {
        expires_in: 2,
        interval: 0,
        ..started.clone()
    };
    let error = api().device_wait(&account, "Iv1.x", &hasty, None).await.unwrap_err();
    assert_eq!(error.code, ErrorCode::DeviceCodeExpired);
    assert_eq!(requests(&seen).len(), 2);

    // Annulée par l'application.
    let cancel = tokio::sync::Notify::new();
    cancel.notify_one();
    let long = DeviceCode {
        expires_in: 900,
        interval: 30,
        ..started
    };
    let start = Instant::now();
    let error = api()
        .device_wait(&account, "Iv1.x", &long, Some(&cancel))
        .await
        .unwrap_err();
    assert_eq!(error.code, ErrorCode::Cancelled);
    assert!(start.elapsed() < Duration::from_secs(5));

    // Sans application OAuth : refusé avant toute requête.
    let github = GitHubConnector::new(test_client());
    let error = github.invoke("login_start", json!({ "host": base })).await.unwrap_err();
    assert_eq!(error, Error::invalid_input("clientId"));
}

#[tokio::test]
async fn rest_pages_known_from_the_last_link_are_read_in_parallel() {
    let repo_json =
        |name: &str| json!({ "full_name": format!("acme/{name}"), "name": name, "owner": { "login": "acme" } });
    let link = r#"<{base}/api/v3/user/repos?sort=updated&per_page=100&page=2>; rel="next", <{base}/api/v3/user/repos?sort=updated&per_page=100&page=3>; rel="last""#;
    let (base, seen) = serve_replies(vec![
        (
            "GET /api/v3/user/repos*page=2",
            vec![Reply::value(200, json!([repo_json("b")]))],
        ),
        (
            "GET /api/v3/user/repos*page=3",
            vec![Reply::value(200, json!([repo_json("c")]))],
        ),
        (
            "GET /api/v3/user/repos",
            vec![Reply::value(200, json!([repo_json("a")])).header("Link", link)],
        ),
    ])
    .await;
    let list = api().repositories(&account(&base)).await.unwrap();
    let names: Vec<_> = list.items.iter().map(|r| r.name.as_str()).collect();
    assert_eq!(names, ["a", "b", "c"]);
    assert!(!list.truncated);
    let seen = requests(&seen);
    assert_eq!(seen.len(), 3);
    assert!(
        seen[0].starts_with("GET /api/v3/user/repos?sort=updated&per_page=100 "),
        "{}",
        seen[0]
    );
    // Le jeton suit chaque page.
    assert!(seen.iter().all(|r| r.contains("| Bearer ghp_jeton |")));
}

#[tokio::test]
async fn cursor_links_are_followed_on_the_same_host_only() {
    let run = |id: u64| json!({ "id": id, "name": "CI", "status": "completed", "conclusion": "success", "head_sha": "abc1234" });
    let (base, seen) = serve_replies(vec![
        (
            "GET /api/v3/repos/acme/api/actions/runs*after=c2",
            vec![
                Reply::value(200, json!({ "total_count": 3, "workflow_runs": [run(3)] }))
                    .header("Link", r#"<https://ailleurs.example/api/v3/next?after=c3>; rel="next""#),
            ],
        ),
        (
            "GET /api/v3/repos/acme/api/actions/runs",
            vec![
                Reply::value(200, json!({ "total_count": 3, "workflow_runs": [run(1), run(2)] })).header(
                    "Link",
                    r#"<{base}/api/v3/repos/acme/api/actions/runs?branch=main&after=c2>; rel="next""#,
                ),
            ],
        ),
    ])
    .await;
    let filter = RunFilter {
        branch: Some("main".into()),
        limit: Some(200),
        ..Default::default()
    };
    let runs = api().workflow_runs(&account(&base), &repo(), &filter).await.unwrap();
    let ids: Vec<u64> = runs.items.iter().map(|r| r.id).collect();
    assert_eq!(ids, [1, 2, 3]);
    assert_eq!(runs.total, 3);
    assert!(!runs.truncated);
    let seen = requests(&seen);
    // Le lien vers un autre hôte n'est pas suivi.
    assert_eq!(seen.len(), 2);
    assert!(
        seen[0].starts_with("GET /api/v3/repos/acme/api/actions/runs?branch=main&per_page=100 "),
        "{}",
        seen[0]
    );

    // Plafond atteint : liste tronquée.
    let limited = RunFilter {
        branch: Some("main".into()),
        limit: Some(1),
        ..Default::default()
    };
    let runs = api().workflow_runs(&account(&base), &repo(), &limited).await.unwrap();
    assert_eq!(runs.items.len(), 1);
    assert!(runs.truncated);
}

#[tokio::test]
async fn jobs_and_their_log() {
    let (base, seen) = serve_replies(vec![
        (
            "GET /api/v3/repos/acme/api/actions/runs/7/jobs",
            vec![Reply::value(
                200,
                json!({ "total_count": 1, "jobs": [{ "id": 70, "run_id": 7, "name": "build", "status": "completed",
                        "conclusion": "failure", "steps": [] }] }),
            )],
        ),
        (
            "GET /api/v3/repos/acme/api/actions/jobs/70/logs",
            vec![Reply::json(302, "").header("Location", "{base}/blob/job-70.txt")],
        ),
        (
            "GET /blob/job-70.txt",
            vec![Reply::json(
                200,
                "2026-10-20T09:00:00.0000000Z ##[group]Run cargo test\n2026-10-20T09:00:01.0000000Z \u{1b}[31merror\u{1b}[0m: test failed\n",
            )],
        ),
        (
            "GET /api/v3/repos/acme/api/actions/jobs/71/logs",
            vec![Reply::json(410, r#"{"message":"Gone"}"#)],
        ),
    ])
    .await;
    let account = account(&base);
    let jobs = api().run_jobs(&account, &repo(), 7).await.unwrap();
    assert_eq!(jobs[0].conclusion.as_deref(), Some("failure"));
    assert!(requests(&seen)[0].contains("filter=latest"));

    let log = api().job_log(&account, &repo(), 70).await.unwrap();
    assert!(!log.truncated);
    assert_eq!(log.text.lines().count(), 2);
    assert!(log.text.contains("\u{1b}[31merror"));

    let gone = api().job_log(&account, &repo(), 71).await.unwrap_err();
    assert_eq!(gone.code, ErrorCode::Api);
    assert_eq!(gone.detail.as_deref(), Some("410 Gone"));
}

#[tokio::test]
async fn artifacts_of_a_branch_and_their_archive() {
    let artifact = |id: u64, name: &str, branch: &str, expired: bool| {
        json!({ "id": id, "name": name, "size_in_bytes": 1024, "expired": expired,
                "created_at": "2026-10-01T10:00:00Z", "expires_at": "2026-12-30T10:00:00Z",
                "workflow_run": { "id": 900 + id, "head_branch": branch, "head_sha": "acb5820" } })
    };
    let (base, seen) = serve_replies(vec![
        (
            "GET /api/v3/repos/acme/api/actions/artifacts?",
            vec![Reply::value(
                200,
                json!({ "total_count": 2, "artifacts": [
                    artifact(1, "codeql-sarif", "feature/x", false),
                    artifact(2, "build", "main", true)
                ] }),
            )],
        ),
        (
            "GET /api/v3/repos/acme/api/actions/runs/901/artifacts",
            vec![Reply::value(
                200,
                json!({ "total_count": 1, "artifacts": [artifact(1, "codeql-sarif", "feature/x", false)] }),
            )],
        ),
        (
            "GET /api/v3/repos/acme/api/actions/artifacts/1/zip",
            vec![Reply::json(302, "").header("Location", "{base}/blob/artifact-1.zip")],
        ),
        (
            "GET /blob/artifact-1.zip",
            vec![Reply::json(200, "PK-archive-du-sarif")],
        ),
        (
            "GET /api/v3/repos/acme/api/actions/artifacts/3/zip",
            vec![Reply::json(404, r#"{"message":"Not Found"}"#)],
        ),
    ])
    .await;
    let account = account(&base);
    let list = api().artifacts(&account, &repo(), None, 2).await.unwrap();
    assert!(!list.truncated);
    let first = &list.items[0];
    assert_eq!(first.name, "codeql-sarif");
    assert_eq!(first.branch.as_deref(), Some("feature/x"));
    assert_eq!(first.run_id, Some(901));
    assert_eq!(first.created_at, Some(1_790_848_800));
    assert!(list.items[1].expired);
    assert_eq!(api().run_artifacts(&account, &repo(), 901).await.unwrap().len(), 1);

    // Redirection vers le stockage suivie, octets rendus tels quels.
    let zip = api().download_artifact(&account, &repo(), 1, 1024).await.unwrap();
    assert_eq!(zip, b"PK-archive-du-sarif");
    // Au-delà de la limite de l'appelant : `tooLarge`, sans tout lire.
    let big = api().download_artifact(&account, &repo(), 1, 4).await.unwrap_err();
    assert_eq!(big.code, ErrorCode::TooLarge);
    assert_eq!(big.subject.as_deref(), Some("acme/api/actions/artifacts/1"));
    let missing = api().download_artifact(&account, &repo(), 3, 1024).await.unwrap_err();
    assert_eq!(missing.code, ErrorCode::NotFound);
    assert!(
        requests(&seen)
            .iter()
            .any(|r| r.starts_with("GET /blob/artifact-1.zip"))
    );
}

#[tokio::test]
async fn dependency_review_between_two_references() {
    let (base, seen) = serve_replies(vec![
        (
            "GET /api/v3/repos/acme/api/dependency-graph/compare/main...feature/x",
            vec![Reply::value(
                200,
                json!([
                    { "change_type": "added", "manifest": "package-lock.json", "ecosystem": "npm",
                      "name": "lodash", "version": "4.17.20", "package_url": "pkg:npm/lodash@4.17.20",
                      "license": "MIT", "source_repository_url": "https://github.com/lodash/lodash", "scope": "runtime",
                      "vulnerabilities": [{ "severity": "high", "advisory_ghsa_id": "GHSA-35jh-r3h4-6jhm",
                                            "advisory_summary": "Command Injection in lodash",
                                            "advisory_url": "https://github.com/advisories/GHSA-35jh-r3h4-6jhm" }] },
                    { "change_type": "removed", "manifest": "package-lock.json", "ecosystem": "npm",
                      "name": "lodash", "version": "4.17.21", "vulnerabilities": [] }
                ]),
            )
            .header("X-GitHub-Dependency-Graph-Snapshot-Warnings", "Missing snapshot for head")],
        ),
        (
            "GET /api/v3/repos/acme/api/dependency-graph/compare/main...autre",
            vec![Reply::json(404, r#"{"message":"Not Found"}"#)],
        ),
    ])
    .await;
    let account = account(&base);
    let review = api()
        .dependency_review(&account, &repo(), "main", "feature/x")
        .await
        .unwrap();
    assert_eq!(review.changes.len(), 2);
    let vulnerable: Vec<_> = review.vulnerable().collect();
    assert_eq!(vulnerable.len(), 1);
    assert_eq!(vulnerable[0].vulnerabilities[0].severity, AlertSeverity::High);
    assert_eq!(vulnerable[0].vulnerabilities[0].ghsa_id, "GHSA-35jh-r3h4-6jhm");
    assert_eq!(review.changes[1].license, None);
    assert_eq!(review.snapshot_warnings.as_deref(), Some("Missing snapshot for head"));
    assert!(requests(&seen)[0].starts_with("GET /api/v3/repos/acme/api/dependency-graph/compare/main...feature/x "));

    // Graphe des dépendances désactivé : `notFound` (sujet : le dépôt).
    let disabled = api()
        .dependency_review(&account, &repo(), "main", "autre")
        .await
        .unwrap_err();
    assert_eq!(disabled.code, ErrorCode::NotFound);
    assert_eq!(disabled.subject.as_deref(), Some("acme/api"));
    let empty = api().dependency_review(&account, &repo(), "", "x").await.unwrap_err();
    assert_eq!(empty.code, ErrorCode::InvalidInput);
}

#[tokio::test]
async fn rate_limits_wait_for_retry_after_or_stop() {
    let ok = json!({ "full_name": "acme/api", "name": "api" });
    // 429 puis 403 de limite secondaire, chacun avec `Retry-After` : repris.
    let (base, seen) = serve_replies(vec![(
        "GET /api/v3/repos/acme/api",
        vec![
            Reply::json(429, r#"{"message":"API rate limit exceeded"}"#).header("Retry-After", "1"),
            Reply::json(403, r#"{"message":"You have exceeded a secondary rate limit"}"#).header("Retry-After", "0"),
            Reply::value(200, ok)
                .header("X-RateLimit-Limit", "5000")
                .header("X-RateLimit-Remaining", "4321")
                .header("X-RateLimit-Reset", "1790848800")
                .header("X-RateLimit-Resource", "core"),
        ],
    )])
    .await;
    let account = account(&base);
    let start = Instant::now();
    api().repository(&account, &repo()).await.unwrap();
    assert!(start.elapsed() >= Duration::from_secs(1), "{:?}", start.elapsed());
    assert_eq!(requests(&seen).len(), 3);

    // Dernière limite vue, sans requête.
    let api = api();
    let (base, _) = serve_replies(vec![(
        "GET /api/v3/repos/acme/api",
        vec![
            Reply::value(200, json!({}))
                .header("X-RateLimit-Limit", "5000")
                .header("X-RateLimit-Remaining", "4321")
                .header("X-RateLimit-Reset", "1790848800"),
        ],
    )])
    .await;
    let other = super::tests::account(&base);
    api.repository(&other, &repo()).await.unwrap();
    assert_eq!(api.last_rate_limit(&other).unwrap().remaining, 4321);

    // Limite primaire épuisée (403 + `X-RateLimit-Remaining: 0`) : pas d'attente d'une heure,
    // l'erreur revient tout de suite avec l'heure de remise à zéro.
    let (base, seen) = serve_replies(vec![(
        "GET /api/v3/repos/acme/api",
        vec![
            Reply::json(403, r#"{"message":"API rate limit exceeded for user"}"#)
                .header("X-RateLimit-Remaining", "0")
                .header("X-RateLimit-Limit", "5000")
                .header("X-RateLimit-Reset", "1790852400"),
        ],
    )])
    .await;
    let error = api
        .repository(&super::tests::account(&base), &repo())
        .await
        .unwrap_err();
    assert_eq!(error.code, ErrorCode::RateLimited);
    assert_eq!(
        error.detail.as_deref(),
        Some("403 API rate limit exceeded for user (reset: 1790852400)")
    );
    assert_eq!(requests(&seen).len(), 1);

    // `Retry-After` trop long : rendu tout de suite.
    let (base, seen) = serve_replies(vec![(
        "POST /api/graphql",
        vec![Reply::json(429, r#"{"message":"slow down"}"#).header("Retry-After", "3600")],
    )])
    .await;
    let error = api
        .pull_requests(&super::tests::account(&base), &repo(), PrFilter::Open)
        .await
        .unwrap_err();
    assert_eq!(error.code, ErrorCode::RateLimited);
    assert_eq!(error.detail.as_deref(), Some("429 slow down (retry-after: 3600)"));
    assert_eq!(requests(&seen).len(), 1);
}

#[tokio::test]
async fn issue_search_pages_by_cursor_up_to_the_limit() {
    let node = |n: u64| {
        json!({ "id": format!("I_{n}"), "number": n, "title": format!("Issue {n}"), "state": "OPEN",
                "url": format!("https://github.com/acme/api/issues/{n}"), "createdAt": "2026-10-01T10:00:00Z",
                "updatedAt": "2026-10-02T10:00:00Z", "labels": { "nodes": [] }, "assignees": { "nodes": [] },
                "comments": { "totalCount": 0 } })
    };
    let page = |from: u64, count: u64, next: bool, cursor: &str| {
        Reply::value(
            200,
            json!({ "data": {
                "viewer": { "login": "camille" },
                "search": {
                    "issueCount": 1432,
                    "pageInfo": { "hasNextPage": next, "endCursor": cursor },
                    "nodes": (from..from + count).map(node).collect::<Vec<_>>()
                }
            } }),
        )
    };
    let (base, seen) = serve_replies(vec![(
        "POST /api/graphql*search(type: ISSUE",
        vec![
            page(1, 100, true, "c1"),
            page(101, 100, true, "c2"),
            page(201, 100, true, "c3"),
        ],
    )])
    .await;
    let q = IssueQuery {
        limit: Some(250),
        assignee: Some("zoe".into()),
        ..Default::default()
    };
    let list = api().issues(&account(&base), &repo(), &q).await.unwrap();
    // Trois pages (100 + 100 + 50), coupées à la limite ; le total reste celui de GitHub.
    assert_eq!(list.items.len(), 250);
    assert_eq!((list.items[0].number, list.items[249].number), (1, 250));
    assert_eq!(list.total, 1432);
    assert_eq!(list.viewer.as_deref(), Some("camille"));
    let sent = requests(&seen);
    assert_eq!(sent.len(), 3);
    assert!(sent[0].contains("first: 100") && sent[0].contains(r#""after":null"#));
    assert!(sent[1].contains(r#""after":"c1""#));
    assert!(sent[2].contains("first: 50") && sent[2].contains(r#""after":"c2""#));
    assert!(sent[0].contains("assignee:zoe"));

    // Sans limite : une seule page de 50, comme avant.
    let (base, seen) = serve_replies(vec![(
        "POST /api/graphql*search(type: ISSUE",
        vec![page(1, 50, true, "c1")],
    )])
    .await;
    let list = api()
        .issues(&account(&base), &repo(), &IssueQuery::default())
        .await
        .unwrap();
    assert_eq!(list.items.len(), 50);
    assert_eq!(requests(&seen).len(), 1);
    assert!(requests(&seen)[0].contains("first: 50"));
}

#[tokio::test]
async fn graphql_reads_are_retried_mutations_are_not() {
    let (base, seen) = serve_replies(vec![
        (
            "POST /api/graphql*resolveReviewThread",
            vec![Reply::json(502, ""), Reply::value(200, json!({ "data": {} }))],
        ),
        (
            "POST /api/graphql",
            vec![
                Reply::json(502, ""),
                Reply::value(
                    200,
                    json!({ "data": { "repository": { "pullRequests": { "nodes": [] } } } }),
                ),
            ],
        ),
    ])
    .await;
    let account = account(&base);
    api().pull_requests(&account, &repo(), PrFilter::Open).await.unwrap();
    assert_eq!(requests(&seen).len(), 2);
    let error = api().resolve_thread(&account, "T_1", true).await.unwrap_err();
    assert_eq!(error.code, ErrorCode::Api);
    assert_eq!(requests(&seen).len(), 3);
}

#[tokio::test]
async fn graphql_errors_and_partial_data() {
    let pr = |number: u64| {
        json!({ "id": format!("PR_{number}"), "number": number, "title": "x", "state": "OPEN",
                "updatedAt": format!("2026-10-0{number}T10:00:00Z"), "author": null })
    };
    let (base, seen) = serve(vec![
        // Titres : un numéro inconnu n'empêche pas les autres.
        (
            "POST /api/graphql*issueOrPullRequest",
            200,
            json!({
                "data": { "repository": {
                    "i1": { "__typename": "Issue", "number": 1, "title": "Plantage", "url": "u1", "state": "CLOSED" },
                    "i2": { "__typename": "PullRequest", "number": 2, "title": "Corrige", "url": "u2", "state": "MERGED" },
                    "i404": null
                } },
                "errors": [{ "type": "NOT_FOUND", "path": ["repository", "i404"], "message": "Could not resolve to an issue or pull request with the number of 404." }]
            }),
        ),
        // Lot de dépôts : r1 introuvable, r0 lu.
        (
            "POST /api/graphql*r1: repository",
            200,
            json!({
                "data": { "r0": { "pullRequests": { "nodes": [pr(1), pr(3)] } }, "r1": null },
                "errors": [{ "type": "NOT_FOUND", "path": ["r1"], "message": "Could not resolve to a Repository with the name 'acme/disparu'." }]
            }),
        ),
        // Projets sans la portée : erreur courte, portée nommée.
        (
            "POST /api/graphql*projectsV2",
            200,
            json!({
                "data": { "repository": null },
                "errors": [
                    { "type": "INSUFFICIENT_SCOPES", "message": "Your token has not been granted the required scopes to execute this query. The 'projectsV2' field requires one of the following scopes: ['read:project'], but your token has only been granted the: ['repo'] scopes." },
                    { "type": "INSUFFICIENT_SCOPES", "message": "Your token has not been granted the required scopes to execute this query. The 'projectsV2' field requires one of the following scopes: ['read:project'], but your token has only been granted the: ['repo'] scopes." }
                ]
            }),
        ),
        // Limite de débit de GraphQL (statut 200).
        (
            "POST /api/graphql*review-requested",
            200,
            json!({ "errors": [{ "type": "RATE_LIMITED", "message": "API rate limit exceeded" }] }),
        ),
        // Dépôt introuvable.
        (
            "POST /api/graphql*pullRequests(states: $states",
            200,
            json!({ "data": { "repository": null }, "errors": [{ "type": "NOT_FOUND", "path": ["repository"], "message": "Could not resolve to a Repository." }] }),
        ),
    ])
    .await;
    let account = account(&base);

    let titles = api().issue_titles(&account, &repo(), &[404, 2, 1, 2]).await.unwrap();
    let found: Vec<(u64, &str, bool)> = titles
        .iter()
        .map(|t| (t.number, t.state.as_str(), t.pull_request))
        .collect();
    assert_eq!(found, [(1, "closed", false), (2, "merged", true)]);
    // Numéros dédoublonnés, un alias chacun, une seule requête.
    let request = requests(&seen)[0].clone();
    assert!(
        request.contains("i1: issueOrPullRequest(number: 1)") && request.contains("i404:"),
        "{request}"
    );
    assert_eq!(request.matches("issueOrPullRequest(number: 2)").count(), 1);

    let repos = [repo(), RepoRef::parse("acme/disparu").unwrap()];
    let batch = api().open_pull_requests(&account, &repos).await.unwrap();
    let numbers: Vec<u64> = batch.items.iter().map(|i| i.pr.number).collect();
    assert_eq!(numbers, [3, 1], "les plus récemment modifiées d'abord");
    assert_eq!(batch.items[0].repo, "acme/api");
    assert_eq!(batch.items[0].pr.author, "ghost");
    assert_eq!(batch.failed.len(), 1);
    assert_eq!(batch.failed[0].repo, "acme/disparu");
    assert_eq!(batch.failed[0].error.code, ErrorCode::NotFound);
    assert_eq!(batch.failed[0].error.subject.as_deref(), Some("acme/disparu"));

    let error = api().projects(&account, &repo()).await.unwrap_err();
    assert_eq!(error.code, ErrorCode::MissingScope);
    assert_eq!(error.subject.as_deref(), Some("read:project"));
    // Messages identiques dédoublonnés.
    assert_eq!(error.detail.as_deref().unwrap().matches("Your token").count(), 1);

    let error = api().my_pull_requests(&account).await.unwrap_err();
    assert_eq!(error.code, ErrorCode::RateLimited);

    let error = api().pull_requests(&account, &repo(), PrFilter::All).await.unwrap_err();
    assert_eq!(error.code, ErrorCode::NotFound);

    // Réponse sans `data` ni `errors` : illisible.
    let (base, _) = serve(vec![("POST /api/graphql", 200, json!({ "message": "?" }))]).await;
    let error = api().my_pull_requests(&super::tests::account(&base)).await.unwrap_err();
    assert_eq!(error.code, ErrorCode::UnexpectedResponse);
}

#[tokio::test]
async fn scopes_and_refusals_are_diagnosed() {
    let (base, _) = serve_replies(vec![
        (
            "GET /api/v3/user",
            vec![
                Reply::value(200, json!({ "login": "camille", "email": "" }))
                    .header("X-OAuth-Scopes", "repo")
                    .header("X-RateLimit-Limit", "5000")
                    .header("X-RateLimit-Remaining", "4999"),
            ],
        ),
        // Dépôt privé hors de portée : GitHub répond 404 et nomme la portée acceptée.
        (
            "GET /api/v3/repos/acme/secret",
            vec![
                Reply::json(404, r#"{"message":"Not Found"}"#)
                    .header("X-OAuth-Scopes", "read:org")
                    .header("X-Accepted-OAuth-Scopes", "repo"),
            ],
        ),
        // Organisation protégée par SAML.
        (
            "GET /api/v3/repos/acme/sso",
            vec![
                Reply::json(
                    403,
                    r#"{"message":"Resource protected by organization SAML enforcement."}"#,
                )
                .header(
                    "X-GitHub-SSO",
                    "required; url=https://github.com/orgs/acme/sso?authorization_request=abc",
                ),
            ],
        ),
        // Introuvable, même avec la bonne portée.
        (
            "GET /api/v3/repos/acme/vide",
            vec![
                Reply::json(404, r#"{"message":"Not Found"}"#)
                    .header("X-OAuth-Scopes", "repo")
                    .header("X-Accepted-OAuth-Scopes", "repo"),
            ],
        ),
        (
            "GET /api/v3/repos/acme/refuse",
            vec![Reply::json(401, r#"{"message":"Bad credentials"}"#)],
        ),
    ])
    .await;
    let account = account(&base);
    let check = api().check(&account, DEFAULT_SCOPES).await.unwrap();
    assert_eq!(check.login, "camille");
    assert_eq!(check.email, None);
    assert_eq!(check.token_kind, TokenKind::Classic);
    assert_eq!(check.scopes, Some(vec!["repo".to_owned()]));
    assert_eq!(check.missing_scopes, ["read:org", "read:project"]);
    assert_eq!(check.rate_limit.unwrap().remaining, 4999);

    let get = |name: &str| {
        let repo = RepoRef::new("acme", name).unwrap();
        let account = account.clone();
        async move { api().repository(&account, &repo).await.unwrap_err() }
    };
    let error = get("secret").await;
    assert_eq!(error.code, ErrorCode::MissingScope);
    assert_eq!(error.subject.as_deref(), Some("repo"));
    let error = get("sso").await;
    assert_eq!(error.code, ErrorCode::SsoRequired);
    assert_eq!(
        error.detail.as_deref(),
        Some("https://github.com/orgs/acme/sso?authorization_request=abc")
    );
    assert_eq!(get("vide").await.code, ErrorCode::NotFound);
    let error = get("refuse").await;
    assert_eq!(error.code, ErrorCode::TokenRejected);
    assert_eq!(error.detail.as_deref(), Some("401 Bad credentials"));
}

#[tokio::test]
async fn issue_writes_use_rest() {
    let issue = json!({ "node_id": "I_9", "number": 9, "title": "Plantage", "state": "open",
                        "user": { "login": "camille" }, "labels": [], "assignees": [],
                        "html_url": "https://ghe/acme/api/issues/9" });
    let (base, seen) = serve(vec![
        ("POST /api/v3/repos/acme/api/issues/9/comments", 201, json!({ "id": 1, "node_id": "IC_1", "body": "Vu", "user": { "login": "camille" }, "created_at": "2026-10-01T10:00:00Z" })),
        ("POST /api/v3/repos/acme/api/issues", 201, issue.clone()),
        ("PATCH /api/v3/repos/acme/api/issues/9", 200, issue),
    ])
    .await;
    let github = connector(json!([{ "id": "ghe", "host": base, "auth": { "type": "pat", "token": "ghp_jeton" } }]));
    let created = github
        .invoke(
            "create_issue",
            json!({ "repo": "acme/api", "title": " Plantage ", "body": "Au démarrage", "labels": ["bug"] }),
        )
        .await
        .unwrap();
    assert_eq!(created["number"], 9);
    assert_eq!(created["id"], "I_9");
    let updated = github
        .invoke(
            "update_issue",
            json!({ "repo": "acme/api", "number": 9, "state": "closed", "stateReason": "not-planned" }),
        )
        .await
        .unwrap();
    assert_eq!(updated["state"], "open");
    let comment = github
        .invoke(
            "comment_issue",
            json!({ "repo": "acme/api", "number": 9, "body": "Vu" }),
        )
        .await
        .unwrap();
    assert_eq!(comment["id"], "IC_1");
    let sent = requests(&seen);
    assert!(
        sent[0].contains(r#""title":"Plantage""#) && sent[0].contains(r#""labels":["bug"]"#),
        "{}",
        sent[0]
    );
    assert!(
        sent[1].contains(r#"{"state":"closed","state_reason":"not_planned"}"#),
        "{}",
        sent[1]
    );

    let missing = github
        .invoke(
            "update_issue",
            json!({ "repo": "acme/api", "number": 404, "title": "x" }),
        )
        .await
        .unwrap_err();
    assert_eq!(missing.code, ErrorCode::IssueNotFound);
    assert_eq!(missing.subject.as_deref(), Some("acme/api#404"));
    // Une écriture ratée n'est jamais répétée.
    assert_eq!(seen_len(&seen), 4);
}

fn seen_len(seen: &crate::testing::Seen) -> usize {
    seen.lock().unwrap().len()
}

#[tokio::test]
async fn pull_request_review_combines_graphql_and_rest() {
    let mut detail = super::review::tests::sample();
    detail["repository"]["pullRequest"]["files"] = json!({ "pageInfo": { "hasNextPage": false }, "nodes": [{ "path": "src/a.ts", "viewerViewedState": "VIEWED" }] });
    let (base, seen) = serve(vec![
        ("POST /api/graphql*pullRequest(number: $number)", 200, json!({ "data": detail })),
        (
            "GET /api/v3/repos/acme/api/pulls/42/files",
            200,
            json!([{ "filename": "src/a.ts", "status": "modified", "additions": 3, "deletions": 1, "patch": "@@ -1 +1 @@" }]),
        ),
        (
            "POST /api/v3/repos/acme/api/pulls/42/reviews",
            422,
            json!({ "message": "Unprocessable Entity", "errors": ["Can not approve your own pull request"] }),
        ),
        (
            "POST /api/graphql*addPullRequestReviewThreadReply",
            200,
            json!({ "data": { "addPullRequestReviewThreadReply": { "comment": { "id": "C_9", "body": "D'accord", "author": { "login": "relecteur" } } } } }),
        ),
    ])
    .await;
    let github = connector(json!([{ "id": "ghe", "host": base, "auth": { "type": "pat", "token": "ghp_jeton" } }]));
    let pr = github
        .invoke("pull_request", json!({ "repo": "acme/api", "number": 42 }))
        .await
        .unwrap();
    assert_eq!(pr["headSha"], "abc123");
    assert_eq!(pr["files"][0]["viewed"], "viewed");
    assert_eq!(pr["files"][0]["patch"], "@@ -1 +1 @@");
    assert_eq!(pr["threads"].as_array().unwrap().len(), 2);
    assert!(
        requests(&seen)
            .iter()
            .any(|r| r.starts_with("GET /api/v3/repos/acme/api/pulls/42/files?per_page=100&page=1 "))
    );

    let review = json!({ "event": "approve", "commitId": "abc123", "comments": [{ "path": "src/a.ts", "line": 2, "body": "Bien" }] });
    let error = github
        .invoke(
            "submit_review",
            json!({ "repo": "acme/api", "number": 42, "review": review }),
        )
        .await
        .unwrap_err();
    assert_eq!(error.code, ErrorCode::OwnPullRequest);

    let reply = github
        .invoke("reply_thread", json!({ "threadId": "T_1", "body": "D'accord" }))
        .await
        .unwrap();
    assert_eq!(reply["id"], "C_9");
}

#[tokio::test]
async fn connector_accounts_and_references() {
    let (base, seen) = serve(vec![(
        "POST /api/graphql*issueOrPullRequest",
        200,
        json!({ "data": { "repository": { "i42": { "__typename": "PullRequest", "number": 42, "title": "Pagination", "url": "u", "state": "OPEN" } } } }),
    )])
    .await;
    let none = connector(json!([]));
    assert_eq!(
        none.invoke("issues", json!({ "repo": "acme/api" })).await.unwrap_err(),
        err!(NoSite, "github")
    );
    assert_eq!(
        none.invoke("nope", json!({})).await.unwrap_err(),
        err!(UnknownAction, "nope")
    );

    let github = connector(json!([{ "id": "ghe", "host": base, "auth": { "type": "pat", "token": "ghp_jeton" } }]));
    let unknown = github
        .invoke("issues", json!({ "repo": "acme/api", "accountId": "x" }))
        .await;
    assert_eq!(unknown.unwrap_err(), err!(UnknownSite, "x"));
    let invalid = github
        .invoke("issue", json!({ "repo": "acme", "number": 1 }))
        .await
        .unwrap_err();
    assert_eq!(invalid.subject.as_deref(), Some("repo"));

    let resolved = github
        .invoke("resolve", json!({ "reference": "#42", "repo": "acme/api" }))
        .await
        .unwrap();
    assert_eq!(resolved["title"]["title"], "Pagination");
    assert_eq!(resolved["title"]["pullRequest"], true);
    let by_url = github
        .invoke(
            "resolve",
            json!({ "reference": format!("{base}/acme/api/pull/42/files") }),
        )
        .await
        .unwrap();
    assert_eq!(by_url["reference"]["kind"], "pullRequest");
    assert_eq!(requests(&seen).len(), 2);
    let run = github
        .invoke(
            "resolve",
            json!({ "reference": format!("{base}/acme/api/actions/runs/7/job/70") }),
        )
        .await
        .unwrap();
    assert_eq!(run["reference"]["jobId"], 70);
    assert!(run["title"].is_null());
    let elsewhere = github
        .invoke(
            "resolve",
            json!({ "reference": "https://github.com/acme/api/issues/1" }),
        )
        .await
        .unwrap_err();
    assert_eq!(elsewhere, err!(SiteNotConfigured, "github.com"));
    let nonsense = github
        .invoke("resolve", json!({ "reference": "pas une référence" }))
        .await;
    assert_eq!(nonsense.unwrap_err(), err!(InvalidReference, "pas une référence"));

    // Le manifeste décrit chaque action traitée.
    let ids: Vec<&str> = github.manifest().actions.iter().map(|a| a.id.as_str()).collect();
    assert!(ids.contains(&"job_log") && ids.contains(&"login_start") && ids.contains(&"move_project_item"));
}

#[tokio::test]
async fn code_scanning_alerts_pages_and_states() {
    let alert = |number: u64| {
        json!({
            "number": number, "state": "open", "html_url": format!("https://ghe/acme/api/security/code-scanning/{number}"),
            "created_at": "2026-10-01T10:00:00Z", "updated_at": "2026-10-02T10:00:00Z",
            "rule": { "id": "cs/sql-injection", "name": "cs/sql-injection", "severity": "error",
                      "security_severity_level": "high", "description": "SQL query built from user-controlled sources",
                      "tags": ["security", "external/cwe/cwe-089"] },
            "tool": { "name": "CodeQL", "version": "2.19.3", "guid": null },
            "most_recent_instance": {
                "ref": "refs/heads/main", "analysis_key": ".github/workflows/codeql.yml:analyze",
                "category": "/language:csharp", "environment": "{}", "state": "open", "commit_sha": "acb5820",
                "message": { "text": "This query depends on this ASP.NET Core MVC action method parameter." },
                "location": { "path": "Controllers/UsersController.cs", "start_line": 42, "end_line": 42,
                              "start_column": 47, "end_column": 52 },
                "classifications": []
            }
        })
    };
    let full_page: Vec<Value> = (1..=100).map(alert).collect();
    // Code scanning : dernière page annoncée par `Link` (`rel="last"`).
    let link = r#"<{base}/api/v3/repos/acme/api/code-scanning/alerts?state=open&ref=refs%2Fheads%2Fmain&tool_name=CodeQL&per_page=100&page=2>; rel="next", <{base}/api/v3/repos/acme/api/code-scanning/alerts?state=open&ref=refs%2Fheads%2Fmain&tool_name=CodeQL&per_page=100&page=2>; rel="last""#;
    let (base, seen) = serve_replies(vec![
        (
            "GET /api/v3/repos/acme/api/code-scanning/alerts*page=2",
            vec![Reply::value(200, json!([alert(101)]))],
        ),
        (
            "GET /api/v3/repos/acme/api/code-scanning/alerts?",
            vec![Reply::value(200, Value::Array(full_page)).header("Link", link)],
        ),
        (
            "GET /api/v3/repos/acme/api/secret-scanning/alerts",
            vec![Reply::value(
                404,
                json!({ "message": "Secret scanning is disabled on this repository." }),
            )],
        ),
        (
            "GET /api/v3/repos/acme/api/code-scanning/alerts/7/instances",
            vec![Reply::value(200, json!([alert(7)["most_recent_instance"]]))],
        ),
        (
            "GET /api/v3/repos/acme/api/code-scanning/alerts/7",
            vec![Reply::value(200, alert(7))],
        ),
        (
            "PATCH /api/v3/repos/acme/api/code-scanning/alerts/7",
            vec![Reply::value(200, alert(7))],
        ),
    ])
    .await;
    let query = AlertQuery {
        reference: Some("refs/heads/main".into()),
        tool_name: Some("CodeQL".into()),
        ..AlertQuery::default()
    };
    let list = api()
        .code_scanning_alerts(&account(&base), &repo(), &query)
        .await
        .unwrap();
    assert_eq!(list.items.len(), 101);
    assert!(!list.truncated);
    let first = &list.items[0];
    assert_eq!(first.severity, AlertSeverity::High);
    assert_eq!(first.rule.id, "cs/sql-injection");
    let instance = first.most_recent_instance.as_ref().unwrap();
    assert_eq!(instance.category.as_deref(), Some("/language:csharp"));
    assert_eq!(instance.environment, None);
    assert_eq!(instance.location.as_ref().unwrap().start_line, Some(42));
    assert_eq!(first.created_at, 1_790_848_800);
    let sent = requests(&seen);
    // Première page sans `page` (refusé par Dependabot), la suivante d'après le `Link`.
    assert!(
        sent[0].starts_with(
            "GET /api/v3/repos/acme/api/code-scanning/alerts?state=open&ref=refs%2Fheads%2Fmain&tool_name=CodeQL&per_page=100 "
        ),
        "{}",
        sent[0]
    );
    assert!(sent[1].contains("&page=2"), "{}", sent[1]);

    // Fonction désactivée : 404 rendu tel quel (sujet : le dépôt).
    let disabled = api()
        .security_alerts(
            &account(&base),
            &repo(),
            AlertKind::SecretScanning,
            &AlertQuery::default(),
        )
        .await
        .unwrap_err();
    assert_eq!(disabled.code, ErrorCode::NotFound);
    assert_eq!(disabled.subject.as_deref(), Some("acme/api"));
    // Plafond de pages atteint : liste tronquée.
    let capped = api()
        .security_alerts(
            &account(&base),
            &repo(),
            AlertKind::CodeScanning,
            &AlertQuery {
                max_pages: Some(1),
                ..AlertQuery::default()
            },
        )
        .await
        .unwrap();
    assert_eq!(capped.items.len(), 100);
    assert!(capped.truncated);
    assert_eq!(capped.items[0].location, "Controllers/UsersController.cs:42");

    let detail = api().code_scanning_alert(&account(&base), &repo(), 7).await.unwrap();
    assert_eq!(detail.number, 7);
    let instances = api()
        .code_scanning_instances(&account(&base), &repo(), 7, Some("refs/heads/main"))
        .await
        .unwrap();
    assert_eq!(instances[0].reference, "refs/heads/main");

    let update = AlertUpdate {
        state: "dismissed".into(),
        dismissed_reason: Some(DismissReason::FalsePositive),
        dismissed_comment: Some("Paramètre validé en amont".into()),
    };
    api()
        .update_code_scanning_alert(&account(&base), &repo(), 7, &update)
        .await
        .unwrap();
    let patch = requests(&seen).into_iter().find(|r| r.starts_with("PATCH")).unwrap();
    let body: Value = serde_json::from_str(patch.split(" | ").nth(2).unwrap()).unwrap();
    assert_eq!(
        body,
        json!({ "state": "dismissed", "dismissed_reason": "false positive", "dismissed_comment": "Paramètre validé en amont" })
    );
    let missing_reason = AlertUpdate {
        state: "dismissed".into(),
        dismissed_reason: None,
        dismissed_comment: None,
    };
    assert_eq!(
        api()
            .update_code_scanning_alert(&account(&base), &repo(), 7, &missing_reason)
            .await
            .unwrap_err(),
        Error::invalid_input("dismissedReason")
    );
}

#[tokio::test]
async fn sarif_upload_and_status() {
    let (base, seen) = serve(vec![
        (
            "POST /api/v3/repos/acme/api/code-scanning/sarifs",
            202,
            json!({ "id": "47177e22-5596-11eb-80a1-c1e54ef945c6", "url": "{base}/api/v3/repos/acme/api/code-scanning/sarifs/47177e22" }),
        ),
        (
            "GET /api/v3/repos/acme/api/code-scanning/sarifs/47177e22",
            200,
            json!({ "processing_status": "failed", "analyses_url": null, "errors": ["Invalid SARIF: missing runs"] }),
        ),
    ])
    .await;
    let upload = SarifUpload {
        commit_sha: "4b6472266afd7b471e86085a6659e8c7f2b119da".into(),
        reference: "refs/heads/main".into(),
        sarif: b"{\"runs\":[]}".to_vec(),
        tool_name: Some("Baku".into()),
        ..SarifUpload::default()
    };
    let receipt = api().upload_sarif(&account(&base), &repo(), &upload).await.unwrap();
    assert_eq!(receipt.id, "47177e22-5596-11eb-80a1-c1e54ef945c6");
    let post = &requests(&seen)[0];
    assert!(
        post.contains(r#""commit_sha":"4b6472266afd7b471e86085a6659e8c7f2b119da","ref":"refs/heads/main","sarif":""#),
        "{post}"
    );
    assert!(post.contains(r#""tool_name":"Baku""#), "{post}");
    let status = api().sarif_status(&account(&base), &repo(), "47177e22").await.unwrap();
    assert_eq!(status.processing_status, "failed");
    assert_eq!(status.errors, ["Invalid SARIF: missing runs"]);

    // Par le connecteur : SARIF passé en texte.
    let github = connector(json!([{ "id": "ghe", "host": base, "auth": { "type": "pat", "token": "ghp_jeton" } }]));
    let value = github
        .invoke(
            "upload_sarif",
            json!({ "repo": "acme/api", "commitSha": "4b64722", "ref": "refs/heads/main", "sarif": "{\"runs\":[]}" }),
        )
        .await
        .unwrap();
    assert_eq!(value["id"], "47177e22-5596-11eb-80a1-c1e54ef945c6");
    let missing = github
        .invoke(
            "upload_sarif",
            json!({ "repo": "acme/api", "commitSha": "4b64722", "sarif": "{}" }),
        )
        .await
        .unwrap_err();
    assert_eq!(missing, Error::invalid_input("ref"));
}

#[tokio::test]
async fn contributor_stats_counts_in_one_query_and_reports_computing() {
    let counts = Reply::value(
        200,
        json!({ "data": {
            "viewer": { "login": "camille" },
            "opened": { "issueCount": 4 }, "merged": { "issueCount": 3 }, "reviewed": { "issueCount": 7 },
            "issuesOpened": { "issueCount": 2 }, "issuesClosed": { "issueCount": 1 }
        } }),
    );
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    let recent = now - now.rem_euclid(7 * 86_400) - 7 * 86_400;
    let (base, seen) = serve_replies(vec![
        ("POST /api/graphql", vec![counts.clone(), counts]),
        (
            "GET /api/v3/repos/acme/api/stats/contributors",
            vec![
                Reply::json(202, "{}"),
                Reply::value(
                    200,
                    json!([
                        { "author": { "login": "camille", "avatar_url": "https://a/c" },
                          "weeks": [ { "w": 0, "a": 999, "d": 999, "c": 99 },
                                     { "w": recent, "a": 40, "d": 5, "c": 6 } ] },
                        { "author": { "login": "zoe" }, "weeks": [ { "w": recent, "a": 1, "d": 1, "c": 1 } ] }
                    ]),
                ),
            ],
        ),
    ])
    .await;
    let api = api();
    let first = api
        .contributor_stats(&account(&base), &repo(), None, Some(4))
        .await
        .unwrap();
    assert!(first.computing);
    assert!(first.weeks.is_empty());
    assert_eq!(first.login, "camille");
    assert_eq!(first.counts.pulls_reviewed, 7);

    let ready = api
        .contributor_stats(&account(&base), &repo(), None, Some(4))
        .await
        .unwrap();
    assert!(!ready.computing);
    // La semaine d'il y a des années est hors période.
    assert_eq!((ready.commits, ready.additions, ready.deletions), (6, 40, 5));
    assert_eq!(ready.contributors.len(), 2);
    assert_eq!(ready.weeks_count, 4);
    let graphql = requests(&seen).into_iter().find(|r| r.contains("graphql")).unwrap();
    assert!(graphql.contains("author:@me"), "{graphql}");

    let bad = api
        .contributor_stats(&account(&base), &repo(), Some("a b"), None)
        .await
        .unwrap_err();
    assert_eq!(bad.code, ErrorCode::InvalidInput);
}

#[tokio::test]
async fn dependabot_alerts_follow_the_cursor_without_page() {
    let alert = |n: u64| {
        json!({
            "number": n, "state": "open", "html_url": format!("https://github.com/acme/api/security/dependabot/{n}"),
            "created_at": "2026-10-01T10:00:00Z", "updated_at": "2026-10-01T10:00:00Z",
            "dependency": { "package": { "ecosystem": "npm", "name": "lodash" }, "manifest_path": "package.json" },
            "security_advisory": { "summary": "Prototype pollution", "severity": "high", "ghsa_id": "GHSA-xxxx" },
            "security_vulnerability": { "severity": "high", "first_patched_version": { "identifier": "4.17.21" } }
        })
    };
    // Dependabot : curseur `after` dans le `Link`, jamais de `rel="last"` ni de `page`.
    let link = r#"<{base}/api/v3/repos/acme/api/dependabot/alerts?state=open&per_page=100&after=Y3Vyc29y>; rel="next""#;
    let (base, seen) = serve_replies(vec![
        (
            "GET /api/v3/repos/acme/api/dependabot/alerts*after=Y3Vyc29y",
            vec![Reply::value(200, json!([alert(101)]))],
        ),
        (
            "GET /api/v3/repos/acme/api/dependabot/alerts?",
            vec![Reply::value(200, Value::Array((1..=100).map(alert).collect())).header("Link", link)],
        ),
    ])
    .await;
    let list = api()
        .security_alerts(&account(&base), &repo(), AlertKind::Dependabot, &AlertQuery::default())
        .await
        .unwrap();
    assert_eq!(list.items.len(), 101);
    assert!(!list.truncated);
    let sent = requests(&seen);
    assert_eq!(sent.len(), 2);
    assert!(
        sent[0].starts_with("GET /api/v3/repos/acme/api/dependabot/alerts?state=open&per_page=100 "),
        "{}",
        sent[0]
    );
    assert!(sent[1].contains("after=Y3Vyc29y"), "{}", sent[1]);
    assert!(
        sent.iter().all(|r| !r.contains("page=") || r.contains("per_page=")),
        "{sent:?}"
    );
    assert!(
        sent.iter().all(|r| !r.contains("&page=") && !r.contains("?page=")),
        "{sent:?}"
    );
}
