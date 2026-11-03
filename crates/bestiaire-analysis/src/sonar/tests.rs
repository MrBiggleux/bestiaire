//! Arguments des scanners, fichiers de réglages, et client de l'API Web contre un faux serveur
//! local qui rend des réponses enregistrées de SonarQube 10.x et 9.9 (`fixtures/sonar/`).

use std::time::Duration;

use bestiaire_net::{AppIdentity, ClientConfig, RetryPolicy};
use serde_json::Value;

use super::*;
use crate::testing::{Reply, Seen, serve, serve_replies};
use crate::{ErrorCode, Severity};

fn fixture(name: &str) -> String {
    let path = format!("{}/fixtures/sonar/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path} : {e}"))
}

fn recorded(name: &str) -> Value {
    serde_json::from_str(&fixture(name)).unwrap()
}

fn client() -> SonarClient {
    SonarClient::new(
        ClientConfig::new(AppIdentity::new("Bestiaire", "1.2.3"))
            .no_proxy()
            .retry(RetryPolicy {
                max_attempts: 3,
                base_delay: Duration::from_millis(5),
                max_delay: Duration::from_secs(5),
            }),
    )
}

fn server(base: &str) -> SonarServer {
    SonarServer::sonarqube(base, "squ_jeton").unwrap().local_network(true)
}

fn requests(seen: &Seen) -> Vec<String> {
    seen.lock().unwrap().clone()
}

#[test]
fn arguments_des_scanners() {
    // Mêmes arguments que l'action Sonar de Makeneko.
    let settings = ScannerSettings {
        host_url: "https://sonar.local".into(),
        token: "tok".into(),
        project_key: "app".into(),
        project_name: "App".into(),
        properties: parse_properties("sonar.exclusions=**/Migrations/**"),
        wait_quality_gate: true,
        ..ScannerSettings::default()
    };
    assert_eq!(
        scanner_arguments(Scanner::Dotnet, &settings),
        [
            "sonarscanner",
            "begin",
            "/k:app",
            "/n:App",
            "/d:sonar.host.url=https://sonar.local",
            "/d:sonar.token=tok",
            "/d:sonar.qualitygate.wait=true",
            "/d:sonar.exclusions=**/Migrations/**"
        ]
    );
    let cli = ScannerSettings {
        project_key: "app".into(),
        organization: "org".into(),
        ..ScannerSettings::default()
    };
    assert_eq!(
        scanner_arguments(Scanner::Cli, &cli),
        ["-Dsonar.projectKey=app", "-Dsonar.organization=org"]
    );
    assert_eq!(end_arguments(" tok "), ["sonarscanner", "end", "/d:sonar.token=tok"]);
    assert_eq!(end_arguments(""), ["sonarscanner", "end"]);
    assert_eq!(
        parse_properties("a=1; b = 2\nsans égal\n c=x=y "),
        [
            ("a".into(), "1".into()),
            ("b".into(), "2".into()),
            ("c".into(), "x=y".into())
        ]
    );
    assert_eq!(serde_json::to_value(Scanner::Dotnet).unwrap(), "dotnet");
}

#[test]
fn fichiers_de_reglages() {
    let properties = read_properties(&fixture("sonar-project.properties"));
    let get = |key: &str| properties.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str());
    assert_eq!(get("sonar.projectName"), Some("Acme Web"));
    assert_eq!(get("sonar.organization"), Some("acme"));
    assert_eq!(get("sonar.exclusions"), Some("**/*.spec.ts,**/environments/**"));
    assert_eq!(get("sonar.host.url"), Some("https://sonar.acme.fr"));
    assert_eq!(get("sonar.projectDescription"), Some("Café à emporter"));
    let binding = ProjectBinding::from_properties(&properties);
    assert_eq!(binding.project_key.as_deref(), Some("acme-web"));

    let xml = read_analysis_xml(&fixture("SonarQube.Analysis.xml"));
    assert_eq!(xml.len(), 3);
    let binding = ProjectBinding::from_properties(&xml).or(ProjectBinding {
        organization: Some("acme".into()),
        project_key: Some("autre".into()),
        ..ProjectBinding::default()
    });
    assert_eq!(binding.project_key.as_deref(), Some("acme-api"));
    assert_eq!(binding.host_url.as_deref(), Some("https://sonar.acme.fr"));
    assert_eq!(binding.organization.as_deref(), Some("acme"));
    assert!(read_analysis_xml("<pas du xml").is_empty());

    let task = ReportTask::parse(&fixture("report-task.txt"));
    assert_eq!(task.ce_task_id.as_deref(), Some("AZJ8a9KQ3w2eF1gH4iJk"));
    assert_eq!(task.project_key.as_deref(), Some("acme-api"));
    assert_eq!(task.branch.as_deref(), Some("main"));
    assert_eq!(
        task.dashboard_url.as_deref(),
        Some("https://sonar.acme.fr/dashboard?id=acme-api&branch=main")
    );
}

#[tokio::test]
async fn issues_par_lots() {
    let (base, seen) = serve(vec![
        ("GET /api/issues/search*p=2&ps", 200, recorded("issues-search-p2.json")),
        ("GET /api/issues/search*p=3&ps", 200, recorded("issues-search-p3.json")),
        ("GET /api/issues/search", 200, recorded("issues-search-p1.json")),
    ])
    .await;
    let list = client()
        .issues(
            &server(&base),
            "acme-api",
            &Target::branch("main"),
            &IssueQuery::default(),
        )
        .await
        .unwrap();
    // 1 203 annoncées : trois pages de 500, la première d'abord, les deux autres ensemble.
    let seen = requests(&seen);
    assert_eq!(seen.len(), 3);
    assert!(
        seen[0].starts_with(
            "GET /api/issues/search?componentKeys=acme-api&branch=main&resolved=false&additionalFields=rules%2Ctransitions%2Cactions&p=1&ps=500 "
        ),
        "{}",
        seen[0]
    );
    assert!(seen[0].contains("| Bestiaire/1.2.3 |"));
    assert!(seen[0].contains("| Bearer squ_jeton |"));
    assert_eq!(list.total, 1203);
    assert!(list.truncated);
    assert_eq!(list.items.len(), 4);

    let unused = &list.items[0];
    assert_eq!(unused.rule, "csharpsquid:S1481");
    assert_eq!(unused.path.as_deref(), Some("src/Acme.Api/Services/ReportBuilder.cs"));
    assert_eq!(unused.level, Severity::Low);
    assert_eq!(unused.kind.as_deref(), Some("CODE_SMELL"));
    assert_eq!(unused.issue_status.as_deref(), Some("OPEN"));
    assert_eq!(unused.transitions, ["accept", "falsepositive", "confirm"]);
    // La plus forte des sévérités d'impact.
    let bug = &list.items[1];
    assert_eq!(bug.level, Severity::High);
    assert_eq!(bug.assignee.as_deref(), Some("cmartin"));
    assert_eq!(bug.flows[0].locations[0].message.as_deref(), Some("'user' is null."));
    assert_eq!(
        bug.flows[0].locations[0].path.as_deref(),
        Some("src/Acme.Api/Controllers/UsersController.cs")
    );
    // SonarQube 9.9 : ancienne sévérité seulement ; chemin d'un composant hors de la liste.
    let injection = &list.items[2];
    assert_eq!(injection.level, Severity::Critical);
    assert_eq!(injection.kind.as_deref(), Some("VULNERABILITY"));
    assert_eq!(
        injection.flows[0].locations[0].path.as_deref(),
        Some("src/Acme.Api/Controllers/ReportsController.cs")
    );
    let ts = &list.items[3];
    assert_eq!(ts.path.as_deref(), Some("src/app/users/user-card.component.ts"));
    assert_eq!(ts.text_range.as_ref().unwrap().end_line, 15);
    assert_eq!(ts.severity, None);
    assert_eq!(ts.level, Severity::Medium);
    // Règles citées, une fois chacune.
    assert_eq!(list.rules.len(), 3);
    let value = serde_json::to_value(&list.items[0]).unwrap();
    assert_eq!(value["type"], "CODE_SMELL");
    assert_eq!(value["textRange"]["startOffset"], 16);
}

#[tokio::test]
async fn issues_limitees_sonarcloud_et_pr() {
    let (base, seen) = serve(vec![("GET /api/issues/search", 200, recorded("issues-search-p1.json"))]).await;
    let mut cloud = SonarServer::sonarcloud("acme", "jeton").local_network(true);
    cloud.url = base;
    let query = IssueQuery {
        resolved: None,
        types: vec!["BUG".into(), "VULNERABILITY".into()],
        limit: Some(2),
        ..IssueQuery::default()
    };
    let list = client()
        .issues(&cloud, "acme-api", &Target::pull_request("42"), &query)
        .await
        .unwrap();
    assert_eq!(list.items.len(), 2);
    assert!(list.truncated);
    let seen = requests(&seen);
    assert_eq!(seen.len(), 1);
    assert!(
        seen[0].starts_with(
            "GET /api/issues/search?componentKeys=acme-api&pullRequest=42&organization=acme&types=BUG%2CVULNERABILITY&additionalFields=rules%2Ctransitions%2Cactions&p=1&ps=2 "
        ),
        "{}",
        seen[0]
    );
}

#[tokio::test]
async fn erreurs_codees() {
    let (base, _) = serve_replies(vec![
        (
            "GET /api/issues/search",
            vec![Reply::value(404, recorded("error-not-found.json"))],
        ),
        ("GET /api/qualitygates", vec![Reply::json(401, "")]),
        ("GET /api/hotspots/search", vec![Reply::json(200, r#"{"paging":{}}"#)]),
        (
            "GET /api/authentication/validate",
            vec![
                Reply::json(429, "").header("Retry-After", "0"),
                Reply::json(200, r#"{"valid":true}"#),
            ],
        ),
    ])
    .await;
    let api = client();
    // Limite de débit : lecture reprise après `Retry-After`.
    assert!(api.validate(&server(&base)).await.unwrap());
    let missing = api
        .issues(&server(&base), "acme-nope", &Target::default(), &IssueQuery::default())
        .await
        .unwrap_err();
    assert_eq!(missing.code, ErrorCode::ProjectNotFound);
    assert_eq!(missing.subject.as_deref(), Some("acme-nope"));
    assert_eq!(
        missing.detail.as_deref(),
        Some("404 Component key 'acme-nope' not found")
    );
    let rejected = api
        .quality_gate(&server(&base), "acme-api", &Target::default())
        .await
        .unwrap_err();
    assert_eq!(rejected.code, ErrorCode::TokenRejected);
    assert_eq!(rejected.subject.as_deref(), Some("127.0.0.1"));
    let odd = api
        .hotspots(&server(&base), "acme-api", &Target::default(), &HotspotQuery::default())
        .await
        .unwrap_err();
    assert_eq!(odd.code, ErrorCode::UnexpectedResponse);
    assert_eq!(
        api.issues(&server(&base), " ", &Target::default(), &IssueQuery::default())
            .await
            .unwrap_err()
            .code,
        ErrorCode::InvalidInput
    );
    // Adresse locale d'un serveur non déclaré comme tel : refusée.
    let public = SonarServer::sonarqube(&base, "").unwrap();
    assert_eq!(api.validate(&public).await.unwrap_err().code, ErrorCode::Blocked);
}

#[tokio::test]
async fn hotspots_et_quality_gate() {
    let (base, seen) = serve(vec![
        ("GET /api/hotspots/search", 200, recorded("hotspots-search.json")),
        (
            "GET /api/qualitygates/project_status",
            200,
            recorded("project-status.json"),
        ),
    ])
    .await;
    let api = client();
    let hotspots = api
        .hotspots(&server(&base), "acme-api", &Target::default(), &HotspotQuery::default())
        .await
        .unwrap();
    assert_eq!(hotspots.total, 2);
    assert!(!hotspots.truncated);
    assert_eq!(hotspots.items[0].security_category.as_deref(), Some("sql-injection"));
    assert_eq!(hotspots.items[0].level, Severity::High);
    assert_eq!(hotspots.items[0].rule_key.as_deref(), Some("csharpsquid:S2077"));
    assert_eq!(
        hotspots.items[1].path.as_deref(),
        Some("src/Acme.Api/Security/Tokens.cs")
    );
    assert_eq!(hotspots.items[1].level, Severity::Medium);

    let gate = api
        .quality_gate(&server(&base), "acme-api", &Target::pull_request("42"))
        .await
        .unwrap();
    assert_eq!(gate.status, GateStatus::Error);
    assert!(!gate.passed());
    let failing: Vec<&str> = gate
        .conditions
        .iter()
        .filter(|c| c.status == GateStatus::Error)
        .map(|c| c.metric_key.as_str())
        .collect();
    assert_eq!(failing, ["new_coverage", "new_violations"]);
    assert_eq!(gate.conditions[0].actual_value.as_deref(), Some("62.5"));
    let seen = requests(&seen);
    assert!(seen[0].starts_with("GET /api/hotspots/search?projectKey=acme-api&status=TO_REVIEW&p=1&ps=500 "));
    assert!(seen[1].starts_with("GET /api/qualitygates/project_status?projectKey=acme-api&pullRequest=42 "));
}

#[tokio::test]
async fn attente_de_la_tache() {
    let (base, seen) = serve_replies(vec![(
        "GET /api/ce/task",
        vec![
            Reply::value(200, recorded("ce-task-in-progress.json")),
            Reply::value(200, recorded("ce-task-success.json")),
        ],
    )])
    .await;
    let api = client();
    let task = api
        .wait_task(
            &server(&base),
            "AZJ8a9KQ3w2eF1gH4iJk",
            Duration::from_millis(10),
            Duration::from_secs(5),
        )
        .await
        .unwrap();
    assert_eq!(task.status, TaskStatus::Success);
    assert_eq!(task.analysis_id.as_deref(), Some("AZJ8aB1c2D3e4F5g6H7i"));
    assert_eq!(task.execution_time_ms, Some(19213));
    assert_eq!(task.warnings.len(), 1);
    assert_eq!(requests(&seen).len(), 2);
    assert!(requests(&seen)[0].starts_with("GET /api/ce/task?id=AZJ8a9KQ3w2eF1gH4iJk "));

    // Toujours en cours au bout du délai.
    let (base, _) = serve(vec![("GET /api/ce/task", 200, recorded("ce-task-in-progress.json"))]).await;
    let late = api
        .wait_task(
            &server(&base),
            "AZJ8",
            Duration::from_millis(20),
            Duration::from_millis(30),
        )
        .await
        .unwrap_err();
    assert_eq!(late.code, ErrorCode::TaskTimeout);
    assert_eq!(late.detail.as_deref(), Some("in-progress"));
}

#[tokio::test]
async fn ecritures_et_regles() {
    let (base, seen) = serve_replies(vec![
        (
            "POST /api/issues/do_transition",
            vec![Reply::value(200, recorded("do-transition.json"))],
        ),
        ("POST /api/issues/assign", vec![Reply::json(204, "")]),
        ("POST /api/hotspots/change_status", vec![Reply::json(204, "")]),
        (
            "GET /api/rules/show?key=csharpsquid%3AS1481",
            vec![Reply::value(200, recorded("rules-show.json"))],
        ),
        (
            "GET /api/rules/show",
            vec![Reply::value(404, recorded("error-not-found.json"))],
        ),
        ("GET /api/server/version", vec![Reply::json(200, "10.7.0.96327")]),
    ])
    .await;
    let api = client();
    // SonarQube 9.9 : jeton en authentification `basic`.
    let old = server(&base).scheme(TokenScheme::Basic);
    let issue = api
        .transition(&old, "AZJ7m1f0KQ8w3x2sF9aB", "falsepositive")
        .await
        .unwrap();
    assert_eq!(issue.resolution.as_deref(), Some("FALSE-POSITIVE"));
    assert_eq!(issue.issue_status.as_deref(), Some("FALSE_POSITIVE"));
    assert_eq!(issue.transitions, ["reopen"]);
    assert_eq!(api.assign(&server(&base), "AZJ7", Some("cmartin")).await.unwrap(), None);
    api.review_hotspot(&server(&base), "AZJ7m2", "REVIEWED", Some("SAFE"), None)
        .await
        .unwrap();

    let rules = api
        .rules(
            &server(&base),
            &["csharpsquid:S1481", "inconnue:S1", "csharpsquid:S1481"],
        )
        .await
        .unwrap();
    assert_eq!(rules.len(), 1);
    let rule = &rules[0];
    assert_eq!(rule.name, "Unused local variables should be removed");
    assert_eq!(rule.description_sections[1].context.as_deref(), Some("ASP.NET Core"));
    assert!(rule.html_desc.as_deref().unwrap().contains("Remove the variable."));
    assert_eq!(rule.tags, ["unused"]);
    // Deuxième lecture : le cache, sans requête.
    let before = requests(&seen).len();
    api.rule(&server(&base), "csharpsquid:S1481").await.unwrap();
    assert_eq!(requests(&seen).len(), before);
    assert_eq!(api.version(&server(&base)).await.unwrap(), "10.7.0.96327");

    let seen = requests(&seen);
    // Basic base64("squ_jeton:").
    assert!(seen[0].contains("| Basic c3F1X2pldG9uOg== |"), "{}", seen[0]);
    assert!(
        seen[0].contains("| issue=AZJ7m1f0KQ8w3x2sF9aB&transition=falsepositive |"),
        "{}",
        seen[0]
    );
    assert!(seen[0].ends_with("| application/x-www-form-urlencoded"), "{}", seen[0]);
    assert!(seen[1].contains("| issue=AZJ7&assignee=cmartin |"), "{}", seen[1]);
    assert!(
        seen[2].contains("| hotspot=AZJ7m2&status=REVIEWED&resolution=SAFE |"),
        "{}",
        seen[2]
    );
}
