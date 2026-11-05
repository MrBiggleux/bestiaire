//! Tests du connecteur contre un faux serveur Jira local.

use bestiaire_net::{AppIdentity, ClientConfig, RetryPolicy};
use serde_json::{Value, json};

use super::*;
use crate::testing::{Reply, serve, serve_replies};

/// Reprises rapides pour les tests.
pub(crate) const FAST: RetryPolicy = RetryPolicy {
    max_attempts: 3,
    base_delay: std::time::Duration::from_millis(5),
    max_delay: std::time::Duration::from_secs(5),
};

/// Réglages du client des tests : sans proxy du système, réseau local permis (le faux serveur
/// écoute sur 127.0.0.1), reprises rapides.
pub(crate) fn test_client() -> ClientConfig {
    ClientConfig::new(AppIdentity::new("Bestiaire", "1.2.3"))
        .no_proxy()
        .allow_local_network()
        .retry(FAST)
}

fn connector(sites: Value) -> JiraConnector {
    let jira = JiraConnector::new(test_client());
    jira.configure(json!({ "sites": sites })).unwrap();
    jira
}

fn issue_json(key: &str) -> Value {
    json!({
        "key": key,
        "fields": {
            "summary": "Bouton « Payer » inactif",
            "status": { "name": "En cours", "statusCategory": { "key": "indeterminate" } },
            "issuetype": { "name": "Bug" },
            "assignee": { "displayName": "Camille Martin" }
        }
    })
}

#[tokio::test]
async fn cloud_uses_email_and_api_token() {
    let (base, seen) = serve(vec![("/rest/api/2/issue/PAY-42", 200, issue_json("PAY-42"))]).await;
    let jira = connector(json!([{
        "id": "acme", "baseUrl": base, "deployment": "cloud",
        "auth": { "type": "basic", "username": "moi@acme.fr", "token": "jeton" }
    }]));
    let issue = jira.invoke("get_issue", json!({ "key": "pay-42" })).await.unwrap();
    assert_eq!(issue["summary"], "Bouton « Payer » inactif");
    assert_eq!(issue["status"]["category"], "indeterminate");
    assert_eq!(issue["url"], format!("{base}/browse/PAY-42"));
    let request = &seen.lock().unwrap()[0];
    assert!(
        request.starts_with("GET /rest/api/2/issue/PAY-42?fields=summary%2Cstatus"),
        "{request}"
    );
    assert!(request.contains("| Basic bW9pQGFjbWUuZnI6amV0b24= |"), "{request}");
    // User agent de l'application.
    assert!(request.contains("| Bestiaire/1.2.3 |"), "{request}");
}

#[tokio::test]
async fn server_uses_personal_access_token() {
    let (base, seen) = serve(vec![("/jira/rest/api/2/issue/OPS-7", 200, issue_json("OPS-7"))]).await;
    let jira = connector(json!([{
        "id": "interne", "baseUrl": format!("{base}/jira"), "deployment": "server",
        "auth": { "type": "bearer", "token": "pat" }
    }]));
    jira.invoke("get_issue", json!({ "key": "OPS-7" })).await.unwrap();
    assert!(seen.lock().unwrap()[0].contains("| Bearer pat |"));
}

#[tokio::test]
async fn an_address_picks_its_own_site() {
    let (cloud, _) = serve(vec![]).await;
    let (server, seen) = serve(vec![("/jira/rest/api/2/issue/OPS-7", 200, issue_json("OPS-7"))]).await;
    let jira = connector(json!([
        { "id": "cloud", "baseUrl": cloud, "auth": { "type": "none" } },
        { "id": "interne", "baseUrl": format!("{server}/jira"), "deployment": "server", "auth": { "type": "none" } }
    ]));
    let issue = jira
        .invoke(
            "resolve",
            json!({ "reference": format!("{server}/jira/browse/OPS-7?focusedCommentId=1") }),
        )
        .await
        .unwrap();
    assert_eq!(issue["siteId"], "interne");
    assert_eq!(seen.lock().unwrap().len(), 1);

    let unknown = jira
        .invoke(
            "resolve",
            json!({ "reference": "https://autre.atlassian.net/browse/X-1" }),
        )
        .await;
    assert_eq!(unknown.unwrap_err(), err!(SiteNotConfigured, "autre.atlassian.net"));
    let elsewhere = jira
        .invoke("resolve", json!({ "reference": format!("{server}/jira/projects/OPS") }))
        .await;
    assert_eq!(elsewhere.unwrap_err().code, ErrorCode::UnrecognizedUrl);
    let nonsense = jira.invoke("resolve", json!({ "reference": "pas une clé" })).await;
    assert_eq!(nonsense.unwrap_err(), err!(InvalidReference, "pas une clé"));
}

#[tokio::test]
async fn search_uses_the_right_api() {
    let results = json!({ "issues": [issue_json("PAY-1"), issue_json("PAY-2")] });
    let (cloud, cloud_seen) = serve(vec![("/rest/api/3/search/jql", 200, results.clone())]).await;
    let (server, server_seen) = serve(vec![("/rest/api/2/search", 200, results)]).await;
    let jira = connector(json!([
        { "id": "cloud", "baseUrl": cloud, "deployment": "cloud", "auth": { "type": "basic", "username": "a", "token": "b" } },
        { "id": "srv", "baseUrl": server, "deployment": "server", "defaultProject": "pay", "auth": { "type": "none" } }
    ]));

    let found = jira
        .invoke("search", json!({ "query": "paiement \"carte\"" }))
        .await
        .unwrap();
    assert_eq!(found.as_array().unwrap().len(), 2);
    let request = cloud_seen.lock().unwrap()[0].clone();
    assert!(
        request.contains("jql=text+%7E+%22paiement+%5C%22carte%5C%22%22+ORDER+BY+updated+DESC"),
        "{request}"
    );

    jira.invoke("search", json!({ "query": "", "siteId": "srv" }))
        .await
        .unwrap();
    let request = server_seen.lock().unwrap()[0].clone();
    assert!(
        request.starts_with("GET /rest/api/2/search?jql=project+%3D+%22PAY%22+AND+updated+%3E%3D+-30d"),
        "{request}"
    );
}

#[tokio::test]
async fn errors_are_explained() {
    let (base, _) = serve(vec![("/rest/api/2/issue/PAY-1", 401, json!({}))]).await;
    let jira =
        connector(json!([{ "id": "a", "baseUrl": base, "auth": { "type": "basic", "username": "a", "token": "b" } }]));
    let error = jira.invoke("get_issue", json!({ "key": "PAY-1" })).await.unwrap_err();
    assert_eq!(error.code, ErrorCode::TokenRejected, "{error}");
    // Le sujet est le site, le détail le statut.
    assert_eq!(
        error.subject.as_deref(),
        Some(base.trim_start_matches("http://").split(':').next().unwrap())
    );
    assert!(error.detail.as_deref().unwrap().starts_with("401"), "{error}");

    let missing = jira.invoke("get_issue", json!({ "key": "PAY-404" })).await.unwrap_err();
    assert_eq!(missing.code, ErrorCode::IssueNotFound);
    assert_eq!(missing.subject.as_deref(), Some("PAY-404"));
    assert_eq!(missing.detail.as_deref(), Some("404 Issue does not exist"));
    let invalid = jira
        .invoke("get_issue", json!({ "key": "pas-une-clé" }))
        .await
        .unwrap_err();
    assert_eq!(invalid.subject.as_deref(), Some("key"));
    // Une clé inexistante ne fait pas échouer la recherche : simplement aucun résultat.
    assert_eq!(
        jira.invoke("search", json!({ "query": "PAY-404" })).await.unwrap(),
        json!([])
    );

    let none = connector(json!([]));
    let error = none.invoke("get_issue", json!({ "key": "PAY-1" })).await.unwrap_err();
    assert_eq!(error, err!(NoSite, "jira"));
    let unknown = jira.invoke("get_issue", json!({ "key": "PAY-1", "siteId": "x" })).await;
    assert_eq!(unknown.unwrap_err(), err!(UnknownSite, "x"));
}

#[tokio::test]
async fn connection_test_checks_credentials() {
    let (base, seen) = serve(vec![
        (
            "/rest/api/2/serverInfo",
            200,
            json!({ "serverTitle": "Jira Acme", "deploymentType": "Cloud" }),
        ),
        ("/rest/api/2/myself", 200, json!({ "displayName": "Camille Martin" })),
    ])
    .await;
    let jira =
        connector(json!([{ "id": "a", "baseUrl": base, "auth": { "type": "basic", "username": "a", "token": "b" } }]));
    let result = jira.invoke("test", json!({})).await.unwrap();
    assert_eq!(result["user"], "Camille Martin");
    assert_eq!(result["serverTitle"], "Jira Acme");
    assert_eq!(seen.lock().unwrap().len(), 2);
}

#[test]
fn config_is_returned_without_secrets() {
    let jira = connector(
        json!([{ "id": "a", "baseUrl": "acme.atlassian.net", "auth": { "type": "bearer", "token": "très-secret" } }]),
    );
    let config = jira.config().unwrap();
    assert!(!config.to_string().contains("très-secret"));
    assert_eq!(config["sites"][0]["auth"]["hasToken"], true);
}

#[tokio::test]
async fn page_tickets_are_fetched_in_one_request() {
    let results = json!({ "issues": [issue_json("PAY-2"), issue_json("PAY-1")] });
    let (cloud, cloud_seen) = serve(vec![("/rest/api/3/search/jql", 200, results.clone())]).await;
    let (server, server_seen) = serve(vec![("/rest/api/2/search", 200, results)]).await;
    let jira = connector(json!([
        { "id": "cloud", "baseUrl": cloud, "deployment": "cloud", "auth": { "type": "none" } },
        { "id": "srv", "baseUrl": server, "deployment": "server", "auth": { "type": "none" } }
    ]));

    let found = jira
        .invoke(
            "get_issues",
            json!({ "keys": ["pay-1", "PAY-2", "PAY-1", "pas une clé"] }),
        )
        .await
        .unwrap();
    // Dans l'ordre demandé, quel que soit l'ordre de Jira.
    let keys: Vec<_> = found.as_array().unwrap().iter().map(|i| i["key"].clone()).collect();
    assert_eq!(keys, vec![json!("PAY-1"), json!("PAY-2")]);
    let seen = cloud_seen.lock().unwrap().clone();
    assert_eq!(seen.len(), 1);
    assert!(
        seen[0].starts_with("GET /rest/api/3/search/jql?jql=key+in+%28PAY-1%2C+PAY-2%29"),
        "{}",
        seen[0]
    );
    assert!(seen[0].contains("maxResults=2"), "{}", seen[0]);

    jira.invoke("get_issues", json!({ "keys": ["PAY-1"], "siteId": "srv" }))
        .await
        .unwrap();
    let request = server_seen.lock().unwrap()[0].clone();
    assert!(request.starts_with("GET /rest/api/2/search?jql=key+in"), "{request}");
    assert!(request.contains("validateQuery=warn"), "{request}");

    // Aucune clé valide : aucune requête.
    assert_eq!(
        jira.invoke("get_issues", json!({ "keys": [] })).await.unwrap(),
        json!([])
    );
    assert_eq!(cloud_seen.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn missing_keys_are_dropped_and_the_batch_retried() {
    let (base, seen) = serve(vec![
        // Première requête (avec PAY-404) : refusée comme le fait Jira Cloud.
        (
            "/rest/api/3/search/jql?jql=key+in+%28PAY-1%2C+PAY-404%29",
            400,
            json!({ "errorMessages": ["An issue with key 'PAY-404' does not exist for field 'key'."] }),
        ),
        (
            "/rest/api/3/search/jql?jql=key+in+%28PAY-1%29",
            200,
            json!({ "issues": [issue_json("PAY-1")] }),
        ),
    ])
    .await;
    let jira = connector(json!([{ "id": "a", "baseUrl": base, "deployment": "cloud", "auth": { "type": "none" } }]));
    let found = jira
        .invoke("get_issues", json!({ "keys": ["PAY-1", "PAY-404"] }))
        .await
        .unwrap();
    assert_eq!(found.as_array().unwrap().len(), 1);
    assert_eq!(seen.lock().unwrap().len(), 2);

    // Une autre erreur reste une erreur.
    let (base, _) = serve(vec![("/rest/api/3/search/jql", 401, json!({}))]).await;
    let jira = connector(
        json!([{ "id": "a", "baseUrl": base, "deployment": "cloud", "auth": { "type": "basic", "username": "a", "token": "b" } }]),
    );
    let error = jira
        .invoke("get_issues", json!({ "keys": ["PAY-1"] }))
        .await
        .unwrap_err();
    assert_eq!(error.code, ErrorCode::TokenRejected, "{error}");
}

#[tokio::test]
async fn a_cloud_site_declared_as_server_is_searched_the_cloud_way() {
    // Jira Cloud derrière un proxy d'entreprise : site déclaré « Server » pour l'option
    // « réseau local ». L'ancienne recherche y est retirée (410).
    let gone = json!({ "errorMessages": ["The requested API has been removed. Please migrate to the /rest/api/3/search/jql API."] });
    let (base, seen) = serve(vec![
        ("/rest/api/2/search", 410, gone),
        (
            "/rest/api/3/search/jql",
            200,
            json!({ "issues": [issue_json("PAY-1")], "isLast": true }),
        ),
    ])
    .await;
    let jira = connector(json!([{
        "id": "acme", "baseUrl": base, "deployment": "server", "localNetwork": true,
        "auth": { "type": "basic", "username": "moi@acme.fr", "token": "jeton" }
    }]));
    let found = jira.invoke("get_issues", json!({ "keys": ["PAY-1"] })).await.unwrap();
    assert_eq!(found.as_array().unwrap().len(), 1);
    let requests = seen.lock().unwrap().clone();
    assert_eq!(requests.len(), 2, "{requests:?}");
    assert!(requests[0].starts_with("GET /rest/api/2/search?"), "{}", requests[0]);
    assert!(
        requests[1].starts_with("GET /rest/api/3/search/jql?"),
        "{}",
        requests[1]
    );
    // Pas de paramètre de l'auto-hébergé sur l'API de Cloud.
    assert!(
        !requests[1].contains("validateQuery") && !requests[1].contains("startAt"),
        "{}",
        requests[1]
    );

    // Le site est retenu comme Cloud : « mes tickets » partent directement sur la bonne API.
    let mine = jira.invoke("my_issues", json!({})).await.unwrap();
    assert_eq!(mine["issues"].as_array().unwrap().len(), 1);
    let requests = seen.lock().unwrap().clone();
    assert_eq!(requests.len(), 3, "{requests:?}");
    assert!(
        requests[2].starts_with("GET /rest/api/3/search/jql?"),
        "{}",
        requests[2]
    );

    // Même site reconfiguré (jeton remplacé) : retenu ; adresse changée : à redécouvrir.
    jira.configure(json!({ "sites": [{
        "id": "acme", "baseUrl": base, "deployment": "server", "auth": { "type": "bearer", "token": "pat" }
    }]}))
    .unwrap();
    assert_eq!(jira.search_deployment(&jira.site(None).unwrap()), Deployment::Cloud);
    jira.configure(json!({ "sites": [{
        "id": "acme", "baseUrl": format!("{base}/jira"), "deployment": "server", "auth": { "type": "none" }
    }]}))
    .unwrap();
    assert_eq!(jira.search_deployment(&jira.site(None).unwrap()), Deployment::Server);

    // Un vrai serveur auto-hébergé n'est pas concerné : une autre erreur reste une erreur.
    let (server, server_seen) = serve(vec![("/rest/api/2/search", 403, json!({}))]).await;
    let jira =
        connector(json!([{ "id": "srv", "baseUrl": server, "deployment": "server", "auth": { "type": "none" } }]));
    let error = jira
        .invoke("get_issues", json!({ "keys": ["PAY-1"] }))
        .await
        .unwrap_err();
    assert_eq!(error.code, ErrorCode::Forbidden, "{error}");
    assert_eq!(server_seen.lock().unwrap().len(), 1);
}

/// Ticket tel que le renvoie une recherche, avec l'identifiant de son statut.
fn listed(key: &str, status_id: &str) -> Value {
    json!({
        "key": key,
        "fields": {
            "summary": format!("Ticket {key}"),
            "status": { "id": status_id, "name": "Statut", "statusCategory": { "key": "new" } },
            "duedate": "2026-11-03"
        }
    })
}

fn page(from: usize, count: usize) -> Vec<Value> {
    (from..from + count).map(|n| listed(&format!("PAY-{n}"), "1")).collect()
}

#[tokio::test]
async fn cloud_lists_are_paginated_by_token() {
    let (base, seen) = serve(vec![
        (
            "/rest/api/3/search/jql*nextPageToken=p3",
            200,
            json!({ "issues": page(200, 50), "isLast": true }),
        ),
        (
            "/rest/api/3/search/jql*nextPageToken=p2",
            200,
            json!({ "issues": page(100, 100), "nextPageToken": "p3" }),
        ),
        (
            "/rest/api/3/search/jql",
            200,
            json!({ "issues": page(0, 100), "nextPageToken": "p2" }),
        ),
    ])
    .await;
    let jira = connector(json!([{ "id": "a", "baseUrl": base, "deployment": "cloud", "auth": { "type": "none" } }]));
    let list = jira
        .invoke("query", json!({ "jql": "project = PAY ORDER BY rank" }))
        .await
        .unwrap();
    assert_eq!(list["issues"].as_array().unwrap().len(), 250);
    assert_eq!(list["truncated"], false);
    assert_eq!(list["issues"][0]["dueDate"], "2026-11-03");
    let requests = seen.lock().unwrap().clone();
    assert_eq!(requests.len(), 3);
    assert!(requests[0].contains("maxResults=100"), "{}", requests[0]);
    assert!(requests[0].contains("fields=summary%2Cstatus"), "{}", requests[0]);

    // Plafond atteint : la dernière page est réduite et la liste marquée tronquée.
    seen.lock().unwrap().clear();
    let list = jira
        .invoke("query", json!({ "jql": "project = PAY", "limit": 150 }))
        .await
        .unwrap();
    assert_eq!(list["issues"].as_array().unwrap().len(), 150);
    assert_eq!(list["truncated"], true);
    assert!(seen.lock().unwrap()[1].contains("maxResults=50"));
}

#[tokio::test]
async fn server_lists_are_paginated_by_offset_and_filters_become_jql() {
    let (base, seen) = serve(vec![
        (
            "/rest/api/2/search*startAt=100",
            200,
            json!({ "issues": page(100, 20), "total": 120 }),
        ),
        (
            "/rest/api/2/search",
            200,
            json!({ "issues": page(0, 100), "total": 120 }),
        ),
    ])
    .await;
    let jira = connector(json!([{ "id": "s", "baseUrl": base, "deployment": "server", "auth": { "type": "none" } }]));
    let list = jira.invoke("query", json!({ "filterId": "10042" })).await.unwrap();
    assert_eq!(list["issues"].as_array().unwrap().len(), 120);
    let requests = seen.lock().unwrap().clone();
    assert_eq!(requests.len(), 2);
    assert!(
        requests[0].starts_with("GET /rest/api/2/search?jql=filter+%3D+10042"),
        "{}",
        requests[0]
    );

    let invalid = jira.invoke("query", json!({ "filterId": "1 OR x" })).await.unwrap_err();
    assert_eq!(invalid, Error::invalid_input("filterId").detail("1 OR x"));
    let empty = jira.invoke("query", json!({ "jql": "  " })).await.unwrap_err();
    assert_eq!(empty, Error::invalid_input("jql"));
}

#[tokio::test]
async fn favourite_and_saved_filters_are_merged() {
    let (base, _) = serve(vec![
        (
            "/rest/api/3/filter/favourite",
            200,
            json!([{ "id": "10", "name": "Mes bugs", "jql": "type = Bug", "owner": { "displayName": "Moi" } }]),
        ),
        (
            "/rest/api/3/filter/search",
            200,
            json!({ "values": [
                { "id": 10, "name": "Mes bugs", "favourite": true },
                { "id": 11, "name": "Sprint", "jql": "sprint in openSprints()", "favourite": false }
            ] }),
        ),
    ])
    .await;
    let jira = connector(
        json!([{ "id": "a", "baseUrl": base, "deployment": "cloud", "auth": { "type": "basic", "username": "a", "token": "b" } }]),
    );
    let filters = jira.invoke("filters", json!({})).await.unwrap();
    assert_eq!(
        filters,
        json!([
            { "id": "10", "name": "Mes bugs", "jql": "type = Bug", "favourite": true, "owner": "Moi" },
            { "id": "11", "name": "Sprint", "jql": "sprint in openSprints()", "favourite": false, "owner": null }
        ])
    );
}

fn board_config() -> Value {
    json!({ "columnConfig": { "columns": [
        { "name": "À faire", "statuses": [{ "id": "1" }] },
        { "name": "En cours", "statuses": [{ "id": "3" }, { "id": "4" }] },
        { "name": "Terminé", "statuses": [{ "id": "5" }] }
    ] } })
}

#[tokio::test]
async fn scrum_boards_show_the_active_sprint_in_jira_columns() {
    let (base, seen) = serve(vec![
        (
            "/rest/agile/1.0/board?",
            200,
            json!({ "values": [{ "id": 7, "name": "Équipe Paiement", "type": "scrum", "location": { "projectKey": "PAY" } }] }),
        ),
        ("/rest/agile/1.0/board/7/configuration", 200, board_config()),
        (
            "/rest/agile/1.0/board/7/sprint/42/issue",
            200,
            json!({ "total": 4, "issues": [listed("PAY-1", "4"), listed("PAY-2", "1"), listed("PAY-3", "9"), listed("PAY-4", "3")] }),
        ),
        (
            "/rest/agile/1.0/board/7/sprint",
            200,
            json!({ "values": [{ "id": 42, "name": "Sprint 42", "endDate": "2026-11-06T17:00:00.000Z" }] }),
        ),
        (
            "/rest/agile/1.0/board/7",
            200,
            json!({ "id": 7, "name": "Équipe Paiement", "type": "scrum" }),
        ),
    ])
    .await;
    let jira = connector(json!([{ "id": "a", "baseUrl": base, "auth": { "type": "none" } }]));

    let boards = jira.invoke("boards", json!({ "project": "PAY" })).await.unwrap();
    assert_eq!(boards[0]["kind"], "scrum");
    assert_eq!(boards[0]["project"], "PAY");
    assert!(seen.lock().unwrap()[0].contains("projectKeyOrId=PAY"));

    let board = jira.invoke("board", json!({ "boardId": 7 })).await.unwrap();
    assert_eq!(board["sprint"]["name"], "Sprint 42");
    let columns: Vec<_> = board["columns"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| {
            let keys: Vec<_> = c["issues"]
                .as_array()
                .unwrap()
                .iter()
                .map(|i| i["key"].clone())
                .collect();
            (c["name"].clone(), keys)
        })
        .collect();
    // Ordre des colonnes et des tickets de Jira ; un statut sans colonne n'est pas affiché.
    assert_eq!(
        columns,
        vec![
            (json!("À faire"), vec![json!("PAY-2")]),
            (json!("En cours"), vec![json!("PAY-1"), json!("PAY-4")]),
            (json!("Terminé"), vec![]),
        ]
    );
}

#[tokio::test]
async fn kanban_boards_are_loaded_in_batches() {
    let (base, seen) = serve(vec![
        ("/rest/agile/1.0/board/3/configuration", 200, board_config()),
        (
            "/rest/agile/1.0/board/3/issue?startAt=50",
            200,
            json!({ "total": 60, "issues": page(50, 10) }),
        ),
        (
            "/rest/agile/1.0/board/3/issue",
            200,
            json!({ "total": 60, "issues": page(0, 50) }),
        ),
        (
            "/rest/agile/1.0/board/3",
            200,
            json!({ "id": 3, "name": "Support", "type": "kanban" }),
        ),
    ])
    .await;
    let jira = connector(json!([{ "id": "a", "baseUrl": base, "auth": { "type": "none" } }]));
    let board = jira.invoke("board", json!({ "boardId": 3 })).await.unwrap();
    assert_eq!(board["sprint"], Value::Null);
    assert_eq!(board["columns"][0]["issues"].as_array().unwrap().len(), 60);
    let requests = seen.lock().unwrap().clone();
    // Tableau, configuration, puis deux lots de tickets : jamais une requête par ticket.
    assert_eq!(requests.len(), 4, "{requests:?}");
    assert!(requests[2].contains("jql=statusCategory"), "{}", requests[2]);
}

#[tokio::test]
async fn only_tickets_that_mention_me_are_kept() {
    let mention = json!({ "type": "doc", "content": [{ "type": "mention", "attrs": { "id": "acc-1" } }] });
    let (base, seen) = serve(vec![
        (
            "/rest/api/2/myself",
            200,
            json!({ "accountId": "acc-1", "displayName": "Camille Martin" }),
        ),
        (
            "/rest/api/3/search/jql",
            200,
            json!({ "issues": [
                { "key": "PAY-1", "fields": { "summary": "Mentionné", "status": { "name": "En cours", "statusCategory": { "key": "indeterminate" } },
                  "comment": { "comments": [{ "body": mention }] } } },
                { "key": "PAY-2", "fields": { "summary": "Seulement observé", "status": { "name": "En cours", "statusCategory": { "key": "indeterminate" } },
                  "comment": { "comments": [] } } }
            ] }),
        ),
    ])
    .await;
    let jira = connector(
        json!([{ "id": "a", "baseUrl": base, "deployment": "cloud", "auth": { "type": "basic", "username": "a", "token": "b" } }]),
    );
    for _ in 0..2 {
        let found = jira.invoke("mentions", json!({})).await.unwrap();
        assert_eq!(found.as_array().unwrap().len(), 1);
        assert_eq!(found[0]["key"], "PAY-1");
    }
    let requests = seen.lock().unwrap().clone();
    // L'identité n'est lue qu'une fois ; ensuite, une requête par interrogation.
    assert_eq!(
        requests
            .iter()
            .filter(|r| r.starts_with("GET /rest/api/2/myself"))
            .count(),
        1
    );
    assert_eq!(requests.len(), 3);
    assert!(
        requests[1].contains("statusCategory+%3D+%22In+Progress%22"),
        "{}",
        requests[1]
    );
    assert!(requests[1].contains("comment"), "{}", requests[1]);

    let anonymous = connector(json!([{ "id": "a", "baseUrl": base, "auth": { "type": "none" } }]));
    assert_eq!(
        anonymous.invoke("mentions", json!({})).await.unwrap_err(),
        err!(AccountRequired, "jira")
    );
}

#[tokio::test]
async fn rate_limits_are_retried_after_the_announced_delay() {
    let (base, seen) = serve_replies(vec![(
        "/rest/api/3/search/jql",
        vec![
            Reply::json(429, r#"{"errorMessages":["Rate limit exceeded"]}"#).header("Retry-After", "1"),
            Reply::json(200, json!({ "issues": [issue_json("PAY-1")] })),
        ],
    )])
    .await;
    let jira = connector(json!([{ "id": "a", "baseUrl": base, "deployment": "cloud", "auth": { "type": "none" } }]));
    let start = std::time::Instant::now();
    let found = jira.invoke("get_issues", json!({ "keys": ["PAY-1"] })).await.unwrap();
    assert_eq!(found.as_array().unwrap().len(), 1);
    assert!(
        start.elapsed() >= std::time::Duration::from_secs(1),
        "{:?}",
        start.elapsed()
    );
    assert_eq!(seen.lock().unwrap().len(), 2);
}

#[tokio::test]
async fn a_long_retry_after_is_reported_at_once() {
    let (base, seen) = serve_replies(vec![(
        "/rest/api/2/issue/PAY-1",
        vec![Reply::json(429, r#"{"errorMessages":["Rate limit exceeded"]}"#).header("Retry-After", "3600")],
    )])
    .await;
    let jira = connector(json!([{ "id": "a", "name": "Acme", "baseUrl": base, "auth": { "type": "none" } }]));
    let error = jira.invoke("get_issue", json!({ "key": "PAY-1" })).await.unwrap_err();
    assert_eq!(error.code, ErrorCode::RateLimited);
    assert_eq!(error.subject.as_deref(), Some("Acme"));
    assert_eq!(
        error.detail.as_deref(),
        Some("429 Rate limit exceeded (retry-after: 3600)")
    );
    assert_eq!(seen.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn my_open_issues_use_the_search_api_of_each_deployment() {
    let results = json!({ "issues": [issue_json("PAY-3")], "total": 1 });
    let (cloud, cloud_seen) = serve(vec![("/rest/api/3/search/jql", 200, results.clone())]).await;
    let (server, server_seen) = serve(vec![("/rest/api/2/search", 200, results)]).await;
    let jira = connector(json!([
        { "id": "cloud", "baseUrl": cloud, "deployment": "cloud", "auth": { "type": "basic", "username": "a", "token": "b" } },
        { "id": "dc", "baseUrl": server, "deployment": "server", "auth": { "type": "bearer", "token": "pat" } },
        { "id": "public", "baseUrl": server, "deployment": "server", "auth": { "type": "none" } }
    ]));
    let mine = jira.invoke("my_issues", json!({})).await.unwrap();
    assert_eq!(mine["issues"][0]["key"], "PAY-3");
    assert_eq!(mine["issues"][0]["status"]["category"], "indeterminate");
    let request = cloud_seen.lock().unwrap()[0].clone();
    assert!(
        request.starts_with(
            "GET /rest/api/3/search/jql?jql=assignee+%3D+currentUser%28%29+AND+statusCategory+%21%3D+Done"
        ),
        "{request}"
    );
    assert!(request.contains("maxResults=50"), "{request}");

    jira.invoke("my_issues", json!({ "siteId": "dc", "limit": 10 }))
        .await
        .unwrap();
    let request = server_seen.lock().unwrap()[0].clone();
    assert!(request.starts_with("GET /rest/api/2/search?jql=assignee"), "{request}");
    assert!(
        request.contains("startAt=0") && request.contains("maxResults=10"),
        "{request}"
    );

    // Lecture anonyme : aucun compte, aucune requête.
    let none = jira.invoke("my_issues", json!({ "siteId": "public" })).await.unwrap();
    assert_eq!(none, json!({ "issues": [], "truncated": false }));
    assert_eq!(server_seen.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn a_local_server_must_be_declared() {
    let (base, seen) = serve(vec![("/rest/api/2/issue/OPS-7", 200, issue_json("OPS-7"))]).await;
    // Client de l'application : internet public seulement.
    let client = ClientConfig::new(AppIdentity::new("Bestiaire", "1.2.3"))
        .no_proxy()
        .retry(FAST);
    let jira = JiraConnector::new(client);
    jira.configure(json!({ "sites": [
        { "id": "dc", "name": "Interne", "baseUrl": base, "deployment": "server", "auth": { "type": "none" } },
        { "id": "declared", "baseUrl": base, "deployment": "server", "localNetwork": true, "auth": { "type": "none" } }
    ] }))
    .unwrap();
    let error = jira
        .invoke("get_issue", json!({ "key": "OPS-7", "siteId": "dc" }))
        .await
        .unwrap_err();
    assert_eq!(error.code, ErrorCode::Blocked);
    assert_eq!(error.subject.as_deref(), Some("Interne"));
    // Adresse refusée et sa catégorie, gardées pour l'interface (docs/KIT.md).
    assert_eq!(error.detail.as_deref(), Some("127.0.0.1 loopback"));
    assert!(seen.lock().unwrap().is_empty(), "aucune requête ne doit partir");

    // Déclaré sur le réseau local par l'utilisateur : joint.
    let issue = jira
        .invoke("get_issue", json!({ "key": "OPS-7", "siteId": "declared" }))
        .await
        .unwrap();
    assert_eq!(issue["key"], "OPS-7");
    assert_eq!(jira.config().unwrap()["sites"][1]["localNetwork"], true);
}
