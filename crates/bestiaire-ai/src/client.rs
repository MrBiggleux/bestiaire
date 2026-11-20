//! Client HTTP des fournisseurs : requête, reprises sur 429 / 503 / 529 avant le flux, lecture
//! SSE annulable, vérification des clés et listes des modèles.
//!
//! Trois clients `bestiaire-net`, construits avec l'identité de l'application :
//! - `cloud` : Claude, OpenAI, Gemini (internet public seulement, proxy du système) ;
//! - `custom` : point d'accès compatible OpenAI et adresses remplacées (passerelle
//!   d'entreprise) : adresse déclarée par l'utilisateur, réseau local permis, proxy du système ;
//! - `local` : modèle local, sans proxy (un serveur de la machine ou du réseau local se joint
//!   directement, même quand un proxy d'entreprise est configuré pour internet).
//!
//! Délais : pas de délai global sur un flux (une longue réponse n'est pas coupée), mais une
//! attente bornée de la réponse puis entre deux morceaux.

use std::time::Duration;

use bestiaire_net::reqwest::{RequestBuilder, Response, StatusCode};
use bestiaire_net::{AppIdentity, ClientConfig, HttpClient, RetryPolicy};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::cancel::Cancel;
use crate::error::{Error, ErrorCode, Result, err};
use crate::message::{AiText, Prompt, Reply, Request, StopReason, StreamEvent};
use crate::provider::{COPILOT_AUTO, Provider};
use crate::sse::SseDecoder;
use crate::wire::{self, Ctx, Parser};

/// Fournisseur, modèle et adresse d'une demande (réglages de Réglages › IA).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Target {
    #[serde(default)]
    pub provider: Provider,
    /// Modèle (`claude-haiku-5-5`) ; vide : celui du catalogue par défaut.
    #[serde(default)]
    pub model: String,
    /// Adresse d'un modèle local ou d'un point d'accès compatible OpenAI.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub endpoint: Option<String>,
}

impl Target {
    pub fn new(provider: Provider, model: impl Into<String>) -> Self {
        Self {
            provider,
            model: model.into(),
            endpoint: None,
        }
    }

    pub fn endpoint(mut self, endpoint: impl Into<String>) -> Self {
        self.endpoint = Some(endpoint.into());
        self
    }

    /// Modèle demandé, ou celui du catalogue par défaut.
    pub fn model(&self) -> &str {
        match self.model.trim() {
            "" => self.provider.default_model(),
            model => model,
        }
    }
}

/// Délais d'attente d'une réponse en flux.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Timeouts {
    /// Attente de la réponse puis entre deux morceaux : service en ligne.
    pub cloud: Duration,
    /// Attente de la réponse d'un modèle local (chargement en mémoire, lecture d'un long
    /// contexte : plusieurs minutes).
    pub local_first: Duration,
    /// Attente entre deux morceaux d'un modèle local.
    pub local_idle: Duration,
    /// Lecture des listes de modèles et vérification d'une clé.
    pub query: Duration,
}

impl Default for Timeouts {
    fn default() -> Self {
        Self {
            cloud: Duration::from_secs(300),
            local_first: Duration::from_secs(1800),
            local_idle: Duration::from_secs(600),
            query: Duration::from_secs(15),
        }
    }
}

/// Adresses des API, remplaçables (passerelle d'entreprise, faux serveur des tests).
#[derive(Debug, Clone, Default)]
struct Bases {
    anthropic: Option<String>,
    openai: Option<String>,
    gemini: Option<String>,
}

/// Client des fournisseurs d'IA. Bon marché à cloner.
#[derive(Debug, Clone)]
pub struct AiClient {
    cloud: HttpClient,
    custom: HttpClient,
    local: HttpClient,
    retry: RetryPolicy,
    timeouts: Timeouts,
    bases: Bases,
    /// Copilot CLI choisie par l'utilisateur (`None` : cherchée dans le PATH).
    copilot: Option<crate::copilot::Cli>,
}

/// Délai global des clients : jamais atteint en pratique (les attentes sont bornées à part).
const HARD_LIMIT: Duration = Duration::from_secs(4 * 3600);

/// Réponse d'un envoi : flux à lire, échec (statut et corps) ou demande annulée.
enum Sent {
    Ok(Response),
    Failed(u16, String),
    Cancelled,
}

impl AiClient {
    /// Clients construits avec l'identité de l'application (user agent `Nom/version`).
    pub fn new(identity: AppIdentity) -> Result<Self> {
        Self::with_config(identity, |config| config)
    }

    /// Comme [`Self::new`], chaque réglage des trois clients passant d'abord par `customize`
    /// (`ClientConfig::no_proxy` pour les tests contre un faux serveur, délai de connexion…).
    /// Les reprises restent celles de [`Self::with_retry`].
    pub fn with_config(identity: AppIdentity, customize: impl Fn(ClientConfig) -> ClientConfig) -> Result<Self> {
        let config = || customize(ClientConfig::new(identity.clone()).timeout(HARD_LIMIT)).retry(RetryPolicy::NONE);
        Ok(Self {
            cloud: config().build()?,
            custom: config().allow_local_network().build()?,
            local: config()
                .allow_local_network()
                .no_proxy()
                .connect_timeout(Duration::from_secs(5))
                .build()?,
            retry: RetryPolicy::default(),
            timeouts: Timeouts::default(),
            bases: Bases::default(),
            copilot: None,
        })
    }

    /// Nouvelles tentatives sur 429 / 502 / 503 / 504 / 529 avant le début du flux
    /// (`Retry-After` respecté jusqu'à `max_delay`).
    pub fn with_retry(mut self, retry: RetryPolicy) -> Self {
        self.retry = retry;
        self
    }

    pub fn with_timeouts(mut self, timeouts: Timeouts) -> Self {
        self.timeouts = timeouts;
        self
    }

    /// Remplace l'adresse de l'API de Claude, d'OpenAI ou de Gemini (passerelle d'entreprise
    /// déclarée par l'utilisateur, faux serveur des tests) : `https://passerelle/v1`. Sans
    /// effet pour les autres fournisseurs, dont l'adresse vient de la demande.
    pub fn with_base_url(mut self, provider: Provider, url: impl Into<String>) -> Self {
        let url = Some(url.into().trim_end_matches('/').to_string());
        match provider {
            Provider::Anthropic => self.bases.anthropic = url,
            Provider::Openai => self.bases.openai = url,
            Provider::Gemini => self.bases.gemini = url,
            Provider::Copilot | Provider::Local | Provider::Compatible => {}
        }
        self
    }

    /// Copilot CLI à cet emplacement (réglage de l'utilisateur), au lieu de celle du PATH.
    pub fn with_copilot(mut self, cli: crate::copilot::Cli) -> Self {
        self.copilot = Some(cli);
        self
    }

    /// Adresse de l'API d'un fournisseur en ligne et le client qui la joint.
    fn base(&self, provider: Provider) -> (String, &HttpClient) {
        let (custom, default) = match provider {
            Provider::Openai => (&self.bases.openai, wire::openai::API),
            Provider::Gemini => (&self.bases.gemini, wire::gemini::API),
            _ => (&self.bases.anthropic, wire::anthropic::API),
        };
        match custom {
            Some(url) => (url.clone(), &self.custom),
            None => (default.to_string(), &self.cloud),
        }
    }

    /// Client d'un serveur choisi par l'utilisateur.
    fn server(&self, provider: Provider) -> &HttpClient {
        if provider == Provider::Compatible {
            &self.custom
        } else {
            &self.local
        }
    }

    /// Contexte des erreurs d'une demande.
    fn ctx(&self, target: &Target, url: &str) -> Ctx {
        let host = host_of(url);
        let label = if target.provider.needs_endpoint() {
            host.clone()
        } else {
            target.provider.label().to_string()
        };
        Ctx {
            provider: target.provider,
            label,
            host,
            model: target.model().to_string(),
        }
    }

    /// Adresse, client et clé de l'API de transcription d'un fournisseur.
    pub(crate) fn transcription_endpoint(
        &self,
        target: &Target,
        key: Option<&str>,
    ) -> Result<(String, &HttpClient, Option<String>)> {
        let provider = target.provider;
        let key = key.filter(|k| !k.is_empty()).map(str::to_string);
        match provider {
            Provider::Local | Provider::Compatible => {
                let endpoint = local_endpoint(target.endpoint.as_deref())?;
                let url = format!("{endpoint}/audio/transcriptions");
                if provider == Provider::Compatible && key.is_none() {
                    return Err(err!(AiKeyMissing, host_of(&url)));
                }
                Ok((url, self.server(provider), key))
            }
            _ => {
                let key = key.ok_or_else(|| err!(AiKeyMissing, provider.label()))?;
                let (base, client) = self.base(provider);
                Ok((format!("{base}/audio/transcriptions"), client, Some(key)))
            }
        }
    }

    /// Contexte des erreurs d'une transcription (modèle de transcription, pas de discussion).
    pub(crate) fn context(&self, target: &Target, url: &str, model: &str) -> Ctx {
        Ctx {
            model: model.to_string(),
            ..self.ctx(target, url)
        }
    }

    /// Envoie `request` (corps JSON) : reprises sur 429 / 502 / 503 / 504 / 529 selon la
    /// [`RetryPolicy`], annulable à tout moment, attente bornée par `wait`.
    async fn send(
        &self,
        client: &HttpClient,
        mut request: RequestBuilder,
        cancel: &Cancel,
        wait: Duration,
        ctx: &Ctx,
    ) -> Result<Sent> {
        let mut attempt = 1;
        loop {
            let next = request.try_clone();
            let sent = tokio::select! {
                biased;
                _ = cancel.cancelled() => return Ok(Sent::Cancelled),
                sent = tokio::time::timeout(wait, client.send_unchecked(request)) => sent,
            };
            let response = match sent {
                Err(_) => return Err(timeout(ctx)),
                Ok(response) => response.map_err(|e| net_error(ctx, e))?,
            };
            let status = response.status();
            if status.is_success() {
                return Ok(Sent::Ok(response));
            }
            // 529 (Claude saturé) se reprend comme un 503.
            let policy_status = if status.as_u16() == 529 {
                StatusCode::SERVICE_UNAVAILABLE
            } else {
                status
            };
            let delay = self.retry.delay_after(attempt, policy_status, response.headers());
            let code = status.as_u16();
            let body = response.text().await.unwrap_or_default();
            // Quota épuisé (OpenAI) : une nouvelle tentative n'y changerait rien.
            let quota = body.contains("insufficient_quota");
            match (next, delay) {
                (Some(next), Some(delay)) if code != 403 && !quota => {
                    tokio::select! {
                        biased;
                        _ = cancel.cancelled() => return Ok(Sent::Cancelled),
                        _ = tokio::time::sleep(delay) => {}
                    }
                    request = next;
                    attempt += 1;
                }
                _ => return Ok(Sent::Failed(code, body)),
            }
        }
    }

    /// Envoie `request` à `target` en flux : `on_event` reçoit le texte et les appels d'outils
    /// au fur et à mesure. `key` : clé d'API (Claude, OpenAI, Gemini, point d'accès
    /// compatible). Copilot passe par sa CLI (fil à part, à lancer dans un runtime tokio).
    pub async fn stream(
        &self,
        target: &Target,
        key: Option<&str>,
        request: &Request,
        cancel: &Cancel,
        mut on_event: impl FnMut(&StreamEvent) + Send,
    ) -> Result<Reply> {
        let provider = target.provider;
        if !request.tools.is_empty() && !provider.supports_tools() {
            return Err(err!(InvalidInput, "tools").detail(provider.id()));
        }
        if provider == Provider::Copilot {
            return self.stream_copilot(target, request, cancel, on_event).await;
        }
        let model = target.model().to_string();
        if model.is_empty() {
            return Err(err!(AiModelMissing, ""));
        }
        let (client, url, builder, wait, idle) = match provider {
            Provider::Local | Provider::Compatible => {
                let endpoint = local_endpoint(target.endpoint.as_deref())?;
                let url = format!("{endpoint}/chat/completions");
                let client = self.server(provider);
                let mut builder = client.post(&url).json(&wire::chat::body(&model, request));
                if provider == Provider::Compatible {
                    let key = key
                        .filter(|k| !k.is_empty())
                        .ok_or_else(|| err!(AiKeyMissing, host_of(&url)))?;
                    builder = builder.bearer_auth(key);
                }
                let (first, idle) = if provider == Provider::Local {
                    (self.timeouts.local_first, self.timeouts.local_idle)
                } else {
                    (self.timeouts.cloud, self.timeouts.cloud)
                };
                (client, url, builder, first, idle)
            }
            _ => {
                let key = key
                    .filter(|k| !k.is_empty())
                    .ok_or_else(|| err!(AiKeyMissing, provider.label()))?;
                let (base, client) = self.base(provider);
                let (url, builder) = match provider {
                    Provider::Openai => {
                        let url = format!("{base}/responses");
                        let builder = client
                            .post(&url)
                            .bearer_auth(key)
                            .json(&wire::openai::body(&model, request));
                        (url, builder)
                    }
                    Provider::Gemini => {
                        let url = format!("{base}/models/{model}:streamGenerateContent?alt=sse");
                        let builder = client
                            .post(&url)
                            .header("x-goog-api-key", key)
                            .json(&wire::gemini::body(request));
                        (url, builder)
                    }
                    _ => {
                        let url = format!("{base}/messages");
                        let mut builder = client
                            .post(&url)
                            .header("x-api-key", key)
                            .header("anthropic-version", wire::anthropic::VERSION);
                        if wire::anthropic::uses_fallback(&model) {
                            builder = builder.header("anthropic-beta", wire::anthropic::FALLBACK_BETA);
                        }
                        (url, builder.json(&wire::anthropic::body(&model, request)))
                    }
                };
                (client, url, builder, self.timeouts.cloud, self.timeouts.cloud)
            }
        };
        let ctx = self.ctx(target, &url);
        let mut parser: Box<dyn Parser> = match provider {
            Provider::Openai => Box::new(wire::openai::OpenAiParser::new(ctx.clone())),
            Provider::Gemini => Box::new(wire::gemini::GeminiParser::new(ctx.clone())),
            Provider::Local | Provider::Compatible => Box::new(wire::chat::ChatParser::new(ctx.clone())),
            _ => Box::new(wire::anthropic::AnthropicParser::new(ctx.clone())),
        };
        let response = match self.send(client, builder, cancel, wait, &ctx).await? {
            Sent::Ok(response) => response,
            Sent::Failed(status, body) => return Err(wire::http_error(&ctx, status, &body)),
            Sent::Cancelled => return Ok(Reply::cancelled()),
        };
        read_stream(response, parser.as_mut(), cancel, idle, &ctx, &mut on_event).await
    }

    async fn stream_copilot(
        &self,
        target: &Target,
        request: &Request,
        cancel: &Cancel,
        mut on_event: impl FnMut(&StreamEvent) + Send,
    ) -> Result<Reply> {
        let model = target.model().to_string();
        let request = request.clone();
        let task_cancel = cancel.clone();
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<String>();
        let cli = self.copilot.clone();
        let task = tokio::task::spawn_blocking(move || {
            let cli = cli
                .or_else(crate::copilot::Cli::locate)
                .ok_or_else(|| err!(CopilotMissing))?;
            cli.complete(&model, &request, &task_cancel, |text| {
                let _ = tx.send(text.to_string());
            })
        });
        while let Some(text) = rx.recv().await {
            on_event(&StreamEvent::Text { text });
        }
        let text = task.await.map_err(|e| err!(Internal).detail(e))??;
        Ok(Reply {
            text: text.text,
            stop: if text.cancelled {
                StopReason::Cancelled
            } else {
                StopReason::End
            },
            cancelled: text.cancelled,
            ..Reply::default()
        })
    }

    /// Forme courte : une consigne et un message, le texte en flux (`on_text`).
    pub async fn complete(
        &self,
        target: &Target,
        key: Option<&str>,
        prompt: &Prompt,
        cancel: &Cancel,
        mut on_text: impl FnMut(&str) + Send,
    ) -> Result<AiText> {
        let reply = self
            .stream(target, key, &Request::from(prompt), cancel, |event| {
                if let StreamEvent::Text { text } = event {
                    on_text(text);
                }
            })
            .await?;
        Ok(reply.into())
    }

    /// Vérifie une clé (liste des modèles : gratuit, sans rien envoyer d'autre). Le point
    /// d'accès compatible se vérifie par [`Self::models`] à son adresse : sa clé ne part
    /// jamais ailleurs.
    pub async fn check_key(&self, provider: Provider, key: &str) -> Result<()> {
        if !matches!(provider, Provider::Anthropic | Provider::Openai | Provider::Gemini) {
            return Err(err!(InvalidInput, "provider").detail(provider.id()));
        }
        self.query_models(provider, key, true).await.map(|_| ())
    }

    /// Modèles proposés par le service ou le serveur de `target` : sert aussi de test de
    /// connexion (et de la clé). Copilot : `auto` seulement (la CLI choisit).
    pub async fn models(&self, target: &Target, key: Option<&str>) -> Result<Vec<String>> {
        match target.provider {
            Provider::Copilot => Ok(vec![COPILOT_AUTO.to_string()]),
            Provider::Local | Provider::Compatible => {
                let endpoint = local_endpoint(target.endpoint.as_deref())?;
                let key = if target.provider == Provider::Compatible {
                    key
                } else {
                    None
                };
                self.server_models(target.provider, &endpoint, key).await
            }
            provider => {
                let key = key
                    .filter(|k| !k.is_empty())
                    .ok_or_else(|| err!(AiKeyMissing, provider.label()))?;
                self.query_models(provider, key, false).await
            }
        }
    }

    /// Liste des modèles d'un service en ligne (`check` : la première page seulement).
    async fn query_models(&self, provider: Provider, key: &str, check: bool) -> Result<Vec<String>> {
        let (base, client) = self.base(provider);
        let (url, builder) = match provider {
            Provider::Openai => {
                let url = format!("{base}/models");
                (url.clone(), client.get(url).bearer_auth(key))
            }
            Provider::Gemini => {
                let url = format!("{base}/models?pageSize={}", if check { 1 } else { 1000 });
                (url.clone(), client.get(url).header("x-goog-api-key", key))
            }
            _ => {
                let url = format!("{base}/models?limit={}", if check { 1 } else { 1000 });
                let builder = client
                    .get(url.clone())
                    .header("x-api-key", key)
                    .header("anthropic-version", wire::anthropic::VERSION);
                (url, builder)
            }
        };
        let ctx = self.ctx(&Target::new(provider, ""), &url);
        let body = self.query(client, builder, &ctx).await?;
        let mut models: Vec<String> = match provider {
            Provider::Gemini => body["models"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|m| {
                    m["supportedGenerationMethods"]
                        .as_array()
                        .is_none_or(|methods| methods.iter().any(|x| x == "generateContent"))
                })
                .filter_map(|m| m["name"].as_str())
                .map(|name| name.trim_start_matches("models/").to_string())
                .collect(),
            _ => body["data"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|m| m["id"].as_str())
                .map(str::to_string)
                .collect(),
        };
        if provider == Provider::Openai {
            // Modèles qui ne rédigent pas (images, voix, plongements…).
            const OTHERS: [&str; 10] = [
                "embed",
                "tts",
                "whisper",
                "dall-e",
                "moderation",
                "transcribe",
                "image",
                "audio",
                "realtime",
                "search",
            ];
            models.retain(|id| !OTHERS.iter().any(|o| id.contains(o)));
            models.sort();
        }
        Ok(models)
    }

    /// Modèles proposés par un serveur (`GET /models`, triés, sans les modèles de plongement) :
    /// sert aussi de test de connexion (et de la clé, pour un point d'accès compatible).
    pub async fn server_models(&self, provider: Provider, endpoint: &str, key: Option<&str>) -> Result<Vec<String>> {
        let url = format!("{endpoint}/models");
        let client = self.server(provider);
        let mut builder = client.get(&url);
        if let Some(key) = key.filter(|k| !k.is_empty()) {
            builder = builder.bearer_auth(key);
        }
        let target = Target::new(provider, "").endpoint(endpoint);
        let ctx = self.ctx(&target, &url);
        let body = self.query(client, builder, &ctx).await?;
        let mut models: Vec<String> = body["data"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|m| m["id"].as_str())
            // Modèles de plongement (embeddings) : inutiles pour rédiger.
            .filter(|id| !id.to_lowercase().contains("embed"))
            .map(str::to_string)
            .collect();
        models.sort_by_key(|m| m.to_lowercase());
        models.dedup();
        Ok(models)
    }

    /// Lecture JSON (liste des modèles) : mêmes reprises, délai court.
    async fn query(&self, client: &HttpClient, builder: RequestBuilder, ctx: &Ctx) -> Result<Value> {
        let never = Cancel::new();
        match self.send(client, builder, &never, self.timeouts.query, ctx).await? {
            Sent::Ok(response) => {
                let text = tokio::time::timeout(self.timeouts.query, response.text())
                    .await
                    .map_err(|_| timeout(ctx))?
                    .map_err(|e| net_error(ctx, bestiaire_net::net_error(e)))?;
                serde_json::from_str(&text)
                    .map_err(|e| err!(AiProvider, ctx.host.clone()).detail(format!("réponse illisible : {e}")))
            }
            Sent::Failed(status, body) => Err(wire::http_error(ctx, status, &body)),
            Sent::Cancelled => Err(err!(Internal)),
        }
    }
}

/// Lit un flux SSE jusqu'au bout, à l'annulation ou à la première erreur.
async fn read_stream(
    mut response: Response,
    parser: &mut dyn Parser,
    cancel: &Cancel,
    idle: Duration,
    ctx: &Ctx,
    on_event: &mut (dyn FnMut(&StreamEvent) + Send),
) -> Result<Reply> {
    let mut reply = Reply::default();
    let mut decoder = SseDecoder::default();
    let mut events = Vec::new();
    let mut deliver = |events: &mut Vec<StreamEvent>, reply: &mut Reply| {
        for event in events.drain(..) {
            match &event {
                StreamEvent::Text { text } => reply.text.push_str(text),
                StreamEvent::ToolCall(call) => reply.tool_calls.push(call.clone()),
                StreamEvent::ToolCallStart { .. } => {}
            }
            on_event(&event);
        }
    };
    loop {
        let chunk = tokio::select! {
            biased;
            _ = cancel.cancelled() => {
                reply.cancelled = true;
                reply.stop = StopReason::Cancelled;
                reply.usage = parser.state().usage;
                return Ok(reply);
            }
            chunk = tokio::time::timeout(idle, response.chunk()) => chunk,
        };
        let chunk = match chunk {
            Err(_) => return Err(timeout(ctx)),
            Ok(chunk) => chunk.map_err(|e| net_error(ctx, bestiaire_net::net_error(e)))?,
        };
        let Some(bytes) = chunk else {
            break;
        };
        for event in decoder.push(&bytes) {
            parser.event(&event, &mut events)?;
        }
        deliver(&mut events, &mut reply);
    }
    if let Some(event) = decoder.finish() {
        parser.event(&event, &mut events)?;
    }
    parser.finish(&mut events)?;
    deliver(&mut events, &mut reply);
    let state = parser.state();
    // Claude, OpenAI et Gemini signalent la fin de leur réponse : un flux coupé avant est une
    // coupure du réseau, pas une réponse complète. Un serveur local peut finir sans rien dire.
    if !state.done && !ctx.provider.needs_endpoint() {
        return Err(err!(Network, ctx.host.clone()).detail("flux interrompu"));
    }
    reply.stop = state.stop.unwrap_or_default();
    reply.usage = state.usage;
    Ok(reply)
}

/// Adresse de l'API d'un serveur, sans `/` final (`http://localhost:1234/v1`).
pub fn local_endpoint(endpoint: Option<&str>) -> Result<String> {
    let endpoint = endpoint.unwrap_or_default().trim().trim_end_matches('/');
    let valid = ["http://", "https://"]
        .iter()
        .any(|scheme| endpoint.len() > scheme.len() && endpoint.starts_with(scheme));
    if !valid || endpoint.contains(char::is_whitespace) {
        return Err(err!(AiServerUnreachable, endpoint).detail("adresse http(s) attendue"));
    }
    Ok(endpoint.to_string())
}

/// Hôte (et port) d'une adresse, sujet des erreurs.
fn host_of(url: &str) -> String {
    let rest = url.split_once("://").map(|(_, r)| r).unwrap_or(url);
    rest.split(['/', '?']).next().unwrap_or(rest).to_string()
}

pub(crate) fn timeout_error(ctx: &Ctx) -> Error {
    timeout(ctx)
}

pub(crate) fn network_error(ctx: &Ctx, e: bestiaire_net::Error) -> Error {
    net_error(ctx, e)
}

fn timeout(ctx: &Ctx) -> Error {
    err!(Timeout, ctx.host.clone())
}

/// Erreur de transport : serveur choisi par l'utilisateur injoignable, ou réseau.
fn net_error(ctx: &Ctx, e: bestiaire_net::Error) -> Error {
    let error = Error::from(e);
    match error.code {
        ErrorCode::Network if ctx.provider.needs_endpoint() => Error {
            code: ErrorCode::AiServerUnreachable,
            subject: Some(ctx.host.clone()),
            detail: error.detail,
        },
        ErrorCode::Network | ErrorCode::Timeout => Error {
            subject: Some(ctx.host.clone()),
            ..error
        },
        _ => error,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adresse_d_un_serveur() {
        assert_eq!(
            local_endpoint(Some(" http://localhost:1234/v1/ ")).unwrap(),
            "http://localhost:1234/v1"
        );
        for bad in [
            None,
            Some(""),
            Some("localhost:1234"),
            Some("http://"),
            Some("file:///x"),
        ] {
            assert_eq!(local_endpoint(bad).unwrap_err().code, ErrorCode::AiServerUnreachable);
        }
        assert_eq!(host_of("https://api.mistral.ai/v1/chat/completions"), "api.mistral.ai");
        assert_eq!(host_of("http://127.0.0.1:8080/v1"), "127.0.0.1:8080");
    }

    #[test]
    fn modele_par_defaut() {
        assert_eq!(Target::new(Provider::Openai, " ").model(), "gpt-6-luna");
        assert_eq!(Target::new(Provider::Openai, "gpt-6-astra").model(), "gpt-6-astra");
        assert_eq!(Target::new(Provider::Local, "").model(), "");
        let target: Target =
            serde_json::from_str(r#"{"provider":"local","model":"qwen3","endpoint":"http://x/v1"}"#).unwrap();
        assert_eq!(target.endpoint.as_deref(), Some("http://x/v1"));
    }
}
