//! Corps d'une page en Markdown (lecture seule) et recherche de texte (CQL `text ~`).
//!
//! Corps : Cloud passe par l'API v2 (`/wiki/api/v2/pages/{id}?body-format=storage`, puis
//! `blogposts` si ce n'est pas une page), l'auto-hébergé par
//! `/rest/api/content/{id}?expand=body.storage,version,space` ; le format de stockage est
//! rendu par [`crate::markup::storage_to_markdown`]. Une requête par page (deux pour un
//! billet sur Cloud), jamais une par lien, image ou mention.
//!
//! Recherche : une requête CQL par page de résultats (`limit` jusqu'à 100), reprise au
//! curseur rendu (`next`) pour la suite.

use bestiaire_net::reqwest::{Method, StatusCode, Url};
use serde::Serialize;
use serde_json::Value;

use super::{ConfluenceConnector, ConfluencePage, ConfluenceSite, Deployment, PAGE_SIZE, parse_page_id, quoted};
use crate::atlassian::{endpoint, http_error};
use crate::error::err;
use crate::markup::{StorageLinks, storage_to_markdown};
use crate::{Error, Result};

/// Corps d'une page ou d'un billet, en Markdown.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PageBody {
    pub id: String,
    pub site_id: String,
    pub title: String,
    /// `page` ou `blogpost`.
    pub kind: String,
    pub url: String,
    pub version: Option<u64>,
    pub space_key: Option<String>,
    pub markdown: String,
}

/// Résultats d'une recherche, et le curseur de la suite.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PageSearch {
    pub pages: Vec<ConfluencePage>,
    /// Il reste des résultats au-delà de `limit`.
    pub truncated: bool,
    /// À rendre en `after` pour la page suivante (opaque).
    pub next: Option<String>,
}

/// CQL d'une recherche de texte dans les pages et billets, d'un espace s'il est donné. Avec un
/// texte : par pertinence ; sans : les plus récemment modifiés.
pub fn text_cql(query: &str, space: Option<&str>) -> String {
    let mut cql = String::from("type in (page, blogpost)");
    if let Some(space) = space.map(str::trim).filter(|s| !s.is_empty()) {
        cql.push_str(&format!(" and space = {}", quoted(space)));
    }
    let query = query.trim();
    if query.is_empty() {
        cql.push_str(" order by lastmodified desc");
    } else {
        let q = quoted(query);
        cql.push_str(&format!(" and (title ~ {q} or text ~ {q})"));
    }
    cql
}

/// Clé d'espace d'un lien web (`/spaces/DOC/pages/…`, `/display/DOC/…`).
fn space_from_webui(webui: &str) -> Option<String> {
    let segments: Vec<&str> = webui.split(['/', '?']).collect();
    segments
        .windows(2)
        .find(|w| matches!(w[0], "spaces" | "display"))
        .map(|w| w[1].to_owned())
        .filter(|k| !k.is_empty())
}

/// Paramètres de pagination encodés dans un curseur `next`.
pub(super) fn decode_after(after: Option<&str>) -> Result<Vec<(String, String)>> {
    let Some(after) = after.map(str::trim).filter(|a| !a.is_empty()) else {
        return Ok(Vec::new());
    };
    let url = Url::parse(&format!("http://confluence.invalid/?{after}")).map_err(|_| Error::invalid_input("after"))?;
    let pairs: Vec<(String, String)> = url
        .query_pairs()
        .filter(|(name, _)| name == "cursor" || name == "start")
        .map(|(k, v)| (k.into_owned(), v.into_owned()))
        .collect();
    if pairs.is_empty() {
        return Err(Error::invalid_input("after").detail(after));
    }
    Ok(pairs)
}

pub(super) fn encode_after(next: &[(String, String)]) -> Option<String> {
    if next.is_empty() {
        return None;
    }
    let mut url = Url::parse("http://confluence.invalid/").ok()?;
    url.query_pairs_mut().extend_pairs(next);
    url.query().map(str::to_owned)
}

impl ConfluenceConnector {
    /// Corps d'une page (ou d'un billet) en Markdown.
    pub async fn page_body(&self, id: &str, site_id: Option<&str>) -> Result<PageBody> {
        let site = self.site(site_id)?;
        let id = parse_page_id(id).ok_or_else(|| Error::invalid_input("id").detail(id))?;
        let (json, kind) = match site.deployment {
            Deployment::Cloud => {
                let mut found = None;
                for kind in ["pages", "blogposts"] {
                    let url = endpoint(
                        &format!("{}/api/v2", site.web_base()),
                        &format!("/{kind}/{id}"),
                        &[("body-format", "storage")],
                    )?;
                    let reply = self.clients.send(Method::GET, &site, url, &[]).await?;
                    if reply.is_success() {
                        found = Some((reply.body, if kind == "pages" { "page" } else { "blogpost" }));
                        break;
                    }
                    if reply.status != StatusCode::NOT_FOUND {
                        return Err(http_error(&site, &reply));
                    }
                }
                found.ok_or_else(|| err!(PageNotFound, id.clone()))?
            }
            Deployment::Server => {
                let reply = self
                    .send(
                        Method::GET,
                        &site,
                        &format!("/content/{id}"),
                        &[("expand", "body.storage,version,space")],
                    )
                    .await?;
                if reply.status == StatusCode::NOT_FOUND {
                    return Err(err!(PageNotFound, id));
                }
                if !reply.is_success() {
                    return Err(http_error(&site, &reply));
                }
                let kind = if reply.body["type"] == "blogpost" {
                    "blogpost"
                } else {
                    "page"
                };
                (reply.body, kind)
            }
        };
        Ok(body_of(&json, &site, &id, kind))
    }

    /// Pages et billets dont le titre ou le texte contient `query` (les plus récents si vide),
    /// d'un espace s'il est donné : une requête CQL par page de [`PAGE_SIZE`] résultats.
    pub async fn search_text(
        &self,
        query: &str,
        space: Option<&str>,
        site_id: Option<&str>,
        limit: usize,
        after: Option<&str>,
    ) -> Result<PageSearch> {
        let site = self.site(site_id)?;
        let start = decode_after(after)?;
        let (pages, next) = self
            .search_from(&site, &text_cql(query, space), limit.clamp(1, PAGE_SIZE), start)
            .await?;
        Ok(PageSearch {
            pages,
            truncated: !next.is_empty(),
            next: encode_after(&next),
        })
    }
}

fn body_of(json: &Value, site: &ConfluenceSite, id: &str, kind: &str) -> PageBody {
    let webui = json["_links"]["webui"].as_str().unwrap_or_default();
    let space_key = json["space"]["key"]
        .as_str()
        .map(str::to_owned)
        .or_else(|| space_from_webui(webui));
    let url = if webui.starts_with('/') {
        format!("{}{webui}", site.web_base())
    } else {
        format!("{}/pages/viewpage.action?pageId={id}", site.web_base())
    };
    let origin = Url::parse(&site.base_url)
        .map(|u| u.origin().ascii_serialization())
        .unwrap_or_else(|_| site.base_url.clone());
    let links = StorageLinks {
        web_base: site.web_base(),
        origin,
        page_id: id.to_owned(),
        space_key: space_key.clone(),
    };
    PageBody {
        id: id.to_owned(),
        site_id: site.id.clone(),
        title: json["title"].as_str().unwrap_or_default().to_owned(),
        kind: kind.to_owned(),
        url,
        version: json["version"]["number"].as_u64(),
        space_key,
        markdown: storage_to_markdown(json["body"]["storage"]["value"].as_str().unwrap_or_default(), &links),
    }
}
