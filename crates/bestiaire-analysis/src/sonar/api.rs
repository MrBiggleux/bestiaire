//! Client de l'API Web de SonarQube (Server, Community Build) et de SonarCloud, par
//! `bestiaire-net` : user agent de l'application, internet public seulement sauf serveur
//! déclaré `localNetwork`, lectures reprises sur 429 / 503 (`Retry-After`), écritures jamais
//! reprises.
//!
//! - Jetons : `Authorization: Bearer` (SonarCloud, SonarQube 10 et plus), ou le jeton en
//!   identifiant d'une authentification `basic` sans mot de passe (SonarQube 9.9 et avant :
//!   [`TokenScheme::Basic`]). Lecture anonyme si le jeton est vide.
//! - Listes en lots : 500 éléments par page (le maximum), le total lu sur la première page,
//!   les suivantes demandées par vagues parallèles, 10 000 au plus (limite de l'API).
//! - Règles gardées en cache par serveur (une règle ne change pas d'une liste à l'autre).
//! - Erreurs codées : celles de `bestiaire-net`, `projectNotFound` / `issueNotFound` pour un
//!   404 sur un projet ou une issue, `taskTimeout`, `unexpectedResponse` ; détail : statut et
//!   message du serveur (`errors[].msg`).

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use bestiaire_net::reqwest::header::{self, HeaderMap};
use bestiaire_net::reqwest::{Method, RequestBuilder, StatusCode, Url};
use bestiaire_net::{ClientConfig, HttpClient, status_code};
use futures_util::future::join_all;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::model::{
    CeTask, Hotspot, HotspotList, HotspotQuery, Issue, IssueList, IssueQuery, QualityGate, RuleDetail, RuleSummary,
    paths,
};
use crate::error::err;
use crate::{Error, ErrorCode, Result};

/// Éléments par page : le maximum de l'API.
const PAGE_SIZE: usize = 500;
/// Éléments que l'API sait rendre au plus (`p × ps ≤ 10 000`).
const MAX_RESULTS: usize = 10_000;
/// Pages demandées en même temps.
const PARALLEL_PAGES: usize = 4;
/// Règles demandées en même temps.
const PARALLEL_RULES: usize = 8;

/// Serveur : SonarQube auto-hébergé, ou SonarCloud.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Flavor {
    #[default]
    Sonarqube,
    Sonarcloud,
}

/// Façon de présenter le jeton.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum TokenScheme {
    /// `Authorization: Bearer <jeton>` : SonarCloud, SonarQube 10 et plus.
    #[default]
    Bearer,
    /// `Authorization: Basic base64(<jeton>:)` : SonarQube 9.9 et avant.
    Basic,
}

/// Serveur configuré par l'utilisateur. Le jeton n'est jamais sérialisé (il vient du trousseau
/// de l'application et ne va pas à l'interface).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SonarServer {
    /// Adresse du serveur, chemin de contexte compris (`https://acme.fr/sonar`).
    pub url: String,
    #[serde(default)]
    pub flavor: Flavor,
    #[serde(default, skip_serializing)]
    pub token: String,
    #[serde(default)]
    pub scheme: TokenScheme,
    /// Organisation (SonarCloud).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub organization: Option<String>,
    /// Serveur du réseau local : protection contre les adresses locales et privées levée.
    #[serde(default)]
    pub local_network: bool,
}

/// Adresse de SonarCloud.
pub const SONARCLOUD_URL: &str = "https://sonarcloud.io";

impl SonarServer {
    /// SonarQube à cette adresse (`https://` ajouté s'il manque, `/` final retiré).
    pub fn sonarqube(url: &str, token: impl Into<String>) -> Result<Self> {
        Ok(Self {
            url: normalize_url(url)?,
            flavor: Flavor::Sonarqube,
            token: token.into(),
            scheme: TokenScheme::Bearer,
            organization: None,
            local_network: false,
        })
    }

    /// SonarCloud, pour une organisation.
    pub fn sonarcloud(organization: &str, token: impl Into<String>) -> Self {
        Self {
            url: SONARCLOUD_URL.into(),
            flavor: Flavor::Sonarcloud,
            token: token.into(),
            scheme: TokenScheme::Bearer,
            organization: Some(organization.trim().to_owned()).filter(|o| !o.is_empty()),
            local_network: false,
        }
    }

    pub fn local_network(mut self, local: bool) -> Self {
        self.local_network = local;
        self
    }

    pub fn scheme(mut self, scheme: TokenScheme) -> Self {
        self.scheme = scheme;
        self
    }

    /// Hôte, sujet des erreurs.
    pub fn label(&self) -> String {
        Url::parse(&self.url)
            .ok()
            .and_then(|u| u.host_str().map(str::to_owned))
            .unwrap_or_else(|| self.url.clone())
    }

    fn cloud_organization(&self) -> Option<&str> {
        (self.flavor == Flavor::Sonarcloud)
            .then_some(self.organization.as_deref())
            .flatten()
    }

    fn authorize(&self, request: RequestBuilder) -> RequestBuilder {
        let token = self.token.trim();
        if token.is_empty() {
            return request;
        }
        match self.scheme {
            TokenScheme::Bearer => request.bearer_auth(token),
            TokenScheme::Basic => request.basic_auth(token, Some("")),
        }
    }
}

/// `sonar.acme.fr/` → `https://sonar.acme.fr` ; protocole autre que `http(s)` ou hôte vide :
/// [`ErrorCode::InvalidUrl`].
fn normalize_url(input: &str) -> Result<String> {
    let trimmed = input.trim().trim_end_matches('/');
    let with_scheme = if trimmed.contains("://") {
        trimmed.to_owned()
    } else {
        format!("https://{trimmed}")
    };
    let url = Url::parse(&with_scheme).map_err(|e| err!(InvalidUrl, input).detail(e))?;
    if !matches!(url.scheme(), "http" | "https") || url.host_str().is_none_or(str::is_empty) {
        return Err(err!(InvalidUrl, input));
    }
    Ok(with_scheme)
}

/// Branche ou pull request analysée ; par défaut, la branche principale.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Target {
    pub branch: Option<String>,
    /// Identifiant de la PR chez l'hébergeur (`42`).
    pub pull_request: Option<String>,
}

impl Target {
    pub fn branch(name: impl Into<String>) -> Self {
        Self {
            branch: Some(name.into()),
            pull_request: None,
        }
    }

    pub fn pull_request(id: impl Into<String>) -> Self {
        Self {
            branch: None,
            pull_request: Some(id.into()),
        }
    }

    fn push(&self, query: &mut Vec<(&'static str, String)>) {
        if let Some(pr) = self.pull_request.as_deref().map(str::trim).filter(|p| !p.is_empty()) {
            query.push(("pullRequest", pr.to_owned()));
        } else if let Some(branch) = self.branch.as_deref().map(str::trim).filter(|b| !b.is_empty()) {
            query.push(("branch", branch.to_owned()));
        }
    }
}

/// Client de l'API Web : un client `bestiaire-net` pour l'internet public, un autre pour les
/// serveurs déclarés du réseau local, et le cache des règles. Les fonctions prennent le serveur
/// à chaque appel.
pub struct SonarClient {
    public: Result<HttpClient>,
    local: Result<HttpClient>,
    rules: Mutex<HashMap<String, RuleDetail>>,
}

impl SonarClient {
    /// `config` : réglages du client HTTP de l'application (user agent, délais, reprises).
    pub fn new(config: ClientConfig) -> Self {
        Self {
            public: config.clone().build().map_err(Error::from),
            local: config.allow_local_network().build().map_err(Error::from),
            rules: Mutex::default(),
        }
    }

    fn client(&self, server: &SonarServer) -> Result<&HttpClient> {
        let client = if server.local_network {
            &self.local
        } else {
            &self.public
        };
        client.as_ref().map_err(Clone::clone)
    }

    /// Requête vers `path` (`api/issues/search`) : réponse (statut 2xx) en texte, ou erreur
    /// codée.
    async fn call(
        &self,
        server: &SonarServer,
        method: Method,
        path: &str,
        query: &[(&str, String)],
        form: Option<&[(&str, String)]>,
    ) -> Result<String> {
        let client = self.client(server)?;
        let mut url =
            Url::parse(&format!("{}/{path}", server.url)).map_err(|e| err!(InvalidUrl, &server.url).detail(e))?;
        if !query.is_empty() {
            url.query_pairs_mut()
                .extend_pairs(query.iter().map(|(k, v)| (*k, v.as_str())));
        }
        let mut request = server
            .authorize(client.request(method, url))
            .header(header::ACCEPT, "application/json");
        if let Some(form) = form {
            let body = url::form_urlencoded::Serializer::new(String::new())
                .extend_pairs(form.iter().map(|(k, v)| (*k, v.as_str())))
                .finish();
            request = request
                .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
                .body(body);
        }
        let response = client
            .send_unchecked(request)
            .await
            .map_err(|e| Error::from(e).subject(server.label()))?;
        let status = response.status();
        let headers = response.headers().clone();
        let text = response.text().await.unwrap_or_default();
        match sonar_error(server, status, &headers, &text) {
            Some(error) => Err(error),
            None => Ok(text),
        }
    }

    async fn get(&self, server: &SonarServer, path: &str, query: &[(&str, String)]) -> Result<Value> {
        let text = self.call(server, Method::GET, path, query, None).await?;
        json(server, &text)
    }

    async fn post(&self, server: &SonarServer, path: &str, form: &[(&str, String)]) -> Result<Value> {
        let text = self.call(server, Method::POST, path, &[], Some(form)).await?;
        // 204 sans corps, selon la version du serveur.
        if text.trim().is_empty() {
            return Ok(Value::Null);
        }
        json(server, &text)
    }

    /// Pages d'une liste : la première, puis les suivantes par vagues parallèles, jusqu'à
    /// `limit` éléments (champ `field` de chaque page). Rend les corps et le total annoncé.
    async fn pages(
        &self,
        server: &SonarServer,
        path: &str,
        query: &[(&'static str, String)],
        field: &str,
        limit: usize,
    ) -> Result<(Vec<Value>, u64)> {
        let limit = limit.clamp(1, MAX_RESULTS);
        let size = limit.min(PAGE_SIZE);
        let page = |n: usize| {
            let mut params = query.to_vec();
            params.push(("p", n.to_string()));
            params.push(("ps", size.to_string()));
            params
        };
        let first = self.get(server, path, &page(1)).await?;
        if !first[field].is_array() {
            return Err(err!(UnexpectedResponse, server.label()).detail(field));
        }
        let total = first["paging"]["total"]
            .as_u64()
            .or_else(|| first["total"].as_u64())
            .unwrap_or(first[field].as_array().map_or(0, Vec::len) as u64);
        let wanted = (total as usize).min(limit);
        let count = wanted.div_ceil(size).max(1);
        let mut bodies = vec![first];
        let numbers: Vec<usize> = (2..=count).collect();
        for wave in numbers.chunks(PARALLEL_PAGES) {
            let replies = join_all(wave.iter().map(|n| {
                let params = page(*n);
                async move { self.get(server, path, &params).await }
            }))
            .await;
            for reply in replies {
                bodies.push(reply?);
            }
        }
        Ok((bodies, total))
    }

    /// Version du serveur (`api/server/version` : `10.7.0.96327`), sans authentification.
    pub async fn version(&self, server: &SonarServer) -> Result<String> {
        let text = self.call(server, Method::GET, "api/server/version", &[], None).await?;
        Ok(text.trim().to_owned())
    }

    /// Jeton valide (`api/authentication/validate`) ; `false` aussi pour une lecture anonyme.
    pub async fn validate(&self, server: &SonarServer) -> Result<bool> {
        let body = self.get(server, "api/authentication/validate", &[]).await?;
        Ok(body["valid"].as_bool().unwrap_or(false))
    }

    /// Issues d'un projet (`api/issues/search`), d'une branche ou d'une PR.
    pub async fn issues(
        &self,
        server: &SonarServer,
        project: &str,
        target: &Target,
        query: &IssueQuery,
    ) -> Result<IssueList> {
        let project = project.trim();
        if project.is_empty() {
            return Err(Error::invalid_input("project"));
        }
        let mut params: Vec<(&'static str, String)> = vec![("componentKeys", project.to_owned())];
        target.push(&mut params);
        if let Some(organization) = server.cloud_organization() {
            params.push(("organization", organization.to_owned()));
        }
        if let Some(resolved) = query.resolved {
            params.push(("resolved", resolved.to_string()));
        }
        for (name, values) in [
            ("statuses", &query.statuses),
            ("issueStatuses", &query.issue_statuses),
            ("types", &query.types),
            ("severities", &query.severities),
            ("impactSeverities", &query.impact_severities),
            ("rules", &query.rules),
            ("tags", &query.tags),
        ] {
            if !values.is_empty() {
                params.push((name, values.join(",")));
            }
        }
        if query.in_new_code_period {
            params.push(("inNewCodePeriod", "true".into()));
        }
        params.push(("additionalFields", "rules,transitions,actions".into()));
        let limit = query.limit.unwrap_or(MAX_RESULTS);
        let (bodies, total) = self
            .pages(server, "api/issues/search", &params, "issues", limit)
            .await
            .map_err(|e| not_found_as(e, ErrorCode::ProjectNotFound, project))?;
        let mut items = Vec::new();
        let mut rules: Vec<RuleSummary> = Vec::new();
        for body in &bodies {
            let paths = paths(body);
            items.extend(array(&body["issues"]).map(|i| Issue::parse(i, &paths)));
            for rule in array(&body["rules"]).filter_map(RuleSummary::parse) {
                if !rules.iter().any(|r| r.key == rule.key) {
                    rules.push(rule);
                }
            }
        }
        items.truncate(limit);
        Ok(IssueList {
            truncated: total > items.len() as u64,
            total,
            items,
            rules,
        })
    }

    /// Hotspots de sécurité d'un projet (`api/hotspots/search`).
    pub async fn hotspots(
        &self,
        server: &SonarServer,
        project: &str,
        target: &Target,
        query: &HotspotQuery,
    ) -> Result<HotspotList> {
        let project = project.trim();
        if project.is_empty() {
            return Err(Error::invalid_input("project"));
        }
        let mut params: Vec<(&'static str, String)> = vec![("projectKey", project.to_owned())];
        target.push(&mut params);
        if let Some(status) = query.status.as_deref().filter(|s| !s.is_empty()) {
            params.push(("status", status.to_owned()));
        }
        if let Some(resolution) = query.resolution.as_deref().filter(|s| !s.is_empty()) {
            params.push(("resolution", resolution.to_owned()));
        }
        if query.in_new_code_period {
            params.push(("inNewCodePeriod", "true".into()));
        }
        let limit = query.limit.unwrap_or(MAX_RESULTS);
        let (bodies, total) = self
            .pages(server, "api/hotspots/search", &params, "hotspots", limit)
            .await
            .map_err(|e| not_found_as(e, ErrorCode::ProjectNotFound, project))?;
        let mut items: Vec<Hotspot> = bodies
            .iter()
            .flat_map(|body| {
                let paths = paths(body);
                array(&body["hotspots"])
                    .map(|h| Hotspot::parse(h, &paths))
                    .collect::<Vec<_>>()
            })
            .collect();
        items.truncate(limit);
        Ok(HotspotList {
            truncated: total > items.len() as u64,
            total,
            items,
        })
    }

    /// Quality gate d'un projet (`api/qualitygates/project_status`).
    pub async fn quality_gate(&self, server: &SonarServer, project: &str, target: &Target) -> Result<QualityGate> {
        let mut params: Vec<(&'static str, String)> = vec![("projectKey", project.trim().to_owned())];
        target.push(&mut params);
        let body = self
            .get(server, "api/qualitygates/project_status", &params)
            .await
            .map_err(|e| not_found_as(e, ErrorCode::ProjectNotFound, project))?;
        if !body["projectStatus"].is_object() {
            return Err(err!(UnexpectedResponse, server.label()).detail("projectStatus"));
        }
        Ok(QualityGate::parse(&body))
    }

    /// Quality gate d'une analyse précise (`analysisId` d'une tâche terminée).
    pub async fn analysis_gate(&self, server: &SonarServer, analysis_id: &str) -> Result<QualityGate> {
        let body = self
            .get(
                server,
                "api/qualitygates/project_status",
                &[("analysisId", analysis_id.trim().to_owned())],
            )
            .await?;
        Ok(QualityGate::parse(&body))
    }

    /// Tâche d'analyse (`api/ce/task`), d'après `ceTaskId` de `report-task.txt`.
    pub async fn task(&self, server: &SonarServer, id: &str) -> Result<CeTask> {
        let body = self.get(server, "api/ce/task", &[("id", id.trim().to_owned())]).await?;
        if !body["task"].is_object() {
            return Err(err!(UnexpectedResponse, server.label()).detail("task"));
        }
        Ok(CeTask::parse(&body))
    }

    /// Attend la fin d'une tâche d'analyse en l'interrogeant toutes les `poll`, `max` au plus :
    /// rend la tâche terminée (réussie, échouée ou annulée : voir `status`) ou
    /// [`ErrorCode::TaskTimeout`]. Abandonner le futur arrête l'attente.
    pub async fn wait_task(&self, server: &SonarServer, id: &str, poll: Duration, max: Duration) -> Result<CeTask> {
        let start = Instant::now();
        loop {
            let task = self.task(server, id).await?;
            if task.status.is_done() {
                return Ok(task);
            }
            if start.elapsed() + poll > max {
                let status = serde_json::to_value(task.status).unwrap_or_default();
                return Err(err!(TaskTimeout, id).detail(status.as_str().unwrap_or_default()));
            }
            tokio::time::sleep(poll).await;
        }
    }

    /// Change l'état d'une issue (`api/issues/do_transition`) : `accept`, `falsepositive`,
    /// `wontfix` (anciens serveurs), `confirm`, `unconfirm`, `reopen`, `resolve`. Rend l'issue
    /// à jour.
    pub async fn transition(&self, server: &SonarServer, issue: &str, transition: &str) -> Result<Issue> {
        let body = self
            .post(
                server,
                "api/issues/do_transition",
                &[
                    ("issue", issue.trim().to_owned()),
                    ("transition", transition.trim().to_owned()),
                ],
            )
            .await
            .map_err(|e| not_found_as(e, ErrorCode::IssueNotFound, issue))?;
        if !body["issue"].is_object() {
            return Err(err!(UnexpectedResponse, server.label()).detail("issue"));
        }
        Ok(Issue::parse(&body["issue"], &paths(&body)))
    }

    /// Assigne une issue (`api/issues/assign`) à un identifiant (`_me` : soi-même) ; `None` :
    /// la désassigne. Rend l'issue à jour si le serveur la donne (selon sa version).
    pub async fn assign(&self, server: &SonarServer, issue: &str, assignee: Option<&str>) -> Result<Option<Issue>> {
        let mut form = vec![("issue", issue.trim().to_owned())];
        if let Some(assignee) = assignee.map(str::trim).filter(|a| !a.is_empty()) {
            form.push(("assignee", assignee.to_owned()));
        }
        let body = self
            .post(server, "api/issues/assign", &form)
            .await
            .map_err(|e| not_found_as(e, ErrorCode::IssueNotFound, issue))?;
        Ok(body["issue"]
            .is_object()
            .then(|| Issue::parse(&body["issue"], &paths(&body))))
    }

    /// Change l'état d'un hotspot (`api/hotspots/change_status`) : `TO_REVIEW`, ou `REVIEWED`
    /// avec `FIXED`, `SAFE` ou `ACKNOWLEDGED`, et un commentaire facultatif.
    pub async fn review_hotspot(
        &self,
        server: &SonarServer,
        hotspot: &str,
        status: &str,
        resolution: Option<&str>,
        comment: Option<&str>,
    ) -> Result<()> {
        let mut form = vec![
            ("hotspot", hotspot.trim().to_owned()),
            ("status", status.trim().to_owned()),
        ];
        if let Some(resolution) = resolution.map(str::trim).filter(|r| !r.is_empty()) {
            form.push(("resolution", resolution.to_owned()));
        }
        if let Some(comment) = comment.map(str::trim).filter(|c| !c.is_empty()) {
            form.push(("comment", comment.to_owned()));
        }
        self.post(server, "api/hotspots/change_status", &form)
            .await
            .map_err(|e| not_found_as(e, ErrorCode::IssueNotFound, hotspot))?;
        Ok(())
    }

    fn cache_key(server: &SonarServer, key: &str) -> String {
        format!(
            "{}|{}|{key}",
            server.url,
            server.organization.as_deref().unwrap_or_default()
        )
    }

    /// Règle (`api/rules/show`), gardée en cache pour ce serveur.
    pub async fn rule(&self, server: &SonarServer, key: &str) -> Result<RuleDetail> {
        let cache_key = Self::cache_key(server, key);
        if let Some(rule) = self.rules.lock().ok().and_then(|r| r.get(&cache_key).cloned()) {
            return Ok(rule);
        }
        let mut params = vec![("key", key.trim().to_owned())];
        if let Some(organization) = server.cloud_organization() {
            params.push(("organization", organization.to_owned()));
        }
        let body = self.get(server, "api/rules/show", &params).await?;
        let rule = RuleDetail::parse(&body).ok_or_else(|| err!(UnexpectedResponse, server.label()).detail("rule"))?;
        if let Ok(mut rules) = self.rules.lock() {
            rules.insert(cache_key, rule.clone());
        }
        Ok(rule)
    }

    /// Plusieurs règles : celles du cache, les autres demandées par vagues parallèles. Une règle
    /// inconnue du serveur (404) est omise.
    pub async fn rules(&self, server: &SonarServer, keys: &[&str]) -> Result<Vec<RuleDetail>> {
        let mut unique: Vec<&str> = Vec::new();
        for key in keys.iter().map(|k| k.trim()).filter(|k| !k.is_empty()) {
            if !unique.contains(&key) {
                unique.push(key);
            }
        }
        let mut found = Vec::new();
        for wave in unique.chunks(PARALLEL_RULES) {
            for result in join_all(wave.iter().map(|key| self.rule(server, key))).await {
                match result {
                    Ok(rule) => found.push(rule),
                    Err(e) if e.code == ErrorCode::NotFound => {}
                    Err(e) => return Err(e),
                }
            }
        }
        Ok(found)
    }
}

fn array(value: &Value) -> impl Iterator<Item = &Value> {
    value.as_array().into_iter().flatten()
}

fn json(server: &SonarServer, text: &str) -> Result<Value> {
    serde_json::from_str(text).map_err(|e| err!(UnexpectedResponse, server.label()).detail(e))
}

/// Erreur codée d'une réponse en échec : code de `bestiaire-net` selon le statut, sujet :
/// le serveur, détail : statut et message (`errors[].msg` de SonarQube).
fn sonar_error(server: &SonarServer, status: StatusCode, headers: &HeaderMap, body: &str) -> Option<Error> {
    let code = status_code(status, headers)?;
    let message = serde_json::from_str::<Value>(body)
        .ok()
        .and_then(|v| {
            let messages: Vec<String> = array(&v["errors"])
                .filter_map(|e| e["msg"].as_str().map(str::to_owned))
                .collect();
            (!messages.is_empty()).then(|| messages.join(" ; "))
        })
        .unwrap_or_else(|| bestiaire_net::api_message(body));
    let mut detail = format!("{} {message}", status.as_u16());
    if let Some(retry_after) = headers.get(header::RETRY_AFTER).and_then(|v| v.to_str().ok()) {
        detail.push_str(&format!(" (retry-after: {retry_after})"));
    }
    Some(
        Error::from(bestiaire_net::Error::new(code))
            .subject(server.label())
            .detail(detail),
    )
}

/// Un 404 précisé : le projet ou l'issue en sujet, le détail gardé.
fn not_found_as(error: Error, code: ErrorCode, subject: &str) -> Error {
    if error.code == ErrorCode::NotFound {
        let mut precise = Error::new(code).subject(subject.trim());
        precise.detail = error.detail;
        precise
    } else {
        error
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serveurs() {
        let server = SonarServer::sonarqube("sonar.acme.fr/", "squ_jeton").unwrap();
        assert_eq!(server.url, "https://sonar.acme.fr");
        assert_eq!(server.label(), "sonar.acme.fr");
        assert_eq!(
            SonarServer::sonarqube("http://acme.fr/sonar/", "").unwrap().url,
            "http://acme.fr/sonar"
        );
        assert_eq!(
            SonarServer::sonarqube("ftp://acme.fr", "").unwrap_err().code,
            ErrorCode::InvalidUrl
        );
        let cloud = SonarServer::sonarcloud("acme", "jeton");
        assert_eq!(cloud.url, SONARCLOUD_URL);
        assert_eq!(cloud.cloud_organization(), Some("acme"));
        // Le jeton ne part jamais avec la configuration.
        let value = serde_json::to_value(&cloud).unwrap();
        assert!(value.get("token").is_none());
        assert_eq!(value["flavor"], "sonarcloud");
        let back: SonarServer = serde_json::from_value(serde_json::json!({ "url": "https://s" })).unwrap();
        assert_eq!((back.flavor, back.scheme), (Flavor::Sonarqube, TokenScheme::Bearer));
    }

    #[test]
    fn cible() {
        let mut query = Vec::new();
        Target::pull_request("42").push(&mut query);
        Target::branch("main").push(&mut query);
        Target::default().push(&mut query);
        assert_eq!(query, [("pullRequest", "42".to_owned()), ("branch", "main".to_owned())]);
    }
}
