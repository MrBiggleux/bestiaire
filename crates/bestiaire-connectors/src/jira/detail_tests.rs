//! Détail d'un ticket et écritures, contre un faux serveur Jira local. Réponses enregistrées
//! d'après celles de Jira Cloud (API v3) et Server / Data Center 9 (API v2), avec des données
//! fictives : `fixtures/jira/`.

use serde_json::{Value, json};

use super::tests::test_client;
use super::*;
use crate::testing::{Reply, serve_replies};

const CLOUD_ISSUE: &str = include_str!("../../fixtures/jira/cloud/issue-detail.json");
const CLOUD_COMMENTS: &str = include_str!("../../fixtures/jira/cloud/comments.json");
const CLOUD_COMMENT: &str = include_str!("../../fixtures/jira/cloud/comment-created.json");
const CLOUD_USERS: &str = include_str!("../../fixtures/jira/cloud/assignable.json");
const CLOUD_REFUSED: &str = include_str!("../../fixtures/jira/cloud/transition-refused.json");
const SERVER_ISSUE: &str = include_str!("../../fixtures/jira/server/issue-detail.json");
const SERVER_COMMENTS: &str = include_str!("../../fixtures/jira/server/comments.json");
const SERVER_COMMENT: &str = include_str!("../../fixtures/jira/server/comment-created.json");
const SERVER_USERS: &str = include_str!("../../fixtures/jira/server/assignable.json");

fn cloud(base: &str) -> JiraConnector {
    let jira = JiraConnector::new(test_client());
    jira.configure(json!({ "sites": [{
        "id": "acme", "name": "Acme", "baseUrl": base, "deployment": "cloud",
        "auth": { "type": "basic", "username": "camille@acme.test", "token": "jeton" }
    }] }))
    .unwrap();
    jira
}

fn server(base: &str) -> JiraConnector {
    let jira = JiraConnector::new(test_client());
    jira.configure(json!({ "sites": [{
        "id": "interne", "name": "Interne", "baseUrl": format!("{base}/jira"), "deployment": "server",
        "auth": { "type": "bearer", "token": "pat" }
    }] }))
    .unwrap();
    jira
}

fn requests(seen: &crate::testing::Seen) -> Vec<String> {
    seen.lock().unwrap().clone()
}

#[tokio::test]
async fn cloud_detail_reads_adf_comments_and_transitions_in_two_requests() {
    let (base, seen) = serve_replies(vec![
        (
            "GET /rest/api/3/issue/SHOP-142/comment",
            vec![Reply::json(200, CLOUD_COMMENTS)],
        ),
        ("GET /rest/api/3/issue/SHOP-142", vec![Reply::json(200, CLOUD_ISSUE)]),
    ])
    .await;
    let jira = cloud(&base);
    let detail = jira
        .invoke("issue_detail", json!({ "key": "shop-142", "commentsLimit": 2 }))
        .await
        .unwrap();
    assert_eq!(detail["issue"]["key"], "SHOP-142");
    assert_eq!(detail["issue"]["assignee"]["name"], "Camille Martin");
    // Aperçu sans balisage, tiré de l'ADF.
    assert!(
        detail["issue"]["description"]
            .as_str()
            .unwrap()
            .starts_with("Sur /api/orders?page=2, la troisième page"),
        "{}",
        detail["issue"]["description"]
    );
    assert_eq!(
        detail["description"],
        "Sur `/api/orders?page=2`, la **troisième** page est renvoyée. Signalé par @Léa Dubois.\n\n\
         ### Reproduire\n\n1. Créer 45 commandes\n2. Demander la page 2 (20 par page)\n\n\
         ```csharp\nvar skip = page * size; // devrait être (page - 1) * size\n```\n\n\
         > [!NOTE]\n> Voir aussi <https://github.com/contoso/shop/pull/318>\n\n`{media}`"
    );
    let comments = &detail["comments"];
    assert_eq!(comments["total"], 3);
    assert_eq!(comments["nextStartAt"], 2);
    assert_eq!(
        comments["comments"][0]["body"],
        "Reproduit en recette, `OrderQuery.Skip` est faux."
    );
    assert_eq!(comments["comments"][0]["author"]["name"], "Camille Martin");
    assert_eq!(
        comments["comments"][0]["url"],
        format!("{base}/browse/SHOP-142?focusedCommentId=10811")
    );
    assert_eq!(comments["comments"][1]["body"], "- [x] test unitaire\n- [ ] correctif");
    // La transition indisponible est retirée ; seuls les champs obligatoires sans valeur par
    // défaut sont signalés.
    let transitions = detail["transitions"].as_array().unwrap();
    assert_eq!(transitions.len(), 2);
    assert_eq!(
        transitions[0]["to"],
        json!({ "name": "En cours", "category": "indeterminate" })
    );
    assert_eq!(transitions[0]["requiredFields"], json!([]));
    assert_eq!(transitions[1]["hasScreen"], true);
    assert_eq!(
        transitions[1]["requiredFields"],
        json!([{ "id": "resolution", "name": "Résolution", "kind": "resolution" }])
    );

    let log = requests(&seen);
    assert_eq!(log.len(), 2, "{log:?}");
    let issue = log.iter().find(|r| r.contains("/SHOP-142?")).unwrap();
    assert!(issue.contains("expand=transitions%2Ctransitions.fields"), "{issue}");
    let page = log.iter().find(|r| r.contains("/comment?")).unwrap();
    assert!(page.contains("startAt=0&maxResults=2&orderBy=created"), "{page}");

    // Page suivante, les plus récents d'abord.
    jira.invoke(
        "comments",
        json!({ "key": "SHOP-142", "startAt": 2, "limit": 500, "newestFirst": true }),
    )
    .await
    .unwrap();
    let last = requests(&seen).pop().unwrap();
    assert!(last.contains("startAt=2&maxResults=100&orderBy=-created"), "{last}");
}

#[tokio::test]
async fn server_detail_reads_wiki_markup() {
    let (base, seen) = serve_replies(vec![
        (
            "GET /jira/rest/api/2/issue/OPS-7/comment",
            vec![Reply::json(200, SERVER_COMMENTS)],
        ),
        ("GET /jira/rest/api/2/issue/OPS-7", vec![Reply::json(200, SERVER_ISSUE)]),
    ])
    .await;
    let detail = server(&base)
        .invoke("issue_detail", json!({ "key": "OPS-7" }))
        .await
        .unwrap();
    assert_eq!(
        detail["description"],
        "### Contexte\n\n\
         Le disque de **web-02** est plein à 95 %, voir [la supervision](https://grafana.acme.test/d/disk).\n\n\
         1. Arrêter le service `nginx`\n2. Purger `/var/log/app/*.gz` de plus de *30 jours*\n3. Redémarrer\n\n\
         ```bash\nfind /var/log/app -name '*.gz' -mtime +30 -delete\n```\n\n\
         > [!NOTE]\n> **Attention**\n>\n> Prévenir @max avant.\n\n\
         | Serveur | Disque |\n| --- | --- |\n| web-02 | 95 % |\n| web-03 | 41 % |"
    );
    assert_eq!(
        detail["comments"]["comments"][0]["body"],
        "OK pour ce soir, **après 20 h**.\\\nVoir `runbook-42`."
    );
    assert_eq!(detail["comments"]["nextStartAt"], Value::Null);
    assert_eq!(
        detail["transitions"][1]["requiredFields"],
        json!([
            { "id": "fixVersions", "name": "Version(s) corrigée(s)", "kind": "array" },
            { "id": "resolution", "name": "Résolution", "kind": "resolution" }
        ])
    );
    let seen = requests(&seen);
    assert!(
        seen.iter()
            .all(|r| r.contains("/rest/api/2/") && r.contains("| Bearer pat |")),
        "{seen:?}"
    );
}

#[tokio::test]
async fn comments_are_written_in_adf_on_cloud_and_wiki_on_server() {
    let (base, seen) = serve_replies(vec![(
        "POST /rest/api/3/issue/SHOP-142/comment",
        vec![Reply::json(201, CLOUD_COMMENT)],
    )])
    .await;
    let comment = cloud(&base)
        .invoke(
            "comment",
            json!({ "key": "SHOP-142", "body": "Corrigé dans [la PR](https://github.com/contoso/shop/pull/320)." }),
        )
        .await
        .unwrap();
    assert_eq!(comment["id"], "10902");
    assert_eq!(
        comment["body"],
        "Corrigé dans [la PR](https://github.com/contoso/shop/pull/320)."
    );
    let request = requests(&seen).pop().unwrap();
    // Corps envoyé, comparé en JSON (l'ordre des clés dépend des fonctions de serde_json).
    let sent: Value = serde_json::from_str(request.split(" | ").nth(2).unwrap()).unwrap();
    assert_eq!(
        sent,
        json!({ "body": { "type": "doc", "version": 1, "content": [{ "type": "paragraph", "content": [
            { "type": "text", "text": "Corrigé dans " },
            { "type": "text", "text": "la PR", "marks": [{ "type": "link", "attrs": { "href": "https://github.com/contoso/shop/pull/320" } }] },
            { "type": "text", "text": "." }
        ] }] } })
    );
    assert!(request.ends_with("| no-check"), "{request}");

    let (base, seen) = serve_replies(vec![(
        "POST /jira/rest/api/2/issue/OPS-7/comment",
        vec![Reply::json(201, SERVER_COMMENT)],
    )])
    .await;
    let jira = server(&base);
    let comment = jira
        .invoke(
            "comment",
            json!({ "key": "OPS-7", "body": "Fait, **2,3 Go** libérés." }),
        )
        .await
        .unwrap();
    assert_eq!(comment["body"], "Fait, **2,3 Go** libérés.");
    assert_eq!(comment["author"]["name"], "Léa Dubois");
    assert!(
        requests(&seen)[0].contains(r#"| {"body":"Fait, *2,3 Go* libérés."} |"#),
        "{:?}",
        requests(&seen)
    );
    let empty = jira.invoke("comment", json!({ "key": "OPS-7", "body": "  " })).await;
    assert_eq!(empty.unwrap_err(), Error::invalid_input("body"));
}

#[tokio::test]
async fn a_post_is_never_sent_twice() {
    let (base, seen) = serve_replies(vec![(
        "POST /rest/api/3/issue/SHOP-142/comment",
        vec![Reply::json(503, "{}").header("Retry-After", "0")],
    )])
    .await;
    let error = cloud(&base)
        .invoke("comment", json!({ "key": "SHOP-142", "body": "Bonjour" }))
        .await
        .unwrap_err();
    assert!(error.detail.as_deref().unwrap().starts_with("503"), "{error}");
    assert_eq!(requests(&seen).len(), 1);
}

#[tokio::test]
async fn transitions_report_required_fields_without_filling_them() {
    let (base, seen) = serve_replies(vec![
        (
            "POST /rest/api/3/issue/SHOP-142/transitions",
            vec![
                Reply::json(204, ""),
                Reply::json(400, CLOUD_REFUSED),
                Reply::json(
                    400,
                    r#"{"errorMessages":["La transition « 99 » n'est pas valide pour ce ticket."],"errors":{}}"#,
                ),
            ],
        ),
        (
            "GET /rest/api/3/issue/SHOP-142/transitions",
            vec![Reply::json(200, CLOUD_ISSUE)],
        ),
    ])
    .await;
    let jira = cloud(&base);
    let listed = jira.invoke("transitions", json!({ "key": "SHOP-142" })).await.unwrap();
    assert_eq!(listed.as_array().unwrap().len(), 2);

    assert_eq!(
        jira.invoke("transition", json!({ "key": "SHOP-142", "transitionId": "21" }))
            .await
            .unwrap(),
        Value::Null
    );
    let sent = requests(&seen).pop().unwrap();
    assert!(sent.contains(r#"| {"transition":{"id":"21"}} |"#), "{sent}");

    // Champs obligatoires : signalés, rien n'est rempli ni renvoyé.
    let error = jira
        .invoke("transition", json!({ "key": "SHOP-142", "transitionId": 31 }))
        .await
        .unwrap_err();
    assert_eq!(error, Error::invalid_input("fields").detail("resolution"));
    let error = jira
        .invoke("transition", json!({ "key": "SHOP-142", "transitionId": "99" }))
        .await
        .unwrap_err();
    assert_eq!(error, Error::invalid_input("transitionId").detail("99"));
    let posts = requests(&seen).iter().filter(|r| r.starts_with("POST")).count();
    assert_eq!(posts, 3);

    let invalid = jira
        .invoke("transition", json!({ "key": "SHOP-142", "transitionId": "x" }))
        .await;
    assert_eq!(invalid.unwrap_err(), Error::invalid_input("transitionId").detail("x"));
}

#[tokio::test]
async fn assignable_users_and_assignment() {
    let (base, seen) = serve_replies(vec![
        (
            "GET /rest/api/3/user/assignable/search",
            vec![Reply::json(200, CLOUD_USERS)],
        ),
        ("PUT /rest/api/3/issue/SHOP-142/assignee", vec![Reply::json(204, "")]),
    ])
    .await;
    let jira = cloud(&base);
    let users = jira
        .invoke("assignable_users", json!({ "key": "SHOP-142", "query": "cam" }))
        .await
        .unwrap();
    // Le compte désactivé est retiré.
    assert_eq!(
        users,
        json!([{
            "accountId": "712020:5b10a2844c20165700ede21g",
            "name": "Camille Martin",
            "avatarUrl": "https://avatar-management.example/avatars/camille/48.png"
        }])
    );
    assert!(
        requests(&seen)[0].contains("issueKey=SHOP-142&maxResults=20&query=cam"),
        "{:?}",
        requests(&seen)
    );
    jira.invoke(
        "assign",
        json!({ "key": "SHOP-142", "accountId": "712020:5b10a2844c20165700ede21g" }),
    )
    .await
    .unwrap();
    assert!(
        requests(&seen)[1].contains(r#"| {"accountId":"712020:5b10a2844c20165700ede21g"} |"#),
        "{:?}",
        requests(&seen)
    );
    let missing = jira.invoke("assign", json!({ "key": "SHOP-142" })).await;
    assert_eq!(missing.unwrap_err(), Error::invalid_input("accountId"));

    let (base, seen) = serve_replies(vec![
        (
            "GET /jira/rest/api/2/user/assignable/search",
            vec![Reply::json(200, SERVER_USERS)],
        ),
        ("PUT /jira/rest/api/2/issue/OPS-7/assignee", vec![Reply::json(204, "")]),
    ])
    .await;
    let jira = server(&base);
    let users = jira
        .invoke("assignable_users", json!({ "key": "OPS-7", "query": "lé" }))
        .await
        .unwrap();
    assert_eq!(users[0]["accountId"], "lea");
    assert!(requests(&seen)[0].contains("username=l%C3%A9"), "{:?}", requests(&seen));
    // Retirer l'assignation : `null`, demandé explicitement.
    jira.invoke("assign", json!({ "key": "OPS-7", "accountId": null }))
        .await
        .unwrap();
    assert!(
        requests(&seen)[1].contains(r#"| {"name":null} |"#),
        "{:?}",
        requests(&seen)
    );
}

#[tokio::test]
async fn writes_need_an_account_and_report_missing_issues() {
    let jira = JiraConnector::new(test_client());
    jira.configure(
        json!({ "sites": [{ "id": "public", "baseUrl": "https://issues.example.org", "auth": { "type": "none" } }] }),
    )
    .unwrap();
    for (action, input) in [
        ("transitions", json!({ "key": "A-1" })),
        ("transition", json!({ "key": "A-1", "transitionId": "1" })),
        ("comment", json!({ "key": "A-1", "body": "x" })),
        ("assignable_users", json!({ "key": "A-1" })),
        ("assign", json!({ "key": "A-1", "accountId": null })),
    ] {
        let error = jira.invoke(action, input).await.unwrap_err();
        assert_eq!(error, err!(AccountRequired, "jira"), "{action}");
    }

    let (base, _) = serve_replies(vec![]).await;
    let jira = cloud(&base);
    let error = jira
        .invoke("issue_detail", json!({ "key": "SHOP-404" }))
        .await
        .unwrap_err();
    assert_eq!(error.code, ErrorCode::IssueNotFound);
    assert_eq!(error.subject.as_deref(), Some("SHOP-404"));
    let error = jira
        .invoke("comment", json!({ "key": "SHOP-404", "body": "x" }))
        .await
        .unwrap_err();
    assert_eq!(error, err!(IssueNotFound, "SHOP-404"));
}
