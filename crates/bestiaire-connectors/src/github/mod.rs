//! Connecteur GitHub (github.com et GitHub Enterprise Server) : dépôts, issues, pull
//! requests avec revues et vérifications, revue de PR, GitHub Actions (exécutions, jobs,
//! journaux), Projects v2, GitHub Advanced Security (alertes code scanning, secret scanning et
//! Dependabot, envoi SARIF : [`CodeScanningAlert`], [`SecurityAlert`]).
//!
//! Deux façons de s'en servir :
//!
//! - [`GitHubApi`] : fonctions typées qui prennent le compte à chaque appel
//!   ([`GitHubAccount`]), pour une application qui garde ses propres comptes (Gitsune) ;
//! - [`GitHubConnector`] : connecteur du registre (comptes dans ses réglages, actions en
//!   JSON exposables à l'IA, connexion par code qui enregistre le compte), pour Baku et Inkoi.
//!
//! Authentification : jeton d'accès personnel (classique ou à granularité fine) ou jeton
//! OAuth obtenu par la connexion par code ([`device`], sans secret client sur le poste ;
//! identifiant client propre à chaque application). Lecture anonyme des dépôts publics
//! possible (REST seulement). Diagnostic des droits : [`scopes`] (portées manquantes, nature
//! du jeton) et erreurs `missingScope` / `ssoRequired`.
//!
//! Réseau : client `bestiaire-net` (user agent de l'application, reprises sur 429 / 502 /
//! 503 / 504 et limites secondaires selon `Retry-After`, internet public seulement sauf
//! compte déclaré `localNetwork`) ; pagination par l'en-tête `Link` (pages parallèles quand
//! leur nombre est connu) et par curseurs GraphQL ; lots GraphQL à alias (titres de
//! plusieurs numéros, PR de plusieurs dépôts) : jamais une requête par ligne.
//!
//! Repris de Gitsune ae9906a (`src-tauri/src/providers/{mod,github,github_issues,
//! github_review,github_org,my_prs}.rs`, `accounts.rs`), découplé de `gitsune_core` (erreurs,
//! `Account`, `HostedRepo`). Nouveau : connexion par code, limites de débit, Actions, tests
//! contre un faux serveur HTTP. Corriger ici, puis monter le sous-module.

mod account;
mod actions;
pub mod device;
mod http;
mod issues;
mod projects;
mod pulls;
mod refs;
mod repos;
mod review;
pub mod scopes;
mod security;
mod stats;
pub(crate) mod util;

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, RwLock};

use async_trait::async_trait;
use bestiaire_net::ClientConfig;
use bestiaire_net::reqwest::Url;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use tokio::sync::Notify;

pub use account::{GITHUB_COM, GitHubAccount, GitHubAuth, GitHubConfig, normalize_host};
pub use actions::{
    Artifact, ArtifactList, JobLog, JobStep, MAX_LOG_BYTES, RunFilter, RunList, WorkflowJob, WorkflowRun,
    parse_artifact,
};
pub use device::{AccessToken, DeviceCode, DevicePoll};
pub use http::{API_VERSION, GitHubApi, Graphql, GraphqlError, RateLimit, graphql_error, parse_link, required_scope};
pub use issues::{
    Issue, IssueComment, IssueDetail, IssueLabel, IssueList, IssueMeta, IssueQuery, IssueState, IssueStateReason,
    IssueTitle, IssueUpdate, IssueUser, LinkedPullRequest, MAX_SEARCH, MAX_TITLES, NewIssue, SEARCH_LIMIT,
};
pub use projects::{
    IssueProjectItem, ProjectBoard, ProjectField, ProjectFieldKind, ProjectItem, ProjectItemKind, ProjectItemMove,
    ProjectLayout, ProjectOption, ProjectSummary, ProjectView, READ_PROJECT, WRITE_PROJECT,
};
pub use pulls::{
    CheckRun, CheckState, CommitPullRequest, MAX_PR_OWNERS, MyPullRequests, PrFilter, PullRequest, PullRequestLists,
    PullRequestTotals, RepoFailure, RepoPullRequest, RepoPullRequests, ReviewState, Reviewer, is_sha,
};
pub use refs::{GitHubRef, parse_reference, reference_from_url};
pub use repos::{
    MAX_OVERVIEW, OVERVIEW_LIMIT, RepoRef, Repository, RepositoryList, RepositoryOverview, RepositoryOverviewList,
    safe_name,
};
pub use review::{
    DiffSide, FileViewed, NewReviewComment, PrComment, PrDetail, PrEvent, PrFile, PrThread, ReviewEvent,
    ReviewFeatures, ReviewSubmission,
};
pub use scopes::{AccountCheck, DEFAULT_SCOPES, TokenKind, missing_scopes, token_kind};
pub use security::{
    AlertInstance, AlertKind, AlertLocation, AlertQuery, AlertRule, AlertSeverity, AlertTool, AlertUpdate,
    CodeScanningAlert, CodeScanningAlertList, DependencyChange, DependencyReview, DependencyVulnerability,
    DismissReason, MAX_ALERT_PAGES, SarifReceipt, SarifStatus, SarifUpload, SecurityAlert, SecurityAlertList,
    encode_sarif, parse_code_scanning_alert, parse_dependency_change, parse_instance,
};
pub use stats::{
    ContributionCounts, ContributorStats, ContributorSummary, MAX_STATS_CONTRIBUTORS, MAX_STATS_WEEKS, STATS_WEEKS,
    WeekActivity,
};
pub use util::UnixTime;

use crate::error::err;
use crate::{ActionSpec, Connector, ConnectorManifest, ConnectorUpdates, Error, Permission, Result};

/// Connexion par code en cours : le compte visé, l'application OAuth, le code et de quoi
/// l'annuler.
struct PendingLogin {
    account: GitHubAccount,
    /// Compte déjà configuré (sinon : ajouté à la réussite).
    existing: bool,
    client_id: String,
    code: DeviceCode,
    cancel: Arc<Notify>,
}

pub struct GitHubConnector {
    manifest: ConnectorManifest,
    api: GitHubApi,
    config: RwLock<GitHubConfig>,
    /// Application OAuth de la connexion par code (identifiant public, propre à l'application).
    client_id: Option<String>,
    /// Portées demandées à la connexion et vérifiées par `test`.
    scopes: Vec<String>,
    logins: Mutex<HashMap<String, PendingLogin>>,
    next_login: AtomicU64,
    /// Configuration changée par une connexion, à enregistrer par l'application.
    updated: Mutex<Option<Value>>,
}

/// Action du manifeste : schéma objet avec ses propriétés et celles qui sont requises.
fn action(id: &str, title: &str, description: &str, required: &[&str], properties: Value) -> ActionSpec {
    ActionSpec::new(
        id,
        title,
        description,
        json!({ "type": "object", "required": required, "properties": properties }),
    )
}

impl GitHubConnector {
    /// `client` : réglages du client HTTP de l'application (user agent, délais).
    pub fn new(client: ClientConfig) -> Self {
        let account =
            json!({ "type": "string", "description": "Identifiant du compte ; le premier compte par défaut" });
        let repo = json!({ "type": "string", "description": "Dépôt : propriétaire/nom" });
        let number = json!({ "type": "integer", "minimum": 1 });
        let text = json!({ "type": "string" });
        let strings = json!({ "type": "array", "items": { "type": "string" } });
        let id = json!({ "type": "integer", "minimum": 1 });
        let actions = vec![
            action(
                "test",
                "Tester le compte",
                "Vérifie le jeton : profil, portées manquantes, limite de débit",
                &[],
                json!({ "accountId": account }),
            ),
            action(
                "rate_limit",
                "Limites de débit",
                "Limites de débit de chaque ressource (core, graphql, search)",
                &[],
                json!({ "accountId": account }),
            ),
            action(
                "login_start",
                "Connexion par code",
                "Demande un code à entrer sur la page de GitHub (OAuth device flow) ; à suivre de login_wait",
                &[],
                json!({ "accountId": account, "host": text, "name": text, "localNetwork": { "type": "boolean" } }),
            ),
            action(
                "login_wait",
                "Attendre la connexion",
                "Attend que l'utilisateur entre le code, puis enregistre le compte",
                &["flowId"],
                json!({ "flowId": text }),
            ),
            action(
                "login_cancel",
                "Annuler la connexion",
                "Abandonne une connexion par code en cours",
                &["flowId"],
                json!({ "flowId": text }),
            ),
            action(
                "repositories",
                "Dépôts",
                "Dépôts accessibles au compte, les plus récemment modifiés d'abord",
                &[],
                json!({ "accountId": account }),
            ),
            action(
                "repository_overview",
                "Vue d'ensemble des dépôts",
                "Dépôts du compte et de ses organisations : description, langage, dernière activité, issues et PR ouvertes (GraphQL, une requête par page)",
                &[],
                json!({ "accountId": account, "limit": { "type": "integer", "minimum": 1, "maximum": MAX_OVERVIEW } }),
            ),
            action(
                "contributor_stats",
                "Statistiques d'une personne",
                "Commits, lignes ajoutées et supprimées par semaine, PR ouvertes, fusionnées et relues, issues ouvertes et fermées d'une personne sur un dépôt (computing : GitHub calcule encore, réessayer plus tard)",
                &["repo"],
                json!({ "accountId": account, "repo": repo, "login": text, "weeks": { "type": "integer", "minimum": 1, "maximum": MAX_STATS_WEEKS } }),
            ),
            action(
                "repository",
                "Dépôt",
                "Détails d'un dépôt",
                &["repo"],
                json!({ "accountId": account, "repo": repo }),
            ),
            action(
                "resolve",
                "Référence",
                "Titre et état d'une issue ou d'une PR à partir de #42, owner/repo#42 ou d'une adresse GitHub",
                &["reference"],
                json!({ "accountId": account, "reference": text, "repo": repo }),
            ),
            action(
                "issues",
                "Issues",
                "Issues d'un dépôt (les 50 plus récentes, 1 000 au plus avec limit) selon l'état, les étiquettes, la personne assignée, le jalon, un texte",
                &["repo"],
                json!({ "accountId": account, "repo": repo, "state": { "enum": ["open", "closed", "all"] }, "labels": strings, "assignedToMe": { "type": "boolean" }, "createdByMe": { "type": "boolean" }, "assignee": text, "milestone": text, "search": text, "limit": { "type": "integer", "minimum": 1, "maximum": MAX_SEARCH } }),
            ),
            action(
                "issue",
                "Issue",
                "Détail d'une issue : corps, commentaires, PR liées, projets",
                &["repo", "number"],
                json!({ "accountId": account, "repo": repo, "number": number }),
            ),
            action(
                "issue_titles",
                "Titres",
                "Titres et états de plusieurs issues ou PR en une requête",
                &["repo", "numbers"],
                json!({ "accountId": account, "repo": repo, "numbers": { "type": "array", "items": number, "maxItems": MAX_TITLES } }),
            ),
            action(
                "issue_meta",
                "Étiquettes et personnes",
                "Étiquettes du dépôt et personnes assignables",
                &["repo"],
                json!({ "accountId": account, "repo": repo }),
            ),
            action(
                "create_issue",
                "Créer une issue",
                "Crée une issue (écriture)",
                &["repo", "title"],
                json!({ "accountId": account, "repo": repo, "title": text, "body": text, "labels": strings, "assignees": strings }),
            ),
            action(
                "update_issue",
                "Modifier une issue",
                "Modifie le titre, le corps, l'état, les étiquettes ou les personnes d'une issue (écriture)",
                &["repo", "number"],
                json!({ "accountId": account, "repo": repo, "number": number, "title": text, "body": text, "state": { "enum": ["open", "closed"] }, "stateReason": { "enum": ["completed", "not-planned", "reopened", "duplicate"] }, "labels": strings, "assignees": strings }),
            ),
            action(
                "comment_issue",
                "Commenter",
                "Commente une issue ou la conversation d'une PR (écriture)",
                &["repo", "number", "body"],
                json!({ "accountId": account, "repo": repo, "number": number, "body": text }),
            ),
            action(
                "pull_requests",
                "Pull requests",
                "PR d'un dépôt avec revues et vérifications, les 50 plus récentes",
                &["repo"],
                json!({ "accountId": account, "repo": repo, "state": { "enum": ["open", "closed", "all"] } }),
            ),
            action(
                "open_pull_requests",
                "PR de plusieurs dépôts",
                "PR ouvertes de plusieurs dépôts en requêtes groupées",
                &["repos"],
                json!({ "accountId": account, "repos": strings }),
            ),
            action(
                "pull_request_lists",
                "Listes de PR",
                "PR ouvertes : les vôtres, à relire, assignées et celles des dépôts des propriétaires suivis (une recherche par liste, une requête)",
                &[],
                json!({ "accountId": account, "owners": { "type": "array", "items": text, "maxItems": MAX_PR_OWNERS } }),
            ),
            action(
                "my_pull_requests",
                "Mes PR",
                "Vos PR ouvertes et celles dont la relecture vous est demandée",
                &[],
                json!({ "accountId": account }),
            ),
            action(
                "commit_pull_request",
                "PR d'un commit",
                "PR qui a apporté un commit",
                &["repo", "sha"],
                json!({ "accountId": account, "repo": repo, "sha": text }),
            ),
            action(
                "pull_request",
                "Pull request",
                "Détail d'une PR pour la revue : conversation, fils, fichiers et patchs",
                &["repo", "number"],
                json!({ "accountId": account, "repo": repo, "number": number }),
            ),
            action(
                "set_file_viewed",
                "Fichier vu",
                "Marque un fichier d'une PR comme vu ou non (écriture)",
                &["pullRequestId", "path", "viewed"],
                json!({ "accountId": account, "pullRequestId": text, "path": text, "viewed": { "type": "boolean" } }),
            ),
            action(
                "submit_review",
                "Envoyer la revue",
                "Envoie une revue : commentaire, approbation ou demande de changements, avec des commentaires de ligne (écriture)",
                &["repo", "number", "review"],
                json!({ "accountId": account, "repo": repo, "number": number, "review": { "type": "object", "required": ["event", "commitId"], "properties": { "event": { "enum": ["comment", "approve", "request-changes"] }, "body": text, "commitId": text, "comments": { "type": "array", "items": { "type": "object", "required": ["path", "line", "body"], "properties": { "path": text, "line": number, "startLine": number, "side": { "enum": ["left", "right"] }, "body": text } } } } } }),
            ),
            action(
                "reply_thread",
                "Répondre",
                "Répond dans un fil de revue (écriture)",
                &["threadId", "body"],
                json!({ "accountId": account, "threadId": text, "body": text }),
            ),
            action(
                "resolve_thread",
                "Résoudre",
                "Résout ou rouvre un fil de revue (écriture)",
                &["threadId", "resolved"],
                json!({ "accountId": account, "threadId": text, "resolved": { "type": "boolean" } }),
            ),
            action(
                "comment_pull_request",
                "Commenter la PR",
                "Commente la conversation d'une PR (écriture)",
                &["repo", "number", "body"],
                json!({ "accountId": account, "repo": repo, "number": number, "body": text }),
            ),
            action(
                "workflow_runs",
                "Exécutions",
                "Exécutions GitHub Actions d'un dépôt ou d'un workflow, les plus récentes d'abord",
                &["repo"],
                json!({ "accountId": account, "repo": repo, "workflow": text, "branch": text, "event": text, "status": text, "actor": text, "headSha": text, "limit": { "type": "integer", "maximum": 1000 } }),
            ),
            action(
                "workflow_run",
                "Exécution",
                "Détail d'une exécution",
                &["repo", "runId"],
                json!({ "accountId": account, "repo": repo, "runId": id }),
            ),
            action(
                "run_jobs",
                "Jobs",
                "Jobs d'une exécution et leurs étapes",
                &["repo", "runId"],
                json!({ "accountId": account, "repo": repo, "runId": id }),
            ),
            action(
                "job_log",
                "Journal d'un job",
                "Journal texte d'un job (fin gardée au-delà de 32 Mo)",
                &["repo", "jobId"],
                json!({ "accountId": account, "repo": repo, "jobId": id }),
            ),
            action(
                "security_alerts",
                "Alertes de sécurité",
                "Résumé des alertes d'un type (code-scanning, secret-scanning, dependabot) : sévérité normalisée, titre, emplacement",
                &["repo", "kind"],
                json!({ "accountId": account, "repo": repo, "kind": { "enum": ["code-scanning", "secret-scanning", "dependabot"] }, "state": text, "ref": text, "toolName": text, "severity": text, "maxPages": { "type": "integer", "minimum": 1, "maximum": MAX_ALERT_PAGES } }),
            ),
            action(
                "code_scanning_alerts",
                "Alertes code scanning",
                "Alertes code scanning d'un dépôt : règle, outil, dernière occurrence, état",
                &["repo"],
                json!({ "accountId": account, "repo": repo, "state": { "enum": ["open", "dismissed", "fixed"] }, "ref": text, "toolName": text, "severity": text, "maxPages": { "type": "integer", "minimum": 1, "maximum": MAX_ALERT_PAGES } }),
            ),
            action(
                "code_scanning_alert",
                "Alerte code scanning",
                "Détail d'une alerte code scanning, aide de la règle comprise",
                &["repo", "number"],
                json!({ "accountId": account, "repo": repo, "number": number }),
            ),
            action(
                "code_scanning_instances",
                "Occurrences",
                "Occurrences d'une alerte code scanning par référence et par analyse",
                &["repo", "number"],
                json!({ "accountId": account, "repo": repo, "number": number, "ref": text }),
            ),
            action(
                "update_code_scanning_alert",
                "Écarter ou rouvrir",
                "Écarte une alerte code scanning avec une raison, ou la rouvre (écriture)",
                &["repo", "number", "state"],
                json!({ "accountId": account, "repo": repo, "number": number, "state": { "enum": ["open", "dismissed"] }, "dismissedReason": { "enum": ["false-positive", "wont-fix", "used-in-tests"] }, "dismissedComment": text }),
            ),
            action(
                "upload_sarif",
                "Envoyer un SARIF",
                "Envoie les résultats d'une analyse (SARIF) vers code scanning (écriture)",
                &["repo", "commitSha", "ref", "sarif"],
                json!({ "accountId": account, "repo": repo, "commitSha": text, "ref": text, "sarif": { "type": "string", "description": "Contenu du fichier SARIF" }, "toolName": text, "checkoutUri": text, "startedAt": text }),
            ),
            action(
                "sarif_status",
                "Traitement du SARIF",
                "État du traitement d'un envoi SARIF (pending, complete, failed) et ses erreurs",
                &["repo", "sarifId"],
                json!({ "accountId": account, "repo": repo, "sarifId": text }),
            ),
            action(
                "projects",
                "Projets",
                "Projets (v2) du dépôt et de son propriétaire",
                &["repo"],
                json!({ "accountId": account, "repo": repo }),
            ),
            action(
                "account_projects",
                "Projets du compte",
                "Projets (v2) du compte et de ses organisations",
                &[],
                json!({ "accountId": account }),
            ),
            action(
                "project_board",
                "Tableau",
                "Champs, vues enregistrées, colonnes et éléments d'un projet",
                &["projectId"],
                json!({ "accountId": account, "projectId": text }),
            ),
            action(
                "move_project_item",
                "Déplacer",
                "Change la colonne d'un élément de projet : option d'un champ à choix unique ou itération (écriture)",
                &["projectId", "itemId", "fieldId"],
                json!({ "accountId": account, "projectId": text, "itemId": text, "fieldId": text, "optionId": text, "iterationId": text }),
            ),
            action(
                "add_to_project",
                "Ajouter au projet",
                "Ajoute une issue ou une PR à un projet (écriture)",
                &["projectId", "contentId"],
                json!({ "accountId": account, "projectId": text, "contentId": text }),
            ),
        ];
        Self {
            manifest: ConnectorManifest {
                id: "github".into(),
                name: "GitHub".into(),
                version: env!("CARGO_PKG_VERSION").into(),
                description:
                    "Issues, pull requests, revues, GitHub Actions, projets et alertes de sécurité de GitHub (ou GitHub Enterprise Server)"
                        .into(),
                permissions: vec![Permission::Network {
                    hosts: vec!["github.com".into(), "api.github.com".into(), "*".into()],
                }],
                actions,
                credentials_from: None,
            },
            api: GitHubApi::new(client),
            config: RwLock::new(GitHubConfig::default()),
            client_id: None,
            scopes: DEFAULT_SCOPES.iter().map(|s| (*s).to_owned()).collect(),
            logins: Mutex::default(),
            next_login: AtomicU64::new(1),
            updated: Mutex::default(),
        }
    }

    /// Identifiant client de l'application OAuth de la connexion par code (public, sans
    /// secret) ; un compte GHES peut avoir le sien (`oauthClientId`).
    pub fn with_oauth_client_id(mut self, client_id: impl Into<String>) -> Self {
        self.client_id = Some(client_id.into()).filter(|c| !c.trim().is_empty());
        self
    }

    /// Portées demandées à la connexion et vérifiées par `test` ([`DEFAULT_SCOPES`] par défaut).
    pub fn with_scopes(mut self, scopes: &[&str]) -> Self {
        self.scopes = scopes.iter().map(|s| (*s).to_owned()).collect();
        self
    }

    /// Fonctions typées, pour un appel que les actions ne couvrent pas.
    pub fn api(&self) -> &GitHubApi {
        &self.api
    }

    pub fn accounts(&self) -> Vec<GitHubAccount> {
        self.config.read().map(|c| c.accounts.clone()).unwrap_or_default()
    }

    /// Compte demandé, ou le premier configuré.
    pub fn account(&self, id: Option<&str>) -> Result<GitHubAccount> {
        let accounts = self.accounts();
        let account = match id {
            Some(id) => accounts.iter().find(|a| a.id == id),
            None => accounts.first(),
        };
        account.cloned().ok_or_else(|| match id {
            Some(id) if !accounts.is_empty() => err!(UnknownSite, id),
            _ => err!(NoSite, "github"),
        })
    }

    fn scopes(&self) -> Vec<&str> {
        self.scopes.iter().map(String::as_str).collect()
    }

    /// Commence une connexion par code pour un compte existant (`account_id`) ou un nouveau
    /// compte de `host`.
    pub async fn login_start(&self, input: &Value) -> Result<Value> {
        let existing = input["accountId"].as_str().filter(|s| !s.is_empty());
        let account = match existing {
            Some(id) => self.account(Some(id))?,
            None => {
                let mut account = GitHubAccount::new(input["host"].as_str().unwrap_or_default(), GitHubAuth::None)?
                    .local_network(input["localNetwork"].as_bool().unwrap_or(false));
                account.name = input["name"].as_str().unwrap_or_default().trim().to_owned();
                account.oauth_client_id = input["oauthClientId"]
                    .as_str()
                    .map(str::to_owned)
                    .filter(|c| !c.is_empty());
                account
            }
        };
        let client_id = account
            .oauth_client_id
            .clone()
            .or_else(|| self.client_id.clone())
            .ok_or_else(|| Error::invalid_input("clientId"))?;
        let code = self.api.device_start(&account, &client_id, &self.scopes()).await?;
        let flow_id = format!("login-{}", self.next_login.fetch_add(1, Ordering::Relaxed));
        let shown = json!({
            "flowId": flow_id,
            "userCode": code.user_code,
            "verificationUri": code.verification_uri,
            "expiresIn": code.expires_in,
            "interval": code.interval,
        });
        let pending = PendingLogin {
            account,
            existing: existing.is_some(),
            client_id,
            code,
            cancel: Arc::new(Notify::new()),
        };
        self.logins
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .insert(flow_id, pending);
        Ok(shown)
    }

    /// Attend l'autorisation, vérifie le compte et l'enregistre (jeton OAuth) : la nouvelle
    /// configuration est rendue par `take_updates`. Rend le compte (sans jeton) et sa
    /// vérification.
    pub async fn login_wait(&self, flow_id: &str) -> Result<Value> {
        let (mut account, existing, client_id, code, cancel) = {
            let logins = self.logins.lock().unwrap_or_else(|p| p.into_inner());
            let login = logins
                .get(flow_id)
                .ok_or_else(|| Error::invalid_input("flowId").detail(flow_id))?;
            (
                login.account.clone(),
                login.existing,
                login.client_id.clone(),
                login.code.clone(),
                login.cancel.clone(),
            )
        };
        let result = self.api.device_wait(&account, &client_id, &code, Some(&cancel)).await;
        self.logins.lock().unwrap_or_else(|p| p.into_inner()).remove(flow_id);
        let token = result?;
        account.auth = GitHubAuth::Oauth {
            token: token.token,
            scopes: token.scopes,
        };
        let check = self.api.check(&account, &self.scopes()).await?;
        account.login = Some(check.login.clone()).filter(|l| !l.is_empty());

        let stored = {
            let mut config = self.config.write().unwrap_or_else(|p| p.into_inner());
            if existing {
                if let Some(slot) = config.accounts.iter_mut().find(|a| a.id == account.id) {
                    *slot = account.clone();
                }
            } else {
                // Même compte reconnecté : remplacé ; sinon ajouté.
                let same = |a: &GitHubAccount| a.host == account.host && a.login == account.login;
                match config.accounts.iter_mut().find(|a| same(a)) {
                    Some(slot) => {
                        account.id = slot.id.clone();
                        if account.name.is_empty() {
                            account.name = slot.name.clone();
                        }
                        *slot = account.clone();
                    }
                    None => {
                        account.id = format!("{}-{}", account.host_name(), check.login);
                        config.accounts.push(account.clone());
                    }
                }
                let next = GitHubConfig::from_input(serde_json::to_value(&*config).unwrap_or_default(), &config)?;
                *config = next;
            }
            serde_json::to_value(&*config).map_err(|e| Error::invalid_input("accounts").detail(e))?
        };
        *self.updated.lock().unwrap_or_else(|p| p.into_inner()) = Some(stored);
        let redacted = GitHubConfig {
            accounts: self.account(Some(&account.id)).into_iter().collect(),
        }
        .redacted();
        Ok(json!({ "account": redacted["accounts"][0], "check": check }))
    }

    /// Abandonne une connexion par code : `login_wait` rend `cancelled`.
    pub fn login_cancel(&self, flow_id: &str) {
        if let Some(login) = self.logins.lock().unwrap_or_else(|p| p.into_inner()).get(flow_id) {
            login.cancel.notify_one();
        }
    }

    /// Compte d'une adresse GitHub : celui dont l'hôte correspond (github.com par défaut).
    fn account_for_url(&self, url: &Url) -> Result<GitHubAccount> {
        let host = match url.port() {
            Some(port) => format!("{}:{port}", url.host_str().unwrap_or_default()),
            None => url.host_str().unwrap_or_default().to_owned(),
        }
        .to_ascii_lowercase();
        self.accounts()
            .into_iter()
            .find(|a| a.host_name() == host || (a.is_dotcom() && host == "www.github.com"))
            .ok_or_else(|| err!(SiteNotConfigured, host))
    }

    /// Titre et état d'une issue ou d'une PR désignée par `#42`, `owner/repo#42` ou une
    /// adresse ; `repo` : dépôt des références sans dépôt.
    pub async fn resolve(&self, reference: &str, repo: Option<&str>, account_id: Option<&str>) -> Result<Value> {
        let reference = reference.trim();
        let (parsed, account) = match Url::parse(reference) {
            Ok(url) if matches!(url.scheme(), "http" | "https") => {
                let parsed = reference_from_url(&url).ok_or_else(|| err!(UnrecognizedUrl, reference))?;
                (parsed, self.account_for_url(&url)?)
            }
            _ => (
                parse_reference(reference).ok_or_else(|| err!(InvalidReference, reference))?,
                self.account(account_id)?,
            ),
        };
        let default_repo = || -> Result<RepoRef> { RepoRef::parse(repo.ok_or_else(|| Error::invalid_input("repo"))?) };
        let (target, number) = match &parsed {
            GitHubRef::Issue { repo, number } | GitHubRef::PullRequest { repo, number } => {
                (repo.clone().map_or_else(default_repo, Ok)?, *number)
            }
            // Commit, exécution : la référence lue suffit (pas de titre à chercher).
            _ => return Ok(json!({ "reference": parsed, "title": null })),
        };
        let title = self
            .api
            .issue_titles(&account, &target, &[number])
            .await?
            .into_iter()
            .next()
            .ok_or_else(|| err!(IssueNotFound, target.number(number)))?;
        Ok(json!({ "reference": parsed, "title": title }))
    }
}

/// Paramètre `name` lu dans l'entrée d'une action.
fn param<T: DeserializeOwned>(input: &Value, name: &str) -> Result<T> {
    serde_json::from_value(input[name].clone()).map_err(|e| Error::invalid_input(name).detail(e))
}

/// Entrée entière lue comme un type (filtres, modifications).
fn whole<T: DeserializeOwned>(input: &Value, name: &str) -> Result<T> {
    serde_json::from_value(input.clone()).map_err(|e| Error::invalid_input(name).detail(e))
}

fn to_json<T: serde::Serialize>(value: T) -> Value {
    serde_json::to_value(value).unwrap_or_default()
}

#[async_trait]
impl Connector for GitHubConnector {
    fn manifest(&self) -> &ConnectorManifest {
        &self.manifest
    }

    fn config(&self) -> Option<Value> {
        Some(self.config.read().map(|c| c.redacted()).unwrap_or_default())
    }

    fn configure(&self, input: Value) -> Result<Value> {
        let mut current = self.config.write().unwrap_or_else(|p| p.into_inner());
        let next = GitHubConfig::from_input(input, &current)?;
        let stored = serde_json::to_value(&next).map_err(|e| Error::invalid_input("accounts").detail(e))?;
        *current = next;
        Ok(stored)
    }

    fn take_updates(&self) -> ConnectorUpdates {
        ConnectorUpdates {
            config: self.updated.lock().unwrap_or_else(|p| p.into_inner()).take(),
            cache: None,
        }
    }

    async fn invoke(&self, action: &str, input: Value) -> Result<Value> {
        let account_id = input["accountId"].as_str().filter(|s| !s.is_empty());
        let string = |name: &str| -> Result<String> {
            input[name]
                .as_str()
                .filter(|s| !s.trim().is_empty())
                .map(str::to_owned)
                .ok_or_else(|| Error::invalid_input(name))
        };
        let number = |name: &str| {
            input[name]
                .as_u64()
                .filter(|n| *n > 0)
                .ok_or_else(|| Error::invalid_input(name))
        };
        let repo = || RepoRef::parse(&string("repo")?);
        // Actions sans compte configuré.
        match action {
            "login_start" => return self.login_start(&input).await,
            "login_wait" => return self.login_wait(&string("flowId")?).await,
            "login_cancel" => {
                self.login_cancel(&string("flowId")?);
                return Ok(Value::Null);
            }
            "resolve" => {
                return self
                    .resolve(&string("reference")?, input["repo"].as_str(), account_id)
                    .await;
            }
            _ => {}
        }
        if !self.manifest.actions.iter().any(|a| a.id == action) {
            return Err(err!(UnknownAction, action));
        }
        let account = self.account(account_id)?;
        let api = &self.api;
        let value = match action {
            "test" => to_json(api.check(&account, &self.scopes()).await?),
            "rate_limit" => to_json(api.rate_limits(&account).await?),
            "repositories" => to_json(api.repositories(&account).await?),
            "repository_overview" => {
                let limit = input["limit"].as_u64().map(|l| l.min(u64::from(MAX_OVERVIEW)) as u32);
                to_json(api.repository_overview(&account, limit).await?)
            }
            "repository" => to_json(api.repository(&account, &repo()?).await?),
            "contributor_stats" => {
                let weeks = input["weeks"]
                    .as_u64()
                    .map(|w| w.min(u64::from(MAX_STATS_WEEKS)) as u32);
                let login = input["login"].as_str().filter(|l| !l.is_empty());
                to_json(api.contributor_stats(&account, &repo()?, login, weeks).await?)
            }
            "issues" => to_json(
                api.issues(&account, &repo()?, &whole::<IssueQuery>(&input, "query")?)
                    .await?,
            ),
            "issue" => to_json(api.issue(&account, &repo()?, number("number")?).await?),
            "issue_titles" => {
                let numbers: Vec<u64> = param(&input, "numbers")?;
                to_json(api.issue_titles(&account, &repo()?, &numbers).await?)
            }
            "issue_meta" => to_json(api.issue_meta(&account, &repo()?).await?),
            "create_issue" => to_json(
                api.create_issue(&account, &repo()?, &whole::<NewIssue>(&input, "issue")?)
                    .await?,
            ),
            "update_issue" => {
                let update: IssueUpdate = whole(&input, "update")?;
                to_json(api.update_issue(&account, &repo()?, number("number")?, &update).await?)
            }
            "comment_issue" => to_json(
                api.comment_issue(&account, &repo()?, number("number")?, &string("body")?)
                    .await?,
            ),
            "pull_requests" => {
                let filter: PrFilter = if input["state"].is_null() {
                    PrFilter::Open
                } else {
                    param(&input, "state")?
                };
                to_json(api.pull_requests(&account, &repo()?, filter).await?)
            }
            "open_pull_requests" => {
                let names: Vec<String> = param(&input, "repos")?;
                let repos = names.iter().map(|r| RepoRef::parse(r)).collect::<Result<Vec<_>>>()?;
                to_json(api.open_pull_requests(&account, &repos).await?)
            }
            "my_pull_requests" => to_json(api.my_pull_requests(&account).await?),
            "pull_request_lists" => {
                let owners: Vec<String> = input
                    .get("owners")
                    .and_then(Value::as_array)
                    .map(|o| o.iter().filter_map(|v| v.as_str().map(str::to_owned)).collect())
                    .unwrap_or_default();
                to_json(api.pull_request_lists(&account, &owners).await?)
            }
            "commit_pull_request" => to_json(api.commit_pull_request(&account, &repo()?, &string("sha")?).await?),
            "pull_request" => to_json(api.pull_request(&account, &repo()?, number("number")?).await?),
            "set_file_viewed" => {
                let viewed: bool = param(&input, "viewed")?;
                api.set_file_viewed(&account, &string("pullRequestId")?, &string("path")?, viewed)
                    .await?;
                Value::Null
            }
            "submit_review" => {
                let review: ReviewSubmission = param(&input, "review")?;
                api.submit_review(&account, &repo()?, number("number")?, &review)
                    .await?;
                Value::Null
            }
            "reply_thread" => to_json(
                api.reply_thread(&account, &string("threadId")?, &string("body")?)
                    .await?,
            ),
            "resolve_thread" => {
                let resolved: bool = param(&input, "resolved")?;
                json!({ "resolved": api.resolve_thread(&account, &string("threadId")?, resolved).await? })
            }
            "comment_pull_request" => to_json(
                api.comment_pull_request(&account, &repo()?, number("number")?, &string("body")?)
                    .await?,
            ),
            "workflow_runs" => to_json(
                api.workflow_runs(&account, &repo()?, &whole::<RunFilter>(&input, "filter")?)
                    .await?,
            ),
            "workflow_run" => to_json(api.workflow_run(&account, &repo()?, number("runId")?).await?),
            "run_jobs" => to_json(api.run_jobs(&account, &repo()?, number("runId")?).await?),
            "job_log" => to_json(api.job_log(&account, &repo()?, number("jobId")?).await?),
            "security_alerts" => {
                let kind: AlertKind = param(&input, "kind")?;
                to_json(
                    api.security_alerts(&account, &repo()?, kind, &whole::<AlertQuery>(&input, "query")?)
                        .await?,
                )
            }
            "code_scanning_alerts" => to_json(
                api.code_scanning_alerts(&account, &repo()?, &whole::<AlertQuery>(&input, "query")?)
                    .await?,
            ),
            "code_scanning_alert" => to_json(api.code_scanning_alert(&account, &repo()?, number("number")?).await?),
            "code_scanning_instances" => to_json(
                api.code_scanning_instances(&account, &repo()?, number("number")?, input["ref"].as_str())
                    .await?,
            ),
            "update_code_scanning_alert" => {
                let update: AlertUpdate = whole(&input, "update")?;
                to_json(
                    api.update_code_scanning_alert(&account, &repo()?, number("number")?, &update)
                        .await?,
                )
            }
            "upload_sarif" => {
                let optional = |name: &str| input[name].as_str().map(str::to_owned);
                let upload = SarifUpload {
                    commit_sha: string("commitSha")?,
                    reference: string("ref")?,
                    sarif: string("sarif")?.into_bytes(),
                    tool_name: optional("toolName"),
                    checkout_uri: optional("checkoutUri"),
                    started_at: optional("startedAt"),
                };
                to_json(api.upload_sarif(&account, &repo()?, &upload).await?)
            }
            "sarif_status" => to_json(api.sarif_status(&account, &repo()?, &string("sarifId")?).await?),
            "projects" => to_json(api.projects(&account, &repo()?).await?),
            "account_projects" => to_json(api.account_projects(&account).await?),
            "project_board" => to_json(api.project_board(&account, &string("projectId")?).await?),
            "move_project_item" => {
                api.move_project_item(&account, &whole::<ProjectItemMove>(&input, "move")?)
                    .await?;
                Value::Null
            }
            "add_to_project" => {
                json!({ "itemId": api.add_to_project(&account, &string("projectId")?, &string("contentId")?).await? })
            }
            other => return Err(err!(UnknownAction, other)),
        };
        Ok(value)
    }
}

#[cfg(test)]
mod tests;
