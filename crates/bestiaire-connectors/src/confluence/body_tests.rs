//! Corps des pages et recherche de texte, contre un faux serveur Confluence local. Réponses
//! enregistrées d'après celles de Confluence Cloud (API v2 et `/wiki/rest/api/search`) et
//! Data Center 8 (`/rest/api/content`), avec des données fictives : `fixtures/confluence/`.

use serde_json::json;

use super::*;
use crate::ErrorCode;
use crate::error::err;
use crate::jira::tests::test_client;
use crate::testing::{Reply, serve_replies};

const CLOUD_PAGE: &str = include_str!("../../fixtures/confluence/cloud/page.json");
const CLOUD_SEARCH: &str = include_str!("../../fixtures/confluence/cloud/search.json");
const SERVER_CONTENT: &str = include_str!("../../fixtures/confluence/server/content.json");
const SERVER_SEARCH: &str = include_str!("../../fixtures/confluence/server/search.json");

fn connector(base: &str, deployment: &str) -> ConfluenceConnector {
    let confluence = ConfluenceConnector::new(test_client());
    confluence
        .configure(json!({ "sites": [{
            "id": "wiki", "name": "Wiki", "baseUrl": base, "deployment": deployment,
            "auth": { "type": "basic", "username": "camille@acme.test", "token": "jeton" }
        }] }))
        .unwrap();
    confluence
}

#[tokio::test]
async fn cloud_page_body_in_markdown() {
    let (base, seen) = serve_replies(vec![(
        "GET /wiki/api/v2/pages/98765",
        vec![Reply::json(200, CLOUD_PAGE)],
    )])
    .await;
    let body = connector(&base, "cloud")
        .invoke("page_body", json!({ "id": "98765" }))
        .await
        .unwrap();
    assert_eq!(body["title"], "Déploiement en production");
    assert_eq!(body["kind"], "page");
    assert_eq!(body["version"], 12);
    // Clé d'espace lue dans le lien web : aucune requête de plus.
    assert_eq!(body["spaceKey"], "DOC");
    assert_eq!(
        body["url"],
        format!("{base}/wiki/spaces/DOC/pages/98765/D%C3%A9ploiement+en+production")
    );
    assert_eq!(
        body["markdown"],
        format!(
            "## Déploiement\n\n\
             Lancer `deploy.ps1` sur **chaque** serveur, après [Accès aux serveurs]({base}/wiki/display/DOC/Acc%C3%A8s+aux+serveurs).\n\n\
             > [!NOTE]\n> **Avant de commencer**\n>\n> Prévenir l'astreinte.\n\n\
             ```powershell\n./deploy.ps1 -Env prod\n```\n\n\
             | **Serveur** | **Rôle** |\n| --- | --- |\n| web-01 | Front |\n\n\
             `{{roadmap-planner}}`\n\n\
             [schéma]({base}/wiki/download/attachments/98765/schema.png)"
        )
    );
    let seen = seen.lock().unwrap().clone();
    assert_eq!(seen.len(), 1);
    assert!(
        seen[0].starts_with("GET /wiki/api/v2/pages/98765?body-format=storage"),
        "{}",
        seen[0]
    );
}

#[tokio::test]
async fn cloud_blog_posts_and_missing_pages() {
    let (base, seen) = serve_replies(vec![
        (
            "GET /wiki/api/v2/pages/131074",
            vec![Reply::json(
                404,
                r#"{"errors":[{"status":404,"code":"NOT_FOUND","title":"Not Found"}]}"#,
            )],
        ),
        ("GET /wiki/api/v2/blogposts/131074", vec![Reply::json(200, CLOUD_PAGE)]),
    ])
    .await;
    let confluence = connector(&base, "cloud");
    let body = confluence.invoke("page_body", json!({ "id": 131074 })).await.unwrap();
    assert_eq!(body["kind"], "blogpost");
    assert_eq!(seen.lock().unwrap().len(), 2);

    let missing = confluence.invoke("page_body", json!({ "id": "5" })).await.unwrap_err();
    assert_eq!(missing, err!(PageNotFound, "5"));
    let invalid = confluence
        .invoke("page_body", json!({ "id": "abc" }))
        .await
        .unwrap_err();
    assert_eq!(invalid.subject.as_deref(), Some("id"));
}

#[tokio::test]
async fn server_page_body_in_markdown() {
    let (base, seen) = serve_replies(vec![(
        "GET /rest/api/content/4325391",
        vec![Reply::json(200, SERVER_CONTENT)],
    )])
    .await;
    let body = connector(&base, "server")
        .invoke("page_body", json!({ "id": "4325391" }))
        .await
        .unwrap();
    assert_eq!(body["spaceKey"], "OPS");
    assert_eq!(body["url"], format!("{base}/display/OPS/Purge+des+journaux"));
    assert_eq!(
        body["markdown"],
        "Procédure de *purge* (voir @user) :\n\n1. arrêter `nginx`\n2. purger\n\n\
         > [!CAUTION]\n> Jamais en journée.\n\n```\nfind /var/log -mtime +30\n```\n\n`{children}`\n\n- [ ] vérifier"
    );
    let request = seen.lock().unwrap()[0].clone();
    assert!(
        request.starts_with("GET /rest/api/content/4325391?expand=body.storage%2Cversion%2Cspace"),
        "{request}"
    );
}

#[tokio::test]
async fn text_search_is_paged_with_a_cursor() {
    let (base, seen) = serve_replies(vec![(
        "GET /wiki/rest/api/search",
        vec![Reply::json(200, CLOUD_SEARCH)],
    )])
    .await;
    let confluence = connector(&base, "cloud");
    let found = confluence
        .invoke("search", json!({ "query": "production", "space": "DOC", "limit": 2 }))
        .await
        .unwrap();
    let pages = found["pages"].as_array().unwrap();
    assert_eq!(pages.len(), 2);
    assert_eq!(pages[0]["title"], "Déploiement en production");
    assert_eq!(
        pages[0]["excerpt"],
        "Lancer deploy.ps1 sur chaque serveur en production, après Accès aux serveurs"
    );
    // Extrait vide : absent.
    assert!(pages[1].get("excerpt").is_none());
    assert_eq!(pages[1]["kind"], "blogpost");
    assert_eq!(found["truncated"], true);
    let next = found["next"].as_str().unwrap().to_owned();
    assert_eq!(next, "cursor=_f_Mg%3D%3D_sa_WyJcdDk4NzY1Il0%3D");

    let first = seen.lock().unwrap()[0].clone();
    assert!(
        first.contains(
            "cql=type+in+%28page%2C+blogpost%29+and+space+%3D+%22DOC%22+and+%28title+%7E+%22production%22+or+text+%7E+%22production%22%29&limit=2"
        ),
        "{first}"
    );
    confluence
        .invoke("search", json!({ "query": "production", "limit": 2, "after": next }))
        .await
        .unwrap();
    let second = seen.lock().unwrap()[1].clone();
    assert!(second.contains("&cursor=_f_Mg%3D%3D_sa_WyJcdDk4NzY1Il0%3D"), "{second}");
    assert_eq!(seen.lock().unwrap().len(), 2);

    let bad = confluence
        .invoke("search", json!({ "after": "page=3" }))
        .await
        .unwrap_err();
    assert_eq!(bad.code, ErrorCode::InvalidInput);
}

#[tokio::test]
async fn server_text_search_uses_start() {
    let (base, seen) = serve_replies(vec![(
        "GET /rest/api/content/search",
        vec![Reply::json(200, SERVER_SEARCH)],
    )])
    .await;
    let found = connector(&base, "server")
        .invoke("search", json!({ "query": "", "limit": 1 }))
        .await
        .unwrap();
    assert_eq!(found["pages"][0]["space"]["key"], "OPS");
    assert_eq!(found["next"], "start=1");
    let request = seen.lock().unwrap()[0].clone();
    assert!(
        request.contains("cql=type+in+%28page%2C+blogpost%29+order+by+lastmodified+desc&limit=1"),
        "{request}"
    );
    assert_eq!(
        text_cql("a \"b\"", None),
        r#"type in (page, blogpost) and (title ~ "a \"b\"" or text ~ "a \"b\"")"#
    );
}
