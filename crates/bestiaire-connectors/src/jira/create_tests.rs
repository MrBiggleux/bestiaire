//! Projets, création d'un ticket, temps passé et relations du détail, contre un faux serveur
//! Jira local (données fictives).

use serde_json::{Value, json};

use super::tests::test_client;
use super::*;
use crate::testing::{Reply, Seen, serve, serve_replies};

fn site(base: &str, deployment: &str) -> JiraConnector {
    let jira = JiraConnector::new(test_client());
    jira.configure(json!({ "sites": [{
        "id": "acme", "name": "Acme", "baseUrl": base, "deployment": deployment,
        "auth": { "type": "basic", "username": "camille@acme.test", "token": "jeton" }
    }] }))
    .unwrap();
    jira
}

fn body_of(seen: &Seen, index: usize) -> Value {
    let request = seen.lock().unwrap()[index].clone();
    let body = request.split(" | ").nth(2).unwrap_or_default();
    serde_json::from_str(body).unwrap_or(Value::Null)
}

fn issue(key: &str, summary: &str) -> Value {
    json!({ "key": key, "fields": {
        "summary": summary,
        "status": { "name": "À faire", "statusCategory": { "key": "new" } },
        "issuetype": { "name": "Sous-tâche" }
    } })
}

#[tokio::test]
async fn projects_and_issue_types() {
    let (base, _) = serve(vec![
        (
            "GET /rest/api/2/project/SHOP",
            200,
            json!({ "key": "SHOP", "issueTypes": [
                { "id": "10001", "name": "Tâche", "subtask": false },
                { "id": "10003", "name": "Sous-tâche", "subtask": true },
                { "name": "sans identifiant" }
            ] }),
        ),
        (
            "GET /rest/api/2/project",
            200,
            json!([
                { "id": "10010", "key": "SHOP", "name": "Boutique" },
                { "id": "10000", "key": "PAY", "name": "Paiements" }
            ]),
        ),
    ])
    .await;
    let jira = site(&base, "cloud");
    let projects = jira.invoke("projects", json!({})).await.unwrap();
    assert_eq!(projects[0]["key"], "PAY");
    assert_eq!(projects[1]["name"], "Boutique");
    let types = jira.invoke("issue_types", json!({ "project": "shop" })).await.unwrap();
    assert_eq!(types.as_array().unwrap().len(), 2);
    assert_eq!(
        types[1],
        json!({ "id": "10003", "name": "Sous-tâche", "subtask": true })
    );
    let invalid = jira.invoke("issue_types", json!({ "project": "1x/.." })).await;
    assert_eq!(invalid.unwrap_err().subject.as_deref(), Some("project"));
}

#[tokio::test]
async fn creates_a_subtask_in_adf_on_cloud_then_reads_it() {
    let (base, seen) = serve(vec![
        (
            "POST /rest/api/3/issue",
            201,
            json!({ "id": "10200", "key": "SHOP-150", "self": "x" }),
        ),
        (
            "GET /rest/api/2/issue/SHOP-150",
            200,
            issue("SHOP-150", "Corriger la pagination"),
        ),
    ])
    .await;
    let jira = site(&base, "cloud");
    let created = jira
        .invoke(
            "create_issue",
            json!({
                "project": "shop", "issueTypeId": "10003", "summary": "Corriger la\npagination",
                "description": "Voir **TODO** de `orders.ts`", "parent": "shop-142", "labels": ["baku", "deux mots"]
            }),
        )
        .await
        .unwrap();
    assert_eq!(created["key"], "SHOP-150");
    assert_eq!(created["url"], format!("{base}/browse/SHOP-150"));
    let fields = &body_of(&seen, 0)["fields"];
    assert_eq!(fields["project"], json!({ "key": "SHOP" }));
    assert_eq!(fields["issuetype"], json!({ "id": "10003" }));
    assert_eq!(fields["summary"], "Corriger la pagination");
    assert_eq!(fields["parent"], json!({ "key": "SHOP-142" }));
    assert_eq!(fields["labels"], json!(["baku"]));
    assert_eq!(fields["description"]["type"], "doc");
    assert!(seen.lock().unwrap()[0].ends_with("| no-check"));
}

#[tokio::test]
async fn creation_refused_for_missing_fields_names_them() {
    let (base, _) = serve(vec![(
        "POST /rest/api/2/issue",
        400,
        json!({ "errorMessages": [], "errors": { "components": "Component/s is required." } }),
    )])
    .await;
    let jira = site(&base, "server");
    let error = jira
        .invoke(
            "create_issue",
            json!({ "project": "SHOP", "issueTypeId": 10001, "summary": "Titre", "description": "*a*" }),
        )
        .await
        .unwrap_err();
    assert_eq!(error.code, ErrorCode::InvalidInput);
    assert_eq!(error.subject.as_deref(), Some("fields"));
    assert_eq!(error.detail.as_deref(), Some("components"));
    let empty = jira
        .invoke(
            "create_issue",
            json!({ "project": "SHOP", "issueTypeId": "1", "summary": "  " }),
        )
        .await;
    assert_eq!(empty.unwrap_err().subject.as_deref(), Some("summary"));
}

#[tokio::test]
async fn logs_work_in_jira_format_or_seconds() {
    let (base, seen) = serve_replies(vec![(
        "POST /rest/api/2/issue/SHOP-142/worklog",
        vec![Reply::value(
            201,
            json!({ "id": 10050, "timeSpent": "1h 30m", "timeSpentSeconds": 5400,
                    "started": "2026-11-03T09:30:00.000+0100", "author": { "displayName": "Camille" } }),
        )],
    )])
    .await;
    let jira = site(&base, "server");
    let log = jira
        .invoke(
            "log_work",
            json!({ "key": "SHOP-142", "timeSpent": "1h 30m", "comment": "Revue **faite**", "started": "2026-11-03T09:30:00.000+0100" }),
        )
        .await
        .unwrap();
    assert_eq!(log["id"], "10050");
    assert_eq!(log["timeSpentSeconds"], 5400);
    assert_eq!(log["author"]["name"], "Camille");
    let body = body_of(&seen, 0);
    assert_eq!(body["timeSpent"], "1h 30m");
    assert_eq!(body["comment"], "Revue *faite*");
    assert_eq!(body["started"], "2026-11-03T09:30:00.000+0100");

    jira.invoke("log_work", json!({ "key": "SHOP-142", "timeSpentSeconds": 900 }))
        .await
        .unwrap();
    assert_eq!(body_of(&seen, 1), json!({ "timeSpentSeconds": 900 }));

    for (input, subject) in [
        (json!({ "key": "SHOP-142", "timeSpent": "beaucoup" }), "timeSpent"),
        (json!({ "key": "SHOP-142", "timeSpentSeconds": 5 }), "timeSpentSeconds"),
        (json!({ "key": "SHOP-142" }), "timeSpent"),
        (
            json!({ "key": "SHOP-142", "timeSpent": "1h", "started": "hier" }),
            "started",
        ),
    ] {
        let error = jira.invoke("log_work", input).await.unwrap_err();
        assert_eq!(error.subject.as_deref(), Some(subject));
    }
    assert_eq!(seen.lock().unwrap().len(), 2);
}

#[test]
fn jira_durations() {
    for good in ["1h", "1h 30m", "2d 4h", "1.5h", "1w"] {
        assert!(is_jira_duration(good), "{good}");
    }
    for bad in ["", "h", "1", "1x", "-1h", "1 h", "0m"] {
        assert!(!is_jira_duration(bad), "{bad}");
    }
}

#[tokio::test]
async fn anonymous_sites_cannot_write() {
    let jira = JiraConnector::new(test_client());
    jira.configure(json!({ "sites": [{
        "id": "a", "baseUrl": "https://jira.acme.test", "deployment": "server", "auth": { "type": "none" }
    }] }))
    .unwrap();
    let error = jira
        .invoke("log_work", json!({ "key": "A-1", "timeSpent": "1h" }))
        .await
        .unwrap_err();
    assert_eq!(error.code, ErrorCode::AccountRequired);
}

#[tokio::test]
async fn detail_lists_parent_subtasks_links_and_attachments() {
    let mut detail = issue("SHOP-142", "Pagination");
    detail["fields"]["parent"] = issue("SHOP-100", "Épique commandes");
    detail["fields"]["subtasks"] = json!([issue("SHOP-150", "Corriger"), issue("SHOP-151", "Tester")]);
    detail["fields"]["issuelinks"] = json!([
        { "id": "1", "type": { "name": "Blocks", "inward": "is blocked by", "outward": "blocks" }, "outwardIssue": issue("PAY-7", "Remboursement") },
        { "id": "2", "type": { "name": "Duplicate", "inward": "is duplicated by", "outward": "duplicates" }, "inwardIssue": issue("SHOP-90", "Doublon") },
        { "id": "3", "type": { "name": "Relates" } }
    ]);
    detail["fields"]["attachment"] = json!([
        { "id": "10400", "filename": "trace réseau.har", "size": 2048, "mimeType": "application/json",
          "created": "2026-11-01T10:00:00.000+0000", "author": { "displayName": "Léa" },
          "content": "https://ailleurs.test/fichier" }
    ]);
    let (base, seen) = serve(vec![
        (
            "GET /rest/api/2/issue/SHOP-142/comment",
            200,
            json!({ "comments": [], "total": 0, "startAt": 0 }),
        ),
        ("GET /rest/api/2/issue/SHOP-142", 200, detail),
    ])
    .await;
    let jira = site(&base, "server");
    let detail = jira.invoke("issue_detail", json!({ "key": "SHOP-142" })).await.unwrap();
    assert_eq!(detail["parent"]["key"], "SHOP-100");
    assert_eq!(detail["subtasks"][1]["key"], "SHOP-151");
    assert_eq!(detail["subtasks"][0]["status"]["name"], "À faire");
    let links = detail["links"].as_array().unwrap();
    assert_eq!(links.len(), 2);
    assert_eq!(links[0]["relation"], "blocks");
    assert_eq!(links[0]["issue"]["key"], "PAY-7");
    assert_eq!(links[1]["relation"], "is duplicated by");
    let attachment = &detail["attachments"][0];
    assert_eq!(attachment["size"], 2048);
    assert_eq!(attachment["author"]["name"], "Léa");
    // Adresse construite sur le site, jamais reprise de la réponse.
    assert_eq!(
        attachment["url"],
        format!("{base}/secure/attachment/10400/trace%20r%C3%A9seau.har")
    );
    let request = seen
        .lock()
        .unwrap()
        .iter()
        .find(|r| r.starts_with("GET /rest/api/2/issue/SHOP-142?"))
        .cloned()
        .unwrap();
    assert!(request.contains("subtasks%2Cissuelinks%2Cattachment"), "{request}");
}
