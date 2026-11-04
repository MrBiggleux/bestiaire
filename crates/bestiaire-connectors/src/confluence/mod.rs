//! Connecteur Confluence : pages favorites (« Starred ») et suivies (« Watched »), cartes de
//! pages à partir de leur adresse, recherche de texte (`search`) et corps d'une page en
//! Markdown (`page_body`, lecture seule : `body`).
//!
//! Fonctionne avec Confluence Cloud (e-mail + jeton d'API, les mêmes que pour Jira) et
//! Confluence Server / Data Center (jeton d'accès personnel, identifiant + mot de passe, ou
//! lecture anonyme). Toutes les listes passent par une recherche CQL : `/wiki/rest/api/search`
//! sur Cloud, `/rest/api/content/search` en auto-hébergé ; une requête par liste (pages de 100
//! résultats), jamais une par page.
//!
//! Suivi (#193) : `changes` relit en une requête `id in (…)` toutes les pages suivies d'un site,
//! en marquant celles que l'utilisateur a modifiées lui-même ; `watch` et `unwatch` ajoutent ou
//! retirent l'utilisateur des observateurs d'une page dans Confluence (écritures confirmées par
//! l'interface).
//!
//! Arborescence (`spaces`, `page_tree`, un niveau à la fois) et pages consultées récemment
//! (`recent`) : `tree`.
//!
//! Commentaire (`comment`) : un texte Markdown écrit au format de stockage
//! ([`markdown_to_storage`]) au pied d'une page ; une écriture, partie une seule fois.
//!
//! Repris d'Inkoi `crates/notylus-connectors/src/confluence` (d5ddf2a). Écarts : erreurs
//! codées, client de `bestiaire-net` (reprises, `Retry-After`, SSRF ; réseau local sur
//! déclaration du site), jeton repris de Jira déclaré dans le manifeste (`credentials_from`).

mod body;
mod config;
mod page;
mod refs;
mod tree;

use std::collections::HashMap;
use std::sync::RwLock;

use async_trait::async_trait;
use bestiaire_net::ClientConfig;
use bestiaire_net::reqwest::{Method, StatusCode, Url};
use serde::Serialize;
use serde_json::{Value, json};

pub use body::{PageBody, PageSearch, text_cql};
pub use config::{ConfluenceAuth, ConfluenceConfig, ConfluenceSite, normalize_site_url};
pub use page::{ConfluencePage, Space, user_ids};
pub use refs::{PageRef, page_from_url, parse_page_id};
pub use tree::{ConfluenceSpace, PageNode, PageTree};

use crate::atlassian::{Clients, Deployment, Reply, endpoint, http_error, url_belongs_to};
use crate::error::err;
use crate::markup::markdown_to_storage;
use crate::{ActionSpec, Connector, ConnectorManifest, Error, Permission, Result};

/// Résultats demandés par requête : bien au-delà des favoris d'une personne.
pub const PAGE_SIZE: usize = 100;
/// Plafond d'une liste, quelle que soit la demande.
pub const MAX_PAGES: usize = 1000;
/// Identifiants par requête `id in (…)`.
const BATCH_SIZE: usize = 100;

/// CQL des pages favorites et suivies, les plus récemment modifiées d'abord.
pub const FAVOURITES_CQL: &str = "favourite = currentUser() and type in (page, blogpost) order by lastmodified desc";
pub const WATCHED_CQL: &str = "watcher = currentUser() and type in (page, blogpost) order by lastmodified desc";

/// Résultat d'une liste : les pages, et s'il en reste au-delà du plafond demandé.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PageList {
    pub pages: Vec<ConfluencePage>,
    pub truncated: bool,
}

pub struct ConfluenceConnector {
    manifest: ConnectorManifest,
    clients: Clients,
    config: RwLock<ConfluenceConfig>,
    /// Identifiants de l'utilisateur connecté, par site, lus une fois (`/user/current`).
    me: RwLock<HashMap<String, Vec<String>>>,
}

fn action(id: &str, title: &str, description: &str, input_schema: Value) -> ActionSpec {
    ActionSpec::new(id, title, description, input_schema)
}

/// Texte CQL entre guillemets.
fn quoted(value: &str) -> String {
    format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\""))
}

impl ConfluenceConnector {
    /// `client` : réglages du client HTTP de l'application (user agent, délais).
    pub fn new(client: ClientConfig) -> Self {
        let site_id = json!({ "type": "string", "description": "Identifiant du site ; le premier site par défaut" });
        let limit = json!({ "type": "integer", "maximum": MAX_PAGES });
        Self {
            manifest: ConnectorManifest {
                id: "confluence".into(),
                name: "Confluence".into(),
                version: env!("CARGO_PKG_VERSION").into(),
                description: "Pages Confluence favorites et suivies (Cloud ou auto-hébergé), et cartes de pages".into(),
                permissions: vec![Permission::Network {
                    hosts: vec!["*".into()],
                }],
                actions: vec![
                    action(
                        "favourites",
                        "Pages favorites",
                        "Pages et billets marqués comme favoris (« Starred ») par l'utilisateur",
                        json!({ "type": "object", "properties": { "siteId": site_id, "limit": limit } }),
                    ),
                    action(
                        "watched",
                        "Pages suivies",
                        "Pages et billets suivis (« Watched ») par l'utilisateur",
                        json!({ "type": "object", "properties": { "siteId": site_id, "limit": limit } }),
                    ),
                    action(
                        "get_pages",
                        "Pages",
                        "Plusieurs pages d'un même site en une requête CQL (`id in (…)`) ; les pages introuvables sont omises",
                        json!({ "type": "object", "required": ["ids"], "properties": { "ids": { "type": "array", "items": { "type": "string" } }, "siteId": site_id } }),
                    ),
                    action(
                        "resolve",
                        "Adresse",
                        "Page désignée par une adresse Confluence ; l'adresse choisit son site",
                        json!({ "type": "object", "required": ["reference"], "properties": { "reference": { "type": "string" }, "siteId": site_id } }),
                    ),
                    action(
                        "changes",
                        "Modifications",
                        "Dernière version de pages suivies, en une requête CQL `id in (…) and lastmodified >= …` ; chaque page dit si l'utilisateur l'a modifiée lui-même (`byMe`)",
                        json!({ "type": "object", "required": ["ids"], "properties": { "ids": { "type": "array", "items": { "type": "string" } }, "since": { "type": "string", "description": "Date AAAA-MM-JJ : seules les pages modifiées depuis ce jour" }, "siteId": site_id } }),
                    ),
                    action(
                        "watch",
                        "Suivre dans Confluence",
                        "Ajoute l'utilisateur aux observateurs d'une page (écriture dans Confluence)",
                        json!({ "type": "object", "required": ["id"], "properties": { "id": { "type": "string" }, "siteId": site_id } }),
                    ),
                    action(
                        "unwatch",
                        "Ne plus suivre dans Confluence",
                        "Retire l'utilisateur des observateurs d'une page (écriture dans Confluence)",
                        json!({ "type": "object", "required": ["id"], "properties": { "id": { "type": "string" }, "siteId": site_id } }),
                    ),
                    action(
                        "search",
                        "Recherche",
                        "Pages et billets dont le titre ou le texte contient le texte (CQL `text ~`), d'un espace s'il est donné ; récents si vide ; `next` à rendre en `after` pour la suite",
                        json!({ "type": "object", "properties": { "query": { "type": "string" }, "space": { "type": "string" }, "siteId": site_id, "limit": { "type": "integer", "maximum": PAGE_SIZE }, "after": { "type": "string" } } }),
                    ),
                    action(
                        "page_body",
                        "Contenu d'une page",
                        "Corps d'une page ou d'un billet en Markdown (lecture seule) : code, panneaux en alertes, tableaux ; macros inconnues en repère `{nom}`",
                        json!({ "type": "object", "required": ["id"], "properties": { "id": { "type": "string" }, "siteId": site_id } }),
                    ),
                    action(
                        "comment",
                        "Commenter une page",
                        "Ajoute un commentaire en Markdown (converti au format de stockage) au pied d'une page ou d'un billet (écriture dans Confluence) ; rend son identifiant et son adresse",
                        json!({ "type": "object", "required": ["id", "body"], "properties": { "id": { "type": "string" }, "body": { "type": "string" }, "siteId": site_id } }),
                    ),
                    action(
                        "recent",
                        "Pages récentes",
                        "Pages et billets consultés récemment par l'utilisateur (CQL `recentlyViewedContent`)",
                        json!({ "type": "object", "properties": { "siteId": site_id, "limit": { "type": "integer", "maximum": tree::TREE_LIMIT } } }),
                    ),
                    action(
                        "spaces",
                        "Espaces",
                        "Espaces visibles par ce compte (clé, nom, type, adresse), par nom",
                        json!({ "type": "object", "properties": { "siteId": site_id } }),
                    ),
                    action(
                        "page_tree",
                        "Arborescence",
                        "Un niveau de l'arborescence : pages racines d'un espace (`space`) ou enfants d'une page (`parentId`), chacune avec `hasChildren`",
                        json!({ "type": "object", "properties": { "space": { "type": "string" }, "parentId": { "type": "string" }, "siteId": site_id } }),
                    ),
                    action(
                        "test",
                        "Tester la connexion",
                        "Vérifie l'adresse et les identifiants d'un site",
                        json!({ "type": "object", "properties": { "siteId": site_id } }),
                    ),
                ],
                // Même compte Atlassian : un site peut reprendre le jeton d'un site Jira de même hôte.
                credentials_from: Some("jira".into()),
            },
            clients: Clients::new(client),
            config: RwLock::new(ConfluenceConfig::default()),
            me: RwLock::default(),
        }
    }

    pub fn sites(&self) -> Vec<ConfluenceSite> {
        self.config.read().map(|c| c.sites.clone()).unwrap_or_default()
    }

    /// Site demandé, ou le premier configuré.
    fn site(&self, id: Option<&str>) -> Result<ConfluenceSite> {
        let sites = self.sites();
        let site = match id {
            Some(id) => sites.iter().find(|s| s.id == id),
            None => sites.first(),
        };
        site.cloned().ok_or_else(|| match id {
            Some(id) if !sites.is_empty() => err!(UnknownSite, id),
            _ => err!(NoSite, "confluence"),
        })
    }

    /// Requête vers l'API du site (`path` relatif à `…/rest/api`) : renvoie le statut et le
    /// corps, et n'échoue que si Confluence est injoignable.
    async fn send(&self, method: Method, site: &ConfluenceSite, path: &str, query: &[(&str, &str)]) -> Result<Reply> {
        let url = endpoint(&site.api(), path, query)?;
        // Écritures (suivi) : protection XSRF de Confluence, sans effet sur les lectures.
        self.clients
            .send(method, site, url, &[("X-Atlassian-Token", "no-check")])
            .await
    }

    async fn get(&self, site: &ConfluenceSite, path: &str, query: &[(&str, &str)]) -> Result<Value> {
        let reply = self.send(Method::GET, site, path, query).await?;
        if reply.is_success() {
            return Ok(reply.body);
        }
        Err(http_error(site, &reply))
    }

    /// Pages d'une requête CQL, par pages de [`PAGE_SIZE`] jusqu'à `limit` : `cursor` (Cloud)
    /// ou `start` (auto-hébergé), lus dans `_links.next`. Renvoie aussi s'il en restait.
    pub async fn search(&self, site: &ConfluenceSite, cql: &str, limit: usize) -> Result<(Vec<ConfluencePage>, bool)> {
        let (pages, next) = self.search_from(site, cql, limit, Vec::new()).await?;
        Ok((pages, !next.is_empty()))
    }

    /// Comme [`Self::search`], à partir des paramètres de pagination `next` (vide : depuis le
    /// début) ; rend ceux de la suite (vide : plus rien).
    async fn search_from(
        &self,
        site: &ConfluenceSite,
        cql: &str,
        limit: usize,
        mut next: Vec<(String, String)>,
    ) -> Result<(Vec<ConfluencePage>, Vec<(String, String)>)> {
        let limit = limit.clamp(1, MAX_PAGES);
        let (path, expand) = match site.deployment {
            Deployment::Cloud => ("/search", "content.space,content.version"),
            Deployment::Server => ("/content/search", "space,version"),
        };
        let mut found: Vec<ConfluencePage> = Vec::new();
        loop {
            let size = PAGE_SIZE.min(limit - found.len()).to_string();
            let mut params = vec![("cql", cql), ("limit", size.as_str()), ("expand", expand)];
            params.extend(next.iter().map(|(k, v)| (k.as_str(), v.as_str())));
            let body = self.get(site, path, &params).await?;
            let results = body["results"].as_array().cloned().unwrap_or_default();
            found.extend(results.iter().filter_map(|r| ConfluencePage::from_json(r, site)));
            next = next_page(&body);
            if next.is_empty() || results.is_empty() {
                return Ok((found, Vec::new()));
            }
            if found.len() >= limit {
                // Au-delà d'une page de résultats coupée, la suite reprendrait trop loin : le
                // curseur n'est sûr qu'aux frontières des pages de Confluence.
                found.truncate(limit);
                return Ok((found, next));
            }
        }
    }

    /// Pages favorites (`favourite`) ou suivies (`watcher`) de l'utilisateur connecté.
    pub async fn list(&self, cql: &str, site_id: Option<&str>, limit: usize) -> Result<PageList> {
        let site = self.site(site_id)?;
        if site.auth.is_anonymous() {
            return Err(err!(AccountRequired, "confluence"));
        }
        let (pages, truncated) = self.search(&site, cql, limit).await?;
        Ok(PageList { pages, truncated })
    }

    /// Pages d'un même site en une requête `id in (…)` par lot de [`BATCH_SIZE`], dans l'ordre
    /// demandé. Les pages supprimées ou invisibles pour ce compte sont omises.
    pub async fn pages(&self, requested: &[String], site_id: Option<&str>) -> Result<Vec<ConfluencePage>> {
        let site = self.site(site_id)?;
        let mut ids: Vec<String> = Vec::with_capacity(requested.len());
        for id in requested.iter().filter_map(|id| parse_page_id(id)) {
            if !ids.contains(&id) {
                ids.push(id);
            }
        }
        let mut found = Vec::with_capacity(ids.len());
        for chunk in ids.chunks(BATCH_SIZE) {
            let cql = format!("id in ({})", chunk.join(", "));
            found.extend(self.search(&site, &cql, chunk.len()).await?.0);
        }
        found.sort_by_key(|page: &ConfluencePage| ids.iter().position(|id| *id == page.id));
        Ok(found)
    }

    /// Page désignée par une adresse (qui choisit son site) ou par son identifiant.
    pub async fn resolve(&self, reference: &str, site_id: Option<&str>) -> Result<ConfluencePage> {
        let reference = reference.trim();
        let (site, page) = match Url::parse(reference) {
            Ok(url) => {
                let site = self
                    .sites()
                    .into_iter()
                    .find(|s| url_belongs_to(&url, &s.base_url))
                    .ok_or_else(|| err!(SiteNotConfigured, url.host_str().unwrap_or_default()))?;
                let page = page_from_url(&url).ok_or_else(|| {
                    if is_short_link(&url) {
                        err!(ShortLink, reference)
                    } else {
                        err!(UnrecognizedUrl, reference)
                    }
                })?;
                (site, page)
            }
            Err(_) => {
                let id = parse_page_id(reference).ok_or_else(|| err!(InvalidReference, reference))?;
                (self.site(site_id)?, PageRef::Id(id))
            }
        };
        let cql = match &page {
            PageRef::Id(id) => format!("id = {id}"),
            PageRef::Title { space, title } => format!("space = {} and title = {}", quoted(space), quoted(title)),
        };
        let (pages, _) = self.search(&site, &cql, 1).await?;
        pages.into_iter().next().ok_or_else(|| {
            err!(
                PageNotFound,
                match page {
                    PageRef::Id(id) => id,
                    PageRef::Title { title, .. } => title,
                }
            )
        })
    }

    /// Identifiants de l'utilisateur connecté sur un site, lus une fois.
    async fn me(&self, site: &ConfluenceSite) -> Result<Vec<String>> {
        if let Some(ids) = self.me.read().ok().and_then(|m| m.get(&site.id).cloned()) {
            return Ok(ids);
        }
        let ids = user_ids(&self.get(site, "/user/current", &[]).await?);
        if let Ok(mut me) = self.me.write() {
            me.insert(site.id.clone(), ids.clone());
        }
        Ok(ids)
    }

    /// Dernière version des pages suivies d'un site : une requête `id in (…)` par lot de
    /// [`BATCH_SIZE`] pages (une seule en pratique), restreinte aux pages modifiées depuis
    /// `since` (`AAAA-MM-JJ`). Chaque page dit si l'utilisateur l'a modifiée lui-même.
    pub async fn changes(
        &self,
        requested: &[String],
        since: Option<&str>,
        site_id: Option<&str>,
    ) -> Result<Vec<ConfluencePage>> {
        let site = self.site(site_id)?;
        if site.auth.is_anonymous() {
            return Err(err!(AccountRequired, "confluence"));
        }
        let since = match since.map(str::trim).filter(|s| !s.is_empty()) {
            Some(date) if is_date(date) => Some(date),
            Some(date) => return Err(Error::invalid_input("since").detail(date)),
            None => None,
        };
        let me = self.me(&site).await?;
        let mut ids: Vec<String> = Vec::new();
        for id in requested.iter().filter_map(|id| parse_page_id(id)) {
            if !ids.contains(&id) {
                ids.push(id);
            }
        }
        let mut found = Vec::new();
        for chunk in ids.chunks(BATCH_SIZE) {
            let mut cql = format!("id in ({})", chunk.join(", "));
            if let Some(date) = since {
                // Date seule : les heures de CQL suivent le fuseau du compte, pas le nôtre.
                cql.push_str(&format!(" and lastmodified >= \"{date}\""));
            }
            found.extend(self.search(&site, &cql, chunk.len()).await?.0);
        }
        for page in &mut found {
            page.by_me = Some(!me.is_empty() && page.author_ids.iter().any(|id| me.contains(id)));
        }
        Ok(found)
    }

    /// Ajoute (`watch`) ou retire l'utilisateur des observateurs d'une page dans Confluence.
    pub async fn set_watching(&self, id: &str, watching: bool, site_id: Option<&str>) -> Result<()> {
        let site = self.site(site_id)?;
        if site.auth.is_anonymous() {
            return Err(err!(AccountRequired, "confluence"));
        }
        let id = parse_page_id(id).ok_or_else(|| Error::invalid_input("id").detail(id))?;
        let method = if watching { Method::POST } else { Method::DELETE };
        let reply = self
            .send(method, &site, &format!("/user/watch/content/{id}"), &[])
            .await?;
        if reply.is_success() {
            return Ok(());
        }
        Err(http_error(&site, &reply))
    }

    /// Ajoute un commentaire (Markdown converti au format de stockage) au pied d'une page ou
    /// d'un billet : `POST /content` de type `comment`, une seule fois. Rend l'identifiant du
    /// commentaire et son adresse.
    pub async fn comment(&self, id: &str, markdown: &str, site_id: Option<&str>) -> Result<Value> {
        let site = self.site(site_id)?;
        if site.auth.is_anonymous() {
            return Err(err!(AccountRequired, "confluence"));
        }
        let id = parse_page_id(id).ok_or_else(|| Error::invalid_input("id").detail(id))?;
        if markdown.trim().is_empty() {
            return Err(Error::invalid_input("body"));
        }
        let body = json!({
            "type": "comment",
            "container": { "id": id, "type": "page" },
            "body": { "storage": { "value": markdown_to_storage(markdown), "representation": "storage" } },
        });
        let url = endpoint(&site.api(), "/content", &[])?;
        let reply = self
            .clients
            .send_json(
                Method::POST,
                &site,
                url,
                &[("X-Atlassian-Token", "no-check")],
                Some(&body),
            )
            .await?;
        if reply.status == StatusCode::NOT_FOUND {
            return Err(err!(PageNotFound, id));
        }
        if !reply.is_success() {
            return Err(http_error(&site, &reply));
        }
        let comment = reply.body["id"]
            .as_str()
            .map(str::to_owned)
            .ok_or_else(|| err!(UnexpectedResponse, site.name.clone()))?;
        let url = reply.body["_links"]["webui"]
            .as_str()
            .map(|path| format!("{}{path}", site.web_base()));
        Ok(json!({ "id": comment, "pageId": id, "url": url }))
    }

    /// Vérifie l'adresse puis, s'il y en a, les identifiants.
    pub async fn test(&self, site_id: Option<&str>) -> Result<Value> {
        let site = self.site(site_id)?;
        if site.auth.is_anonymous() {
            self.get(&site, "/space", &[("limit", "1")]).await?;
            return Ok(json!({ "user": null }));
        }
        let me = self.get(&site, "/user/current", &[]).await?;
        // Des identifiants refusés peuvent donner l'utilisateur anonyme plutôt qu'une erreur.
        if me["type"] == "anonymous" {
            return Err(err!(TokenRejected, site.name.clone()).detail(StatusCode::UNAUTHORIZED.as_u16()));
        }
        Ok(json!({ "user": me["displayName"].as_str() }))
    }
}

/// `AAAA-MM-JJ`.
fn is_date(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() == 10
        && bytes.iter().enumerate().all(|(i, b)| {
            if i == 4 || i == 7 {
                *b == b'-'
            } else {
                b.is_ascii_digit()
            }
        })
}

/// Paramètres de la page suivante (`cursor`, `start`) lus dans `_links.next`, sans jamais
/// suivre l'adresse elle-même : la requête reste sur le site configuré.
fn next_page(body: &Value) -> Vec<(String, String)> {
    let Some(next) = body["_links"]["next"].as_str() else {
        return Vec::new();
    };
    let Ok(url) = Url::parse("http://confluence.invalid/").and_then(|base| base.join(next)) else {
        return Vec::new();
    };
    url.query_pairs()
        .filter(|(name, _)| name == "cursor" || name == "start")
        .map(|(name, value)| (name.into_owned(), value.into_owned()))
        .collect()
}

/// Lien court de Confluence Cloud (`…/wiki/x/AbCd`) : son identifiant est encodé, et seule
/// une redirection du navigateur le résout.
fn is_short_link(url: &Url) -> bool {
    url.path_segments().is_some_and(|segments| {
        segments
            .collect::<Vec<_>>()
            .windows(2)
            .any(|w| w[0] == "x" && !w[1].is_empty())
    })
}

#[async_trait]
impl Connector for ConfluenceConnector {
    fn manifest(&self) -> &ConnectorManifest {
        &self.manifest
    }

    fn config(&self) -> Option<Value> {
        Some(self.config.read().map(|c| c.redacted()).unwrap_or_default())
    }

    fn configure(&self, input: Value) -> Result<Value> {
        let mut current = self.config.write().unwrap_or_else(|poisoned| poisoned.into_inner());
        let next = ConfluenceConfig::from_input(input, &current)?;
        let stored = serde_json::to_value(&next).map_err(|e| Error::invalid_input("sites").detail(e))?;
        *current = next;
        Ok(stored)
    }

    async fn invoke(&self, action: &str, input: Value) -> Result<Value> {
        let site_id = input["siteId"].as_str().filter(|s| !s.is_empty());
        let limit = input["limit"].as_u64().unwrap_or(500) as usize;
        let value = match action {
            "favourites" => json!(self.list(FAVOURITES_CQL, site_id, limit).await?),
            "watched" => json!(self.list(WATCHED_CQL, site_id, limit).await?),
            "get_pages" => {
                let ids: Vec<String> = input["ids"]
                    .as_array()
                    .ok_or_else(|| Error::invalid_input("ids"))?
                    .iter()
                    .filter_map(|id| id.as_str().map(str::to_owned))
                    .collect();
                json!(self.pages(&ids, site_id).await?)
            }
            "resolve" => {
                let reference = input["reference"]
                    .as_str()
                    .ok_or_else(|| Error::invalid_input("reference"))?;
                json!(self.resolve(reference, site_id).await?)
            }
            "changes" => {
                let ids: Vec<String> = input["ids"]
                    .as_array()
                    .ok_or_else(|| Error::invalid_input("ids"))?
                    .iter()
                    .filter_map(|id| id.as_str().map(str::to_owned))
                    .collect();
                json!(self.changes(&ids, input["since"].as_str(), site_id).await?)
            }
            "watch" | "unwatch" => {
                let id = input["id"].as_str().ok_or_else(|| Error::invalid_input("id"))?;
                self.set_watching(id, action == "watch", site_id).await?;
                json!({ "watching": action == "watch" })
            }
            "search" => {
                let query = input["query"].as_str().unwrap_or_default();
                let limit = input["limit"].as_u64().unwrap_or(25) as usize;
                json!(
                    self.search_text(query, input["space"].as_str(), site_id, limit, input["after"].as_str())
                        .await?
                )
            }
            "page_body" => {
                let id = match &input["id"] {
                    Value::String(id) => id.clone(),
                    Value::Number(id) => id.to_string(),
                    _ => return Err(Error::invalid_input("id")),
                };
                json!(self.page_body(&id, site_id).await?)
            }
            "comment" => {
                let id = match &input["id"] {
                    Value::String(id) => id.clone(),
                    Value::Number(id) => id.to_string(),
                    _ => return Err(Error::invalid_input("id")),
                };
                let body = input["body"].as_str().ok_or_else(|| Error::invalid_input("body"))?;
                self.comment(&id, body, site_id).await?
            }
            "recent" => {
                let limit = input["limit"].as_u64().map_or(tree::RECENT, |l| l as usize);
                json!(self.recent(site_id, limit).await?)
            }
            "spaces" => json!(self.spaces(site_id).await?),
            "page_tree" => {
                let parent = match &input["parentId"] {
                    Value::Number(id) => Some(id.to_string()),
                    other => other.as_str().filter(|p| !p.is_empty()).map(str::to_owned),
                };
                json!(
                    self.page_tree(input["space"].as_str(), parent.as_deref(), site_id)
                        .await?
                )
            }
            "test" => self.test(site_id).await?,
            other => return Err(err!(UnknownAction, other)),
        };
        Ok(value)
    }
}

#[cfg(test)]
mod body_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tree_tests;
