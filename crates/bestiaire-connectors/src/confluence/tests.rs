//! Tests du connecteur contre un faux serveur Confluence local. Les réponses sont écrites à la
//! main d'après la documentation d'Atlassian (formes Cloud et Server), avec des données fictives.

use serde_json::{Value, json};

use super::*;
use crate::ErrorCode;
use crate::error::err;
use crate::jira::tests::test_client;
use crate::testing::{Reply, serve, serve_replies};

fn connector(sites: Value) -> ConfluenceConnector {
    let confluence = ConfluenceConnector::new(test_client());
    confluence.configure(json!({ "sites": sites })).unwrap();
    confluence
}

fn cloud(base: &str) -> Value {
    json!([{
        "id": "acme", "name": "Acme", "baseUrl": base, "deployment": "cloud",
        "auth": { "type": "basic", "username": "moi@acme.fr", "token": "jeton" }
    }])
}

/// Résultat de `/wiki/rest/api/search` (Cloud) : le contenu est sous `content`.
fn cloud_result(id: &str, title: &str, version: u64) -> Value {
    json!({
        "content": {
            "id": id, "type": "page", "status": "current", "title": title,
            "space": { "key": "DOC", "name": "Documentation" },
            "version": {
                "by": { "type": "known", "accountId": "5b10-camille", "displayName": "Camille Martin" },
                "when": "2026-10-28T16:30:00.000Z", "number": version
            },
            "_links": { "webui": format!("/spaces/DOC/pages/{id}/Titre"), "self": "https://ailleurs.example/x" }
        },
        "title": title,
        "url": format!("/spaces/DOC/pages/{id}/Titre"),
        "lastModified": "2026-10-28T16:30:00.000Z",
        "resultGlobalContainer": { "title": "Documentation", "displayUrl": "/spaces/DOC" }
    })
}

/// Résultat de `/rest/api/content/search` (auto-hébergé) : le contenu lui-même.
fn server_result(id: &str, title: &str) -> Value {
    json!({
        "id": id, "type": "page", "title": title,
        "space": { "key": "OPS", "name": "Exploitation" },
        "version": {
            "by": { "type": "known", "username": "lea", "userKey": "8a1", "displayName": "Léa Dubois" },
            "when": "2026-10-27T09:12:00.000+02:00", "number": 7
        },
        "_links": { "webui": format!("/pages/viewpage.action?pageId={id}") }
    })
}

#[tokio::test]
async fn favourites_on_cloud_use_cql_search_and_basic_auth() {
    let body = json!({
        "results": [cloud_result("101", "Guide de démarrage", 3), { "content": { "id": "9", "type": "attachment", "title": "logo.png" } }],
        "start": 0, "limit": 100, "size": 2, "_links": { "base": "https://acme.atlassian.net/wiki" }
    });
    let (base, seen) = serve(vec![("GET /wiki/rest/api/search", 200, body)]).await;
    let confluence = connector(cloud(&base));
    let list = confluence.invoke("favourites", json!({})).await.unwrap();
    let pages = list["pages"].as_array().unwrap();
    // La pièce jointe est ignorée.
    assert_eq!(pages.len(), 1);
    assert_eq!(list["truncated"], false);
    let page = &pages[0];
    assert_eq!(page["title"], "Guide de démarrage");
    assert_eq!(page["space"]["name"], "Documentation");
    assert_eq!(page["author"], "Camille Martin");
    assert_eq!(page["version"], 3);
    // L'adresse est construite sur le site configuré, jamais reprise d'ailleurs.
    assert_eq!(page["url"], format!("{base}/wiki/spaces/DOC/pages/101/Titre"));
    let seen = seen.lock().unwrap();
    assert_eq!(seen.len(), 1);
    let request = &seen[0];
    assert!(request.contains("cql=favourite+%3D+currentUser%28%29"), "{request}");
    assert!(request.contains("expand=content.space%2Ccontent.version"), "{request}");
    assert!(request.contains("| Basic bW9pQGFjbWUuZnI6amV0b24="), "{request}");
}

#[tokio::test]
async fn watched_on_server_follow_start_pagination() {
    let first = json!({
        "results": [server_result("1", "Astreinte"), server_result("2", "Mise en production")],
        "start": 0, "limit": 2, "size": 2,
        "_links": { "base": "https://intranet.fr/confluence", "next": "/rest/api/content/search?cql=watcher&limit=2&start=2" }
    });
    let last =
        json!({ "results": [server_result("3", "Sauvegardes")], "start": 2, "limit": 2, "size": 1, "_links": {} });
    let (base, seen) = serve(vec![
        ("GET /confluence/rest/api/content/search*start=2", 200, last),
        ("GET /confluence/rest/api/content/search", 200, first),
    ])
    .await;
    let confluence = connector(json!([{
        "id": "interne", "baseUrl": format!("{base}/confluence"), "deployment": "server",
        "auth": { "type": "bearer", "token": "pat" }
    }]));
    let list = confluence.invoke("watched", json!({})).await.unwrap();
    let titles: Vec<_> = list["pages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["title"].clone())
        .collect();
    assert_eq!(titles, ["Astreinte", "Mise en production", "Sauvegardes"]);
    assert_eq!(
        list["pages"][0]["url"],
        format!("{base}/confluence/pages/viewpage.action?pageId=1")
    );
    let seen = seen.lock().unwrap();
    assert_eq!(seen.len(), 2);
    assert!(seen[0].contains("cql=watcher+%3D+currentUser%28%29"), "{}", seen[0]);
    assert!(seen[0].contains("expand=space%2Cversion"), "{}", seen[0]);
    assert!(
        seen[1].contains("start=2") && seen[1].contains("| Bearer pat"),
        "{}",
        seen[1]
    );
}

#[tokio::test]
async fn cloud_cursor_and_limit() {
    let page = |ids: &[&str], next: Option<&str>| {
        json!({
            "results": ids.iter().map(|id| cloud_result(id, "Page", 1)).collect::<Vec<_>>(),
            "_links": next.map(|n| json!({ "next": n })).unwrap_or_else(|| json!({}))
        })
    };
    let (base, seen) = serve(vec![
        (
            "GET /wiki/rest/api/search*cursor=abc",
            200,
            page(&["3", "4"], Some("/rest/api/search?cursor=def")),
        ),
        (
            "GET /wiki/rest/api/search",
            200,
            page(&["1", "2"], Some("/rest/api/search?cql=x&cursor=abc&next=true")),
        ),
    ])
    .await;
    let confluence = connector(cloud(&base));
    let list = confluence.invoke("favourites", json!({ "limit": 3 })).await.unwrap();
    assert_eq!(list["pages"].as_array().unwrap().len(), 3);
    assert_eq!(list["truncated"], true);
    assert_eq!(seen.lock().unwrap().len(), 2);
}

#[tokio::test]
async fn pages_are_fetched_in_one_request_in_the_requested_order() {
    let body = json!({ "results": [cloud_result("20", "B", 1), cloud_result("10", "A", 1)] });
    let (base, seen) = serve(vec![("GET /wiki/rest/api/search", 200, body)]).await;
    let confluence = connector(cloud(&base));
    let pages = confluence
        .invoke("get_pages", json!({ "ids": ["10", "20", "10", "pas-un-id", "30"] }))
        .await
        .unwrap();
    let ids: Vec<_> = pages.as_array().unwrap().iter().map(|p| p["id"].clone()).collect();
    assert_eq!(ids, ["10", "20"]);
    let seen = seen.lock().unwrap();
    assert_eq!(seen.len(), 1);
    assert!(seen[0].contains("cql=id+in+%2810%2C+20%2C+30%29"), "{}", seen[0]);
}

#[tokio::test]
async fn an_address_picks_its_own_site() {
    let (other, _) = serve(vec![]).await;
    let (base, seen) = serve(vec![(
        "GET /wiki/rest/api/search",
        200,
        json!({ "results": [cloud_result("123456", "Guide", 2)] }),
    )])
    .await;
    let mut sites = cloud(&base);
    sites.as_array_mut().unwrap().insert(
        0,
        json!({ "id": "autre", "baseUrl": other, "auth": { "type": "none" } }),
    );
    let confluence = connector(sites);
    let page = confluence
        .invoke(
            "resolve",
            json!({ "reference": format!("{base}/wiki/spaces/DOC/pages/123456/Guide") }),
        )
        .await
        .unwrap();
    assert_eq!(page["siteId"], "acme");
    assert!(seen.lock().unwrap()[0].contains("cql=id+%3D+123456"));

    let unknown = confluence
        .invoke(
            "resolve",
            json!({ "reference": "https://ailleurs.atlassian.net/wiki/spaces/X/pages/1" }),
        )
        .await;
    assert_eq!(unknown.unwrap_err(), err!(SiteNotConfigured, "ailleurs.atlassian.net"));
    let short = confluence
        .invoke("resolve", json!({ "reference": format!("{base}/wiki/x/AbCd") }))
        .await;
    assert_eq!(short.unwrap_err().code, ErrorCode::ShortLink);
    let overview = confluence
        .invoke(
            "resolve",
            json!({ "reference": format!("{base}/wiki/spaces/DOC/overview") }),
        )
        .await;
    assert_eq!(overview.unwrap_err().code, ErrorCode::UnrecognizedUrl);
    let nonsense = confluence.invoke("resolve", json!({ "reference": "12a" })).await;
    assert_eq!(nonsense.unwrap_err(), err!(InvalidReference, "12a"));
}

#[tokio::test]
async fn display_addresses_search_by_space_and_title() {
    let (base, seen) = serve(vec![(
        "GET /rest/api/content/search",
        200,
        json!({ "results": [server_result("5", "Procédure \"spéciale\"")] }),
    )])
    .await;
    let confluence =
        connector(json!([{ "id": "s", "baseUrl": base, "deployment": "server", "auth": { "type": "none" } }]));
    confluence
        .invoke(
            "resolve",
            json!({ "reference": format!("{base}/display/OPS/Proc%C3%A9dure+%22sp%C3%A9ciale%22") }),
        )
        .await
        .unwrap();
    let request = &seen.lock().unwrap()[0];
    // space = "OPS" and title = "Procédure \"spéciale\""
    assert!(
        request.contains("cql=space+%3D+%22OPS%22+and+title+%3D+%22Proc%C3%A9dure+%5C%22sp%C3%A9ciale%5C%22%22"),
        "{request}"
    );
}

#[tokio::test]
async fn errors_are_explained() {
    let (base, _) = serve(vec![
        (
            "GET /wiki/rest/api/user/current",
            401,
            json!({ "message": "Unauthorized" }),
        ),
        (
            "GET /wiki/rest/api/search",
            400,
            json!({ "statusCode": 400, "message": "Could not parse cql" }),
        ),
    ])
    .await;
    let confluence = connector(cloud(&base));
    let test = confluence.invoke("test", json!({})).await.unwrap_err();
    assert_eq!(test.code, ErrorCode::TokenRejected);
    assert_eq!(test.subject.as_deref(), Some("Acme"));
    let list = confluence.invoke("watched", json!({})).await.unwrap_err();
    assert_eq!(list.code, ErrorCode::Api);
    assert_eq!(list.detail.as_deref(), Some("400 Could not parse cql"));

    let anonymous = connector(json!([{ "id": "p", "baseUrl": base, "auth": { "type": "none" } }]));
    let refused = anonymous.invoke("favourites", json!({})).await.unwrap_err();
    assert_eq!(refused, err!(AccountRequired, "confluence"));
    let none = ConfluenceConnector::new(test_client())
        .invoke("favourites", json!({}))
        .await
        .unwrap_err();
    assert_eq!(none, err!(NoSite, "confluence"));
    let missing = connector(cloud(&base))
        .invoke("resolve", json!({ "reference": "999" }))
        .await
        .unwrap_err();
    assert_eq!(missing.code, ErrorCode::Api, "{missing}");
}

#[tokio::test]
async fn test_reports_the_connected_user() {
    let (base, _) = serve(vec![(
        "GET /wiki/rest/api/user/current",
        200,
        json!({ "type": "known", "accountId": "5b10-camille", "displayName": "Camille Martin" }),
    )])
    .await;
    let result = connector(cloud(&base)).invoke("test", json!({})).await.unwrap();
    assert_eq!(result["user"], "Camille Martin");
}

#[tokio::test]
async fn changes_use_one_request_and_flag_my_own_edits() {
    let mut mine = cloud_result("10", "Ma page", 4);
    mine["content"]["version"]["by"]["accountId"] = json!("5b10-moi");
    let body = json!({ "results": [mine, cloud_result("20", "Page de l'équipe", 9)] });
    let (base, seen) = serve(vec![
        (
            "GET /wiki/rest/api/user/current",
            200,
            json!({ "type": "known", "accountId": "5b10-moi", "displayName": "Moi" }),
        ),
        ("GET /wiki/rest/api/search", 200, body),
    ])
    .await;
    let confluence = connector(cloud(&base));
    let input = json!({ "ids": ["10", "20", "30"], "since": "2026-10-29" });
    let pages = confluence.invoke("changes", input.clone()).await.unwrap();
    assert_eq!(pages[0]["byMe"], true);
    assert_eq!(pages[1]["byMe"], false);
    assert_eq!(pages[1]["version"], 9);
    // Les identifiants de l'auteur ne sortent pas du connecteur.
    assert!(pages[0].get("authorIds").is_none());
    confluence.invoke("changes", input).await.unwrap();
    let seen = seen.lock().unwrap();
    // L'utilisateur est lu une fois ; puis une recherche par interrogation.
    assert_eq!(seen.iter().filter(|r| r.contains("/user/current")).count(), 1);
    let searches: Vec<_> = seen.iter().filter(|r| r.contains("/search")).collect();
    assert_eq!(searches.len(), 2);
    assert!(
        searches[0].contains("cql=id+in+%2810%2C+20%2C+30%29+and+lastmodified+%3E%3D+%222026-10-29%22"),
        "{}",
        searches[0]
    );
}

#[tokio::test]
async fn server_edits_are_recognised_by_user_key() {
    let (base, _) = serve(vec![
        (
            "GET /rest/api/user/current",
            200,
            json!({ "type": "known", "username": "lea", "userKey": "8a1", "displayName": "Léa Dubois" }),
        ),
        (
            "GET /rest/api/content/search",
            200,
            json!({ "results": [server_result("1", "Astreinte")] }),
        ),
    ])
    .await;
    let confluence = connector(json!([{
        "id": "s", "baseUrl": base, "deployment": "server", "auth": { "type": "bearer", "token": "pat" }
    }]));
    let pages = confluence.invoke("changes", json!({ "ids": ["1"] })).await.unwrap();
    assert_eq!(pages[0]["byMe"], true);
    let bad = confluence
        .invoke("changes", json!({ "ids": ["1"], "since": "29/10/2026" }))
        .await;
    assert_eq!(bad.unwrap_err(), Error::invalid_input("since").detail("29/10/2026"));
}

#[tokio::test]
async fn watching_writes_with_xsrf_header() {
    let (base, seen) = serve(vec![
        ("POST /wiki/rest/api/user/watch/content/123", 204, Value::Null),
        ("DELETE /wiki/rest/api/user/watch/content/123", 204, Value::Null),
    ])
    .await;
    let confluence = connector(cloud(&base));
    let on = confluence.invoke("watch", json!({ "id": "123" })).await.unwrap();
    assert_eq!(on["watching"], true);
    confluence.invoke("unwatch", json!({ "id": "123" })).await.unwrap();
    let seen = seen.lock().unwrap().clone();
    assert!(
        seen[0].starts_with("POST /wiki/rest/api/user/watch/content/123"),
        "{}",
        seen[0]
    );
    assert!(seen[0].ends_with("| no-check"), "{}", seen[0]);
    assert!(seen[1].starts_with("DELETE "), "{}", seen[1]);

    let anonymous = connector(json!([{ "id": "p", "baseUrl": base, "auth": { "type": "none" } }]));
    assert!(anonymous.invoke("watch", json!({ "id": "123" })).await.is_err());
    assert!(confluence.invoke("watch", json!({ "id": "../admin" })).await.is_err());
}

#[tokio::test]
async fn a_comment_is_written_in_storage_format_once() {
    let (base, seen) = serve(vec![(
        "POST /wiki/rest/api/content",
        200,
        json!({ "id": "777", "type": "comment", "_links": { "webui": "/spaces/DOC/pages/123?focusedCommentId=777" } }),
    )])
    .await;
    let confluence = connector(cloud(&base));
    let done = confluence
        .invoke("comment", json!({ "id": "123", "body": "**Revue** : 3 / 4" }))
        .await
        .unwrap();
    assert_eq!(done["id"], "777");
    assert_eq!(done["pageId"], "123");
    assert_eq!(
        done["url"],
        format!("{base}/wiki/spaces/DOC/pages/123?focusedCommentId=777")
    );
    let seen = seen.lock().unwrap().clone();
    assert_eq!(seen.len(), 1);
    assert!(seen[0].starts_with("POST /wiki/rest/api/content"), "{}", seen[0]);
    assert!(seen[0].ends_with("| no-check"), "{}", seen[0]);

    assert_eq!(
        confluence
            .invoke("comment", json!({ "id": "123", "body": "  " }))
            .await
            .unwrap_err(),
        Error::invalid_input("body")
    );
    assert!(
        confluence
            .invoke("comment", json!({ "id": "../x", "body": "a" }))
            .await
            .is_err()
    );
    let anonymous = connector(json!([{ "id": "p", "baseUrl": base, "auth": { "type": "none" } }]));
    assert!(
        anonymous
            .invoke("comment", json!({ "id": "123", "body": "a" }))
            .await
            .is_err()
    );

    let (base, _) = serve(vec![("POST /wiki/rest/api/content", 404, json!({}))]).await;
    let missing = connector(cloud(&base))
        .invoke("comment", json!({ "id": "9", "body": "a" }))
        .await
        .unwrap_err();
    assert_eq!(missing, err!(PageNotFound, "9"));
}

#[tokio::test]
async fn a_page_that_is_not_found_is_named() {
    let (base, _) = serve(vec![("GET /wiki/rest/api/search", 200, json!({ "results": [] }))]).await;
    let confluence = connector(cloud(&base));
    let missing = confluence
        .invoke("resolve", json!({ "reference": "999" }))
        .await
        .unwrap_err();
    assert_eq!(missing, err!(PageNotFound, "999"));
}

#[tokio::test]
async fn searches_are_retried_after_a_rate_limit() {
    let (base, seen) = serve_replies(vec![(
        "GET /wiki/rest/api/search",
        vec![
            Reply::json(429, r#"{"message":"Too many requests"}"#).header("Retry-After", "0"),
            Reply::value(200, json!({ "results": [cloud_result("10", "A", 1)] })),
        ],
    )])
    .await;
    let pages = connector(cloud(&base))
        .invoke("get_pages", json!({ "ids": ["10"] }))
        .await
        .unwrap();
    assert_eq!(pages.as_array().unwrap().len(), 1);
    assert_eq!(seen.lock().unwrap().len(), 2);

    // Une écriture (suivi) n'est jamais renvoyée une seconde fois.
    let (base, seen) = serve_replies(vec![(
        "POST /wiki/rest/api/user/watch/content/10",
        vec![Reply::json(429, "{}").header("Retry-After", "0"), Reply::json(204, "")],
    )])
    .await;
    let error = connector(cloud(&base))
        .invoke("watch", json!({ "id": "10" }))
        .await
        .unwrap_err();
    assert_eq!(error.code, ErrorCode::RateLimited);
    assert_eq!(seen.lock().unwrap().len(), 1);
}
