//! Fournisseurs de bout en bout contre un faux serveur local : flux SSE enregistrés (par
//! morceaux, au milieu des caractères), appels d'outils sur deux tours, erreurs, reprises sur
//! 429 / 529, annulation en plein flux et pendant l'attente, flux coupé, délais, listes des
//! modèles, service complet (trousseau, règle du poste), GitHub Copilot CLI simulée.

mod mock;

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use bestiaire_ai::{
    Ai, AiClient, AppIdentity, Cancel, Effort, ErrorCode, Message, Policy, Prompt, Provider, Reply, Request,
    RetryPolicy, SecretStore, StopReason, StreamEvent, Target, Timeouts, Tool, ToolResult,
};
use bestiaire_secrets::MemoryStore;
use mock::{Reply as R, serve};
use serde_json::json;

const ANTHROPIC_TEXT: &str = include_str!("../fixtures/anthropic/text.sse");
const ANTHROPIC_TOOL: &str = include_str!("../fixtures/anthropic/tool.sse");
const ANTHROPIC_OVERLOADED: &str = include_str!("../fixtures/anthropic/overloaded.sse");
const OPENAI_TEXT: &str = include_str!("../fixtures/openai/text.sse");
const OPENAI_TOOL: &str = include_str!("../fixtures/openai/tool.sse");
const GEMINI_TEXT: &str = include_str!("../fixtures/gemini/text.sse");
const GEMINI_TOOL: &str = include_str!("../fixtures/gemini/tool.sse");
const CHAT_TEXT: &str = include_str!("../fixtures/chat/text.sse");
const CHAT_TOOL: &str = include_str!("../fixtures/chat/tool.sse");

/// Reprises rapides pour les tests.
const FAST: RetryPolicy = RetryPolicy {
    max_attempts: 3,
    base_delay: Duration::from_millis(5),
    max_delay: Duration::from_secs(5),
};

const GAP: Duration = Duration::from_millis(2);

/// Client sans proxy, dont les trois API en ligne pointent vers le faux serveur.
fn client(base: &str) -> AiClient {
    AiClient::with_config(AppIdentity::new("Bestiaire", "1.2.3"), |c| c.no_proxy())
        .unwrap()
        .with_retry(FAST)
        .with_base_url(Provider::Anthropic, format!("{base}/v1"))
        .with_base_url(Provider::Openai, format!("{base}/v1"))
        .with_base_url(Provider::Gemini, format!("{base}/v1beta"))
}

/// Envoie une demande, rend la réponse et les évènements reçus.
async fn stream(
    client: &AiClient,
    target: &Target,
    key: Option<&str>,
    request: &Request,
) -> (bestiaire_ai::Result<Reply>, Vec<StreamEvent>) {
    let mut events = Vec::new();
    let reply = client
        .stream(target, key, request, &Cancel::new(), |e| events.push(e.clone()))
        .await;
    (reply, events)
}

fn texts(events: &[StreamEvent]) -> Vec<String> {
    events
        .iter()
        .filter_map(|e| match e {
            StreamEvent::Text { text } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

fn read_file_tool() -> Tool {
    Tool {
        name: "read_file".into(),
        description: "Lit un fichier du dépôt".into(),
        input_schema: json!({
            "type": "object",
            "properties": { "path": { "type": "string" } },
            "required": ["path"],
        }),
    }
}

/* ── Claude ─────────────────────────────────────────────────────────────── */

#[tokio::test]
async fn claude_texte_en_morceaux() {
    let (base, log) = serve(vec![("POST /v1/messages", vec![R::sse(ANTHROPIC_TEXT, 7, GAP)])]).await;
    let client = client(&base);
    let prompt = Prompt::new("Tu rédiges.", "diff").effort(Effort::Low);
    let target = Target::new(Provider::Anthropic, "claude-opus-5-5");
    let (reply, events) = stream(&client, &target, Some("sk-ant-test"), &Request::from(&prompt)).await;
    let reply = reply.unwrap();
    assert_eq!(reply.text, "feat: ajoute la recherche accentuée");
    assert_eq!(texts(&events).concat(), reply.text);
    assert_eq!(reply.stop, StopReason::End);
    assert_eq!(reply.usage.unwrap().output_tokens, 9);
    let seen = &log.lock().unwrap()[0];
    assert_eq!(seen.header("x-api-key"), Some("sk-ant-test"));
    assert_eq!(seen.header("anthropic-version"), Some("2026-10-21"));
    assert_eq!(seen.header("anthropic-beta"), Some("server-side-fallback-2026-07-01"));
    assert_eq!(seen.header("user-agent"), Some("Bestiaire/1.2.3"));
    assert_eq!(seen.json()["output_config"]["effort"], "low");
    assert_eq!(seen.json()["fallbacks"], "default");
}

#[tokio::test]
async fn claude_appel_d_outil_sur_deux_tours() {
    let (base, log) = serve(vec![(
        "POST /v1/messages",
        vec![R::sse(ANTHROPIC_TOOL, 11, GAP), R::sse(ANTHROPIC_TEXT, 64, GAP)],
    )])
    .await;
    let client = client(&base);
    let target = Target::new(Provider::Anthropic, "claude-sonnet-5-5");
    let mut request = Request::from(&Prompt::new("Tu aides.", "Que fait main.rs ?"));
    request.tools.push(read_file_tool());
    let (reply, events) = stream(&client, &target, Some("k"), &request).await;
    let reply = reply.unwrap();
    assert_eq!(reply.stop, StopReason::ToolUse);
    assert_eq!(reply.tool_calls.len(), 1);
    assert_eq!(reply.tool_calls[0].arguments["path"], "src/main.rs");
    assert!(
        events
            .iter()
            .any(|e| matches!(e, StreamEvent::ToolCallStart { name, .. } if name == "read_file"))
    );

    // Second tour : la réponse et le résultat de l'outil.
    request.messages.push(reply.message());
    request.messages.push(Message::tool_results([ToolResult {
        id: reply.tool_calls[0].id.clone(),
        name: "read_file".into(),
        content: "fn main() {}".into(),
        is_error: false,
    }]));
    let (second, _) = stream(&client, &target, Some("k"), &request).await;
    assert_eq!(second.unwrap().stop, StopReason::End);
    let body = log.lock().unwrap()[1].json();
    assert_eq!(body["tools"][0]["name"], "read_file");
    assert_eq!(body["messages"][1]["content"][1]["type"], "tool_use");
    assert_eq!(body["messages"][1]["content"][1]["input"]["lines"], json!([1, 40]));
    assert_eq!(body["messages"][2]["content"][0]["type"], "tool_result");
    assert_eq!(body["messages"][2]["content"][0]["tool_use_id"], "toolu_01");
}

#[tokio::test]
async fn claude_erreur_en_plein_flux() {
    let (base, _) = serve(vec![("POST /v1/messages", vec![R::sse(ANTHROPIC_OVERLOADED, 50, GAP)])]).await;
    let mut events = Vec::new();
    let error = client(&base)
        .stream(
            &Target::new(Provider::Anthropic, ""),
            Some("k"),
            &Request::from(&Prompt::new("s", "u")),
            &Cancel::new(),
            |e| events.push(e.clone()),
        )
        .await
        .unwrap_err();
    assert_eq!(
        (error.code, error.subject.as_deref()),
        (ErrorCode::AiBusy, Some("Claude"))
    );
    // Le début était arrivé à l'interface.
    assert_eq!(texts(&events), ["Le début"]);
}

#[tokio::test]
async fn reprise_apres_429_et_529() {
    let (base, log) = serve(vec![(
        "POST /v1/messages",
        vec![
            R::json(
                429,
                r#"{"type":"error","error":{"type":"rate_limit_error","message":"slow down"}}"#,
            )
            .header("retry-after", "0"),
            R::json(
                529,
                r#"{"type":"error","error":{"type":"overloaded_error","message":"Overloaded"}}"#,
            ),
            R::sse(ANTHROPIC_TEXT, 200, GAP),
        ],
    )])
    .await;
    let text = client(&base)
        .complete(
            &Target::new(Provider::Anthropic, ""),
            Some("k"),
            &Prompt::new("s", "u"),
            &Cancel::new(),
            |_| {},
        )
        .await
        .unwrap();
    assert_eq!(text.text, "feat: ajoute la recherche accentuée");
    assert_eq!(log.lock().unwrap().len(), 3);
}

#[tokio::test]
async fn limites_epuisees_et_cle_refusee() {
    let (base, log) = serve(vec![
        (
            "POST /v1/messages",
            vec![R::json(429, r#"{"type":"error","error":{"type":"rate_limit_error","message":"slow down"}}"#)],
        ),
        (
            "POST /v1/responses",
            vec![
                R::json(
                    429,
                    r#"{"error":{"message":"You exceeded your current quota","type":"insufficient_quota","code":"insufficient_quota"}}"#,
                ),
                R::json(401, r#"{"error":{"message":"Incorrect API key provided","code":"invalid_api_key"}}"#),
            ],
        ),
    ])
    .await;
    let client = client(&base);
    let request = Request::from(&Prompt::new("s", "u"));
    // Trois tentatives, puis l'erreur.
    let (reply, _) = stream(&client, &Target::new(Provider::Anthropic, ""), Some("k"), &request).await;
    assert_eq!(reply.unwrap_err().code, ErrorCode::AiBusy);
    assert_eq!(log.lock().unwrap().len(), 3);
    // Quota épuisé : aucune nouvelle tentative.
    let (reply, _) = stream(&client, &Target::new(Provider::Openai, ""), Some("k"), &request).await;
    let error = reply.unwrap_err();
    assert_eq!(
        (error.code, error.subject.as_deref()),
        (ErrorCode::AiBusy, Some("OpenAI"))
    );
    assert_eq!(log.lock().unwrap().len(), 4);
    let (reply, _) = stream(&client, &Target::new(Provider::Openai, ""), Some("k"), &request).await;
    assert_eq!(reply.unwrap_err().code, ErrorCode::AiKeyRejected);
    assert_eq!(log.lock().unwrap().len(), 5);
    // Sans clé : rien n'est envoyé.
    let (reply, _) = stream(&client, &Target::new(Provider::Gemini, ""), None, &request).await;
    assert_eq!(reply.unwrap_err().code, ErrorCode::AiKeyMissing);
    assert_eq!(log.lock().unwrap().len(), 5);
}

/* ── Annulation, coupure, délais ────────────────────────────────────────── */

#[tokio::test]
async fn annulation_en_plein_flux() {
    let first = "event: message_start\ndata: {\"type\":\"message_start\",\"message\":{\"usage\":{\"input_tokens\":5}}}\n\nevent: content_block_delta\ndata: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"text_delta\",\"text\":\"Début \"}}\n\n";
    let late = "event: content_block_delta\ndata: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"text_delta\",\"text\":\"trop tard\"}}\n\n";
    let (base, _) = serve(vec![(
        "POST /v1/messages",
        vec![R::sse_parts(vec![
            (Duration::ZERO, first),
            (Duration::from_secs(30), late),
        ])],
    )])
    .await;
    let client = client(&base);
    let cancel = Cancel::new();
    let started = Instant::now();
    let seen = Arc::new(Mutex::new(Vec::new()));
    let reply = {
        let cancel_on_text = cancel.clone();
        let seen = seen.clone();
        client
            .stream(
                &Target::new(Provider::Anthropic, ""),
                Some("k"),
                &Request::from(&Prompt::new("s", "u")),
                &cancel,
                move |e| {
                    seen.lock().unwrap().push(e.clone());
                    // L'utilisateur arrête dès le premier morceau.
                    cancel_on_text.cancel();
                },
            )
            .await
            .unwrap()
    };
    assert!(reply.cancelled);
    assert_eq!(reply.stop, StopReason::Cancelled);
    assert_eq!(reply.text, "Début ");
    assert!(started.elapsed() < Duration::from_secs(5), "{:?}", started.elapsed());
}

#[tokio::test]
async fn annulation_pendant_l_attente() {
    // Modèle local qui se charge en mémoire : rien pendant longtemps.
    let (base, _) = serve(vec![(
        "POST /v1/chat/completions",
        vec![R::sse(CHAT_TEXT, 64, GAP).after(Duration::from_secs(30))],
    )])
    .await;
    let client = client(&base);
    let cancel = Cancel::new();
    let stop = cancel.clone();
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(100)).await;
        stop.cancel();
    });
    let started = Instant::now();
    let target = Target::new(Provider::Local, "qwen3-8b").endpoint(format!("{base}/v1"));
    let reply = client
        .stream(&target, None, &Request::from(&Prompt::new("s", "u")), &cancel, |_| {})
        .await
        .unwrap();
    assert!(reply.cancelled && reply.text.is_empty());
    assert!(started.elapsed() < Duration::from_secs(5));
}

#[tokio::test]
async fn flux_coupe_et_service_muet() {
    // Connexion fermée avant `message_stop` : coupure, pas réponse complète.
    let cut = &ANTHROPIC_TEXT[..ANTHROPIC_TEXT.find("event: message_delta").unwrap()];
    let (base, _) = serve(vec![
        ("POST /v1/messages", vec![R::sse(cut, 32, GAP)]),
        (
            "POST /v1/responses",
            vec![R::sse(OPENAI_TEXT, 64, GAP).after(Duration::from_secs(30))],
        ),
    ])
    .await;
    let request = Request::from(&Prompt::new("s", "u"));
    let client = client(&base).with_timeouts(Timeouts {
        cloud: Duration::from_millis(300),
        ..Timeouts::default()
    });
    let (reply, events) = stream(&client, &Target::new(Provider::Anthropic, ""), Some("k"), &request).await;
    let error = reply.unwrap_err();
    assert_eq!(error.code, ErrorCode::Network);
    assert_eq!(error.detail.as_deref(), Some("flux interrompu"));
    assert_eq!(texts(&events).concat(), "feat: ajoute la recherche accentuée");
    let (reply, _) = stream(&client, &Target::new(Provider::Openai, ""), Some("k"), &request).await;
    assert_eq!(reply.unwrap_err().code, ErrorCode::Timeout);
}

/* ── OpenAI et Gemini ───────────────────────────────────────────────────── */

#[tokio::test]
async fn openai_texte_et_outil() {
    let (base, log) = serve(vec![(
        "POST /v1/responses",
        vec![R::sse(OPENAI_TEXT, 9, GAP), R::sse(OPENAI_TOOL, 13, GAP)],
    )])
    .await;
    let client = client(&base);
    let target = Target::new(Provider::Openai, "gpt-6-luna");
    let (reply, _) = stream(
        &client,
        &target,
        Some("sk-test"),
        &Request::from(&Prompt::new("s", "u")),
    )
    .await;
    assert_eq!(reply.unwrap().text, "Hi there, voilà.");
    let mut request = Request::from(&Prompt::new("s", "Erreurs ?"));
    request.tools.push(read_file_tool());
    let (reply, _) = stream(&client, &target, Some("sk-test"), &request).await;
    let reply = reply.unwrap();
    assert_eq!(reply.stop, StopReason::ToolUse);
    assert_eq!(reply.tool_calls[0].id, "call_8xY");
    let log = log.lock().unwrap();
    assert_eq!(log[0].header("authorization"), Some("Bearer sk-test"));
    assert_eq!(log[0].json()["store"], false);
    assert_eq!(log[1].json()["tools"][0]["type"], "function");
}

#[tokio::test]
async fn gemini_texte_et_fonction() {
    let path = "POST /v1beta/models/gemini-3.8-flash:streamGenerateContent?alt=sse";
    let (base, log) = serve(vec![(
        path,
        vec![R::sse(GEMINI_TEXT, 17, GAP), R::sse(GEMINI_TOOL, 17, GAP)],
    )])
    .await;
    let client = client(&base);
    let target = Target::new(Provider::Gemini, "gemini-3.8-flash");
    let (reply, _) = stream(
        &client,
        &target,
        Some("AIza-test"),
        &Request::from(&Prompt::new("s", "u")),
    )
    .await;
    assert_eq!(reply.unwrap().text, "feat: ajoute l'export CSV");
    let mut request = Request::from(&Prompt::new("s", "u"));
    request.tools.push(read_file_tool());
    let (reply, _) = stream(&client, &target, Some("AIza-test"), &request).await;
    let reply = reply.unwrap();
    assert_eq!(reply.tool_calls[0].signature.as_deref(), Some("CiQB0e2Kb3Z"));
    let log = log.lock().unwrap();
    assert_eq!(log[0].header("x-goog-api-key"), Some("AIza-test"));
    assert_eq!(log[1].line, path);
}

/* ── Modèle local et point d'accès compatible ───────────────────────────── */

#[tokio::test]
async fn modele_local_et_point_d_acces_compatible() {
    let (base, log) = serve(vec![
        (
            "POST /v1/chat/completions",
            vec![R::sse(CHAT_TEXT, 5, GAP), R::sse(CHAT_TOOL, 23, GAP)],
        ),
        (
            "GET /v1/models",
            vec![R::json(
                200,
                r#"{"data":[{"id":"qwen3-8b"},{"id":"Gemma-3"},{"id":"nomic-embed-text"}]}"#,
            )],
        ),
    ])
    .await;
    let client = client(&base);
    let local = Target::new(Provider::Local, "qwen3-8b").endpoint(format!("{base}/v1/"));
    assert_eq!(client.models(&local, None).await.unwrap(), ["Gemma-3", "qwen3-8b"]);
    let (reply, events) = stream(&client, &local, None, &Request::from(&Prompt::new("s", "u"))).await;
    assert_eq!(reply.unwrap().text, "fix: corrige la reprise");
    assert!(texts(&events).len() >= 2);
    let compatible = Target::new(Provider::Compatible, "mistral-small").endpoint(format!("{base}/v1"));
    let mut request = Request::from(&Prompt::new("s", "u"));
    request.tools.push(read_file_tool());
    let (reply, _) = stream(&client, &compatible, Some("cle-perso"), &request).await;
    let reply = reply.unwrap();
    assert_eq!(reply.tool_calls.len(), 2);
    // Point d'accès compatible sans clé : refusé avant l'envoi.
    let (reply, _) = stream(&client, &compatible, None, &request).await;
    assert_eq!(reply.unwrap_err().code, ErrorCode::AiKeyMissing);
    let log = log.lock().unwrap();
    assert_eq!(log.len(), 3);
    assert_eq!(log[1].header("authorization"), None);
    assert_eq!(log[2].header("authorization"), Some("Bearer cle-perso"));
    assert_eq!(log[2].json()["tools"][0]["function"]["name"], "read_file");
}

#[tokio::test]
async fn serveur_arrete_et_modele_absent() {
    let (base, _) = serve(vec![(
        "POST /v1/chat/completions",
        vec![R::json(
            404,
            r#"{"error":{"message":"model \"qwen3\" not found, try pulling it first"}}"#,
        )],
    )])
    .await;
    let client = client(&base);
    let target = Target::new(Provider::Local, "qwen3").endpoint(format!("{base}/v1"));
    let (reply, _) = stream(&client, &target, None, &Request::from(&Prompt::new("s", "u"))).await;
    let error = reply.unwrap_err();
    assert_eq!(
        (error.code, error.subject.as_deref()),
        (ErrorCode::AiModelMissing, Some("qwen3"))
    );
    // Plus personne n'écoute : serveur injoignable.
    let closed = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let gone = format!("http://{}/v1", closed.local_addr().unwrap());
    drop(closed);
    let target = Target::new(Provider::Local, "qwen3").endpoint(gone);
    let error = client.models(&target, None).await.unwrap_err();
    assert_eq!(error.code, ErrorCode::AiServerUnreachable);
}

/* ── Listes des modèles et clés ─────────────────────────────────────────── */

#[tokio::test]
async fn listes_des_modeles() {
    let (base, log) = serve(vec![
        (
            "GET /v1/models?limit=1000",
            vec![R::json(200, r#"{"data":[{"id":"claude-opus-5-5"},{"id":"claude-haiku-5-5"}],"has_more":false}"#)],
        ),
        ("GET /v1/models?limit=1", vec![R::json(200, r#"{"data":[{"id":"claude-opus-5-5"}]}"#)]),
        (
            "GET /v1/models",
            vec![R::json(
                200,
                r#"{"data":[{"id":"gpt-6-luna"},{"id":"text-embedding-4"},{"id":"gpt-6-astra"},{"id":"tts-2"}]}"#,
            )],
        ),
        (
            "GET /v1beta/models",
            vec![R::json(
                200,
                r#"{"models":[{"name":"models/gemini-3.8-flash","supportedGenerationMethods":["generateContent","countTokens"]},{"name":"models/embedding-002","supportedGenerationMethods":["embedContent"]}]}"#,
            )],
        ),
    ])
    .await;
    let client = client(&base);
    let models = |p| {
        let client = client.clone();
        async move { client.models(&Target::new(p, ""), Some("k")).await.unwrap() }
    };
    assert_eq!(
        models(Provider::Anthropic).await,
        ["claude-opus-5-5", "claude-haiku-5-5"]
    );
    assert_eq!(models(Provider::Openai).await, ["gpt-6-astra", "gpt-6-luna"]);
    assert_eq!(models(Provider::Gemini).await, ["gemini-3.8-flash"]);
    assert_eq!(models(Provider::Copilot).await, ["auto"]);
    client.check_key(Provider::Anthropic, "k").await.unwrap();
    assert_eq!(log.lock().unwrap().len(), 4);
    // La clé d'un point d'accès compatible ne part jamais vers un service en ligne.
    let error = client.check_key(Provider::Compatible, "k").await.unwrap_err();
    assert_eq!(error.code, ErrorCode::InvalidInput);
    assert_eq!(log.lock().unwrap().len(), 4);
}

/* ── Service complet ────────────────────────────────────────────────────── */

#[tokio::test]
async fn service_cle_du_trousseau_et_annulation_par_identifiant() {
    let (base, log) = serve(vec![(
        "POST /v1/messages",
        vec![
            R::sse(ANTHROPIC_TEXT, 40, GAP),
            R::sse_parts(vec![
                (Duration::ZERO, "event: ping\ndata: {\"type\":\"ping\"}\n\n"),
                (Duration::from_secs(30), "data: {}\n\n"),
            ]),
        ],
    )])
    .await;
    let store = Arc::new(MemoryStore::default());
    store.set("ai:anthropic", "sk-ant-trousseau").unwrap();
    let ai = Arc::new(Ai::new(client(&base), store));
    let target = Target::new(Provider::Anthropic, "");
    let mut chunks = Vec::new();
    let text = ai
        .complete("op-1", &target, &Prompt::new("s", "u"), |t| chunks.push(t.to_string()))
        .await
        .unwrap();
    assert_eq!(text.text, chunks.concat());
    assert_eq!(log.lock().unwrap()[0].header("x-api-key"), Some("sk-ant-trousseau"));
    assert!(ai.key_status().unwrap().anthropic_key);

    // Annulée par son identifiant depuis une autre tâche (bouton « Arrêter »).
    let stopper = ai.clone();
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(150)).await;
        stopper.cancel("op-2");
    });
    let reply = ai
        .stream("op-2", &target, &Request::from(&Prompt::new("s", "u")), |_| {})
        .await
        .unwrap();
    assert!(reply.cancelled);
    assert!(ai.jobs().is_empty());

    // Règle du poste : rien n'est envoyé.
    let ai = Ai::new(client(&base), Arc::new(MemoryStore::default())).with_policy(Policy::parse(Some("local")));
    let error = ai
        .complete("op-3", &target, &Prompt::new("s", "u"), |_| {})
        .await
        .unwrap_err();
    assert_eq!(error.code, ErrorCode::AiDisabled);
    assert_eq!(log.lock().unwrap().len(), 2);
}

#[tokio::test]
async fn regle_locale_et_modele_local() {
    let (base, log) = serve(vec![
        ("POST /v1/chat/completions", vec![R::sse(CHAT_TEXT, 40, GAP)]),
        ("GET /v1/models", vec![R::json(200, r#"{"data":[{"id":"qwen3-8b"}]}"#)]),
    ])
    .await;
    let ai = Ai::new(client(&base), Arc::new(MemoryStore::default())).with_policy(Policy::parse(Some("local")));
    // Le faux serveur écoute sur 127.0.0.1 : permis.
    let local = Target::new(Provider::Local, "qwen3-8b").endpoint(format!("{base}/v1"));
    assert_eq!(ai.models(&local, None).await.unwrap(), ["qwen3-8b"]);
    let text = ai
        .complete("op-1", &local, &Prompt::new("s", "u"), |_| {})
        .await
        .unwrap();
    assert_eq!(text.text, "fix: corrige la reprise");
    assert_eq!(log.lock().unwrap().len(), 2);
    // « Modèle local » réglé sur un relais extérieur : refusé avant tout envoi.
    let relay = Target::new(Provider::Local, "qwen3-8b").endpoint("https://relay.example.com/v1");
    let error = ai
        .complete("op-2", &relay, &Prompt::new("s", "u"), |_| {})
        .await
        .unwrap_err();
    assert_eq!(
        (error.code, error.detail.as_deref()),
        (ErrorCode::AiDisabled, Some("relay.example.com"))
    );
    assert_eq!(ai.models(&relay, None).await.unwrap_err().code, ErrorCode::AiDisabled);
    assert!(ai.jobs().is_empty());
}

/* ── GitHub Copilot CLI (simulée par un script) ─────────────────────────── */

#[cfg(unix)]
mod copilot {
    use std::os::unix::fs::PermissionsExt;
    use std::path::{Path, PathBuf};

    use bestiaire_ai::copilot::{Cli, DeviceCode};

    use super::*;

    /// Script exécutable qui joue le rôle de la CLI.
    fn fake_cli(dir: &Path, script: &str) -> PathBuf {
        let path = dir.join("copilot");
        std::fs::write(&path, format!("#!/bin/sh\n{script}\n")).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        path
    }

    #[test]
    fn reponse_en_flux_et_modele() {
        let dir = tempfile::tempdir().unwrap();
        // Lit la demande sur l'entrée, rend ses arguments puis une réponse en deux temps.
        let cli = Cli::at(fake_cli(
            dir.path(),
            "cat > /dev/null\nprintf 'args: %s\\n' \"$*\"\nprintf 'feat: '\nsleep 0.1\nprintf 'accentué\\n'",
        ));
        let mut chunks = Vec::new();
        let text = cli
            .complete(
                "gpt-6-luna",
                &Request::from(&Prompt::new("s", "u")),
                &Cancel::new(),
                |t| chunks.push(t.to_string()),
            )
            .unwrap();
        assert!(text.text.contains("--available-tools none"), "{}", text.text);
        assert!(text.text.contains("--model gpt-6-luna"));
        assert!(text.text.ends_with("feat: accentué"));
        assert!(chunks.len() >= 2);
        assert!(!text.cancelled);
    }

    /// Par le client, comme les autres fournisseurs : texte en flux, outils refusés.
    #[tokio::test]
    async fn par_le_client() {
        let dir = tempfile::tempdir().unwrap();
        let cli = Cli::at(fake_cli(dir.path(), "cat > /dev/null\nprintf 'réponse de Copilot\\n'"));
        let client = client("http://127.0.0.1:9").with_copilot(cli);
        let target = Target::new(Provider::Copilot, "");
        let (reply, events) = stream(&client, &target, None, &Request::from(&Prompt::new("s", "u"))).await;
        assert_eq!(reply.unwrap().text, "réponse de Copilot");
        assert_eq!(texts(&events).concat(), "réponse de Copilot\n");
        let mut request = Request::from(&Prompt::new("s", "u"));
        request.tools.push(read_file_tool());
        let (reply, _) = stream(&client, &target, None, &request).await;
        assert_eq!(reply.unwrap_err().code, ErrorCode::InvalidInput);
    }

    #[test]
    fn annulation_et_echec() {
        let dir = tempfile::tempdir().unwrap();
        let slow = Cli::at(fake_cli(
            dir.path(),
            "cat > /dev/null\nprintf 'début'\nsleep 30\nprintf 'fin'",
        ));
        let cancel = Cancel::new();
        let stop = cancel.clone();
        let started = Instant::now();
        let text = slow
            .complete("auto", &Request::from(&Prompt::new("s", "u")), &cancel, move |_| {
                stop.cancel()
            })
            .unwrap();
        assert!(text.cancelled);
        assert_eq!(text.text, "début");
        assert!(started.elapsed() < Duration::from_secs(10));

        let other = tempfile::tempdir().unwrap();
        let unauthenticated = Cli::at(fake_cli(
            other.path(),
            "cat > /dev/null\necho 'Error: No authentication information found.' >&2\nexit 1",
        ));
        let error = unauthenticated
            .complete("auto", &Request::from(&Prompt::new("s", "u")), &Cancel::new(), |_| {})
            .unwrap_err();
        assert_eq!(error.code, ErrorCode::CopilotLogin);
    }

    /// Connexion par code : le code affiché par la CLI arrive à l'interface, la CLI se termine
    /// une fois l'accès autorisé ; une CLI antérieure à `--device-code` est relancée sans.
    #[test]
    fn connexion_par_code() {
        let dir = tempfile::tempdir().unwrap();
        let cli = Cli::at(fake_cli(
            dir.path(),
            "if [ \"$2\" = \"--device-code\" ]; then echo \"error: unknown option '--device-code'\" >&2; exit 1; fi\nprintf '\\033[1mTo authenticate, visit https://github.com/login/device and enter code \\033[33m1A2B-3C4D\\033[0m.\\n'\nsleep 0.3\necho 'Signed in successfully as octocat!'",
        ));
        let codes: Mutex<Vec<DeviceCode>> = Mutex::new(Vec::new());
        cli.login(|code| codes.lock().unwrap().push(code)).unwrap();
        let codes = codes.into_inner().unwrap();
        assert_eq!(
            codes,
            [DeviceCode {
                url: "https://github.com/login/device".into(),
                code: "1A2B-3C4D".into(),
            }]
        );

        let refused = tempfile::tempdir().unwrap();
        let cli = Cli::at(fake_cli(refused.path(), "echo 'access_denied' >&2\nexit 1"));
        let error = cli.login(|_| {}).unwrap_err();
        assert_eq!(error.code, ErrorCode::ProcessFailed);
        assert_eq!(error.detail.as_deref(), Some("access_denied"));
    }

    #[test]
    fn outils_refuses() {
        let dir = tempfile::tempdir().unwrap();
        let cli = Cli::at(fake_cli(dir.path(), "cat > /dev/null"));
        let mut request = Request::from(&Prompt::new("s", "u"));
        request.tools.push(read_file_tool());
        let error = cli.complete("auto", &request, &Cancel::new(), |_| {}).unwrap_err();
        assert_eq!(error.code, ErrorCode::InvalidInput);
    }
}
