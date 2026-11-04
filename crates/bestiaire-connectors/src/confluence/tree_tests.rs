//! Espaces, arborescence et pages récentes contre un faux serveur Confluence local (données
//! fictives, formes de l'API REST v1 de Cloud et de l'auto-hébergé).

use serde_json::{Value, json};

use super::*;
use crate::ErrorCode;
use crate::jira::tests::test_client;
use crate::testing::serve;

fn connector(base: &str, deployment: &str, auth: Value) -> ConfluenceConnector {
    let confluence = ConfluenceConnector::new(test_client());
    confluence
        .configure(json!({ "sites": [{
            "id": "acme", "name": "Acme", "baseUrl": base, "deployment": deployment, "auth": auth
        }] }))
        .unwrap();
    confluence
}

fn basic() -> Value {
    json!({ "type": "basic", "username": "moi@acme.fr", "token": "jeton" })
}

fn page(id: &str, title: &str, children: u64) -> Value {
    json!({
        "id": id, "type": "page", "title": title,
        "space": { "key": "ENG", "name": "Ingénierie" },
        "version": { "by": { "displayName": "Camille" }, "when": "2026-10-28T16:30:00.000Z", "number": 2 },
        "children": { "page": { "results": [], "size": children } },
        "_links": { "webui": format!("/spaces/ENG/pages/{id}") }
    })
}

#[tokio::test]
async fn spaces_are_sorted_by_name_with_their_address() {
    let (base, seen) = serve(vec![(
        "GET /wiki/rest/api/space",
        200,
        json!({ "results": [
            { "key": "OPS", "name": "exploitation", "type": "global", "_links": { "webui": "/spaces/OPS" } },
            { "key": "~camille", "name": "Camille", "type": "personal" },
            { "name": "sans clé" }
        ] }),
    )])
    .await;
    let confluence = connector(&base, "cloud", basic());
    let spaces = confluence.invoke("spaces", json!({})).await.unwrap();
    assert_eq!(spaces[0]["key"], "~camille");
    assert_eq!(spaces[0]["url"], format!("{base}/wiki/display/~camille"));
    assert_eq!(spaces[1]["url"], format!("{base}/wiki/spaces/OPS"));
    assert_eq!(spaces[1]["kind"], "global");
    assert_eq!(spaces.as_array().unwrap().len(), 2);
    assert!(seen.lock().unwrap()[0].contains("limit=200"));
}

#[tokio::test]
async fn tree_reads_root_pages_then_children_one_level_at_a_time() {
    let (base, seen) = serve(vec![
        (
            "GET /rest/api/space/ENG/content/page",
            200,
            json!({ "results": [page("1", "Accueil", 2), page("5", "Archives", 0)], "size": 2,
                    "_links": { "next": "/rest/api/space/ENG/content/page?start=200" } }),
        ),
        (
            "GET /rest/api/content/1/child/page",
            200,
            json!({ "results": [page("2", "Architecture", 0), { "id": "3", "type": "attachment" }], "size": 1 }),
        ),
    ])
    .await;
    let confluence = connector(&base, "server", json!({ "type": "bearer", "token": "pat" }));
    let root = confluence.invoke("page_tree", json!({ "space": "ENG" })).await.unwrap();
    assert_eq!(root["pages"][0]["title"], "Accueil");
    assert_eq!(root["pages"][0]["hasChildren"], true);
    assert_eq!(root["pages"][1]["hasChildren"], false);
    assert_eq!(root["pages"][0]["space"]["key"], "ENG");
    assert_eq!(root["truncated"], true);
    assert!(seen.lock().unwrap()[0].contains("depth=root"));

    let children = confluence
        .invoke("page_tree", json!({ "parentId": 1, "space": "ENG" }))
        .await
        .unwrap();
    assert_eq!(children["pages"].as_array().unwrap().len(), 1);
    assert_eq!(children["pages"][0]["url"], format!("{base}/spaces/ENG/pages/2"));
    assert_eq!(children["truncated"], false);

    for input in [json!({}), json!({ "space": "a/b" }), json!({ "parentId": "x" })] {
        let error = confluence.invoke("page_tree", input).await.unwrap_err();
        assert_eq!(error.code, ErrorCode::InvalidInput);
    }
    let missing = confluence.invoke("page_tree", json!({ "parentId": "404" })).await;
    assert_eq!(missing.unwrap_err().code, ErrorCode::PageNotFound);
}

#[tokio::test]
async fn recent_pages_use_the_cql_function_and_need_an_account() {
    let (base, seen) = serve(vec![(
        "GET /wiki/rest/api/search",
        200,
        json!({ "results": [{ "content": page("7", "Spécification SHOP-142", 0) }] }),
    )])
    .await;
    let confluence = connector(&base, "cloud", basic());
    let recent = confluence.invoke("recent", json!({ "limit": 10 })).await.unwrap();
    assert_eq!(recent["pages"][0]["title"], "Spécification SHOP-142");
    let request = seen.lock().unwrap()[0].clone();
    assert!(
        request.contains("cql=id+in+recentlyViewedContent%2810%29+and+type+in+%28page%2C+blogpost%29"),
        "{request}"
    );

    let anonymous = connector(&base, "server", json!({ "type": "none" }));
    let error = anonymous.invoke("recent", json!({})).await.unwrap_err();
    assert_eq!(error.code, ErrorCode::AccountRequired);
}
