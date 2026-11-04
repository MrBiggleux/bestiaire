//! Espaces, arborescence des pages d'un espace (un niveau à la fois) et pages consultées
//! récemment. API REST v1, commune à Cloud (`…/wiki/rest/api`) et à l'auto-hébergé :
//! `/space`, `/space/{clé}/content/page?depth=root` pour les pages racines,
//! `/content/{id}/child/page` pour les enfants (`children.page` dit si une page en a). Les
//! pages récentes passent par la fonction CQL `recentlyViewedContent`.

use serde::Serialize;
use serde_json::Value;

use super::{ConfluenceConnector, ConfluencePage, PageList, next_page, parse_page_id};
use crate::error::err;
use crate::{Error, Result};

/// Pages d'un niveau de l'arborescence, et espaces, au plus.
pub const TREE_LIMIT: usize = 200;
/// Pages récentes par défaut.
pub const RECENT: usize = 25;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfluenceSpace {
    pub key: String,
    pub name: String,
    /// `global` ou `personal`.
    pub kind: Option<String>,
    pub url: String,
}

/// Une page de l'arborescence et si elle a des pages enfants.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PageNode {
    #[serde(flatten)]
    pub page: ConfluencePage,
    pub has_children: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PageTree {
    pub pages: Vec<PageNode>,
    pub truncated: bool,
}

/// Clé d'espace : lettres, chiffres, `_`, `-` (et `~` en tête pour un espace personnel).
fn space_key(raw: &str) -> Result<String> {
    let key = raw.trim();
    let body = key.strip_prefix('~').unwrap_or(key);
    let valid = !body.is_empty()
        && body
            .chars()
            .all(|c| c.is_alphanumeric() || matches!(c, '_' | '-' | '.' | '@'));
    if valid {
        Ok(key.to_owned())
    } else {
        Err(Error::invalid_input("space").detail(raw))
    }
}

fn text(value: &Value) -> Option<String> {
    value
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

impl ConfluenceConnector {
    /// Espaces visibles par ce compte, par nom (au plus [`TREE_LIMIT`]).
    pub async fn spaces(&self, site_id: Option<&str>) -> Result<Vec<ConfluenceSpace>> {
        let site = self.site(site_id)?;
        let limit = TREE_LIMIT.to_string();
        let body = self.get(&site, "/space", &[("limit", limit.as_str())]).await?;
        let mut spaces: Vec<ConfluenceSpace> = body["results"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|s| {
                let key = text(&s["key"])?;
                Some(ConfluenceSpace {
                    name: text(&s["name"]).unwrap_or_else(|| key.clone()),
                    kind: text(&s["type"]),
                    url: text(&s["_links"]["webui"])
                        .filter(|path| path.starts_with('/'))
                        .map(|path| format!("{}{path}", site.web_base()))
                        .unwrap_or_else(|| format!("{}/display/{key}", site.web_base())),
                    key,
                })
            })
            .collect();
        spaces.sort_by_key(|s| s.name.to_lowercase());
        Ok(spaces)
    }

    /// Un niveau de l'arborescence : les pages racines d'un espace, ou les enfants d'une page.
    pub async fn page_tree(
        &self,
        space: Option<&str>,
        parent: Option<&str>,
        site_id: Option<&str>,
    ) -> Result<PageTree> {
        let site = self.site(site_id)?;
        let limit = TREE_LIMIT.to_string();
        let mut params = vec![("limit", limit.as_str()), ("expand", "space,version,children.page")];
        let path = match (parent, space) {
            (Some(parent), _) => {
                let id = parse_page_id(parent).ok_or_else(|| Error::invalid_input("parentId").detail(parent))?;
                format!("/content/{id}/child/page")
            }
            (None, Some(space)) => {
                params.push(("depth", "root"));
                format!("/space/{}/content/page", space_key(space)?)
            }
            (None, None) => return Err(Error::invalid_input("space")),
        };
        let body = self
            .get(&site, &path, &params)
            .await
            .map_err(|e| match (e.code, parent) {
                (crate::ErrorCode::NotFound, Some(parent)) => err!(PageNotFound, parent),
                _ => e,
            })?;
        // `/space/{clé}/content/page` rend la liste seule ; `/space/{clé}/content` l'enveloppe.
        let list = if body["results"].is_array() {
            &body
        } else {
            &body["page"]
        };
        let pages = list["results"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|content| {
                let page = ConfluencePage::from_json(content, &site)?;
                let children = &content["children"]["page"];
                let has_children = children["size"].as_u64().unwrap_or(0) > 0
                    || children["results"].as_array().is_some_and(|r| !r.is_empty());
                Some(PageNode { page, has_children })
            })
            .collect();
        Ok(PageTree {
            pages,
            truncated: !next_page(list).is_empty(),
        })
    }

    /// Pages et billets consultés récemment par l'utilisateur connecté.
    pub async fn recent(&self, site_id: Option<&str>, limit: usize) -> Result<PageList> {
        let limit = limit.clamp(1, TREE_LIMIT);
        let cql = format!("id in recentlyViewedContent({limit}) and type in (page, blogpost)");
        self.list(&cql, site_id, limit).await
    }
}
