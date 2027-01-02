//! Tests du client contre un faux serveur HTTP local (même principe que les connecteurs
//! d'Inkoi) : nouvelles tentatives, `Retry-After`, refus SSRF, codes d'erreur.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use bestiaire_net::{AppIdentity, ClientConfig, ErrorCode, HttpClient, RetryPolicy, read_json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

type Seen = Arc<Mutex<Vec<String>>>;

/// Réponse du faux serveur : statut, en-têtes, corps.
#[derive(Clone)]
struct Reply {
    status: u16,
    headers: Vec<(&'static str, String)>,
    body: &'static str,
}

fn reply(status: u16, body: &'static str) -> Reply {
    Reply {
        status,
        headers: vec![],
        body,
    }
}

impl Reply {
    fn header(mut self, name: &'static str, value: impl Into<String>) -> Self {
        self.headers.push((name, value.into()));
        self
    }
}

/// Lit une requête entière : en-têtes, puis `Content-Length` octets de corps.
async fn read_request(socket: &mut tokio::net::TcpStream) -> String {
    let mut data = Vec::new();
    let mut buffer = [0; 4096];
    loop {
        let read = socket.read(&mut buffer).await.unwrap_or(0);
        if read == 0 {
            break;
        }
        data.extend_from_slice(&buffer[..read]);
        let text = String::from_utf8_lossy(&data);
        if let Some(end) = text.find("\r\n\r\n") {
            let length = text[..end]
                .lines()
                .find_map(|l| {
                    let (name, value) = l.split_once(':')?;
                    name.eq_ignore_ascii_case("content-length")
                        .then(|| value.trim().parse().ok())?
                })
                .unwrap_or(0usize);
            if data.len() >= end + 4 + length {
                break;
            }
        }
    }
    String::from_utf8_lossy(&data).into_owned()
}

/// Serveur HTTP minimal : rend les réponses dans l'ordre (la dernière ensuite) et note chaque
/// requête (« MÉTHODE chemin | user agent »).
async fn serve(replies: Vec<Reply>) -> (String, Seen) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let seen: Seen = Arc::default();
    let log = seen.clone();
    tokio::spawn(async move {
        let mut index = 0;
        loop {
            let (mut socket, _) = listener.accept().await.unwrap();
            let request = read_request(&mut socket).await;
            let mut words = request.split_whitespace();
            let (method, path) = (words.next().unwrap_or_default(), words.next().unwrap_or_default());
            let agent = request
                .lines()
                .find_map(|l| {
                    let (name, value) = l.split_once(':')?;
                    name.eq_ignore_ascii_case("user-agent").then(|| value.trim().to_owned())
                })
                .unwrap_or_default();
            log.lock().unwrap().push(format!("{method} {path} | {agent}"));
            let reply = replies[index.min(replies.len() - 1)].clone();
            index += 1;
            let mut head = format!(
                "HTTP/1.1 {} X\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n",
                reply.status,
                reply.body.len()
            );
            for (name, value) in &reply.headers {
                head.push_str(&format!("{name}: {value}\r\n"));
            }
            let response = format!("{head}\r\n{}", reply.body);
            let _ = socket.write_all(response.as_bytes()).await;
            let _ = socket.shutdown().await;
        }
    });
    (format!("http://{address}"), seen)
}

fn hits(seen: &Seen) -> usize {
    seen.lock().unwrap().len()
}

/// Reprises rapides pour les tests.
const FAST: RetryPolicy = RetryPolicy {
    max_attempts: 3,
    base_delay: Duration::from_millis(5),
    max_delay: Duration::from_secs(5),
};

/// Client du réseau local (le faux serveur écoute sur 127.0.0.1), sans proxy.
fn local() -> HttpClient {
    ClientConfig::new(AppIdentity::new("Bestiaire", "1.2.3"))
        .allow_local_network()
        .no_proxy()
        .retry(FAST)
        .build()
        .unwrap()
}

fn public() -> HttpClient {
    ClientConfig::new(AppIdentity::new("Bestiaire", "1.2.3"))
        .no_proxy()
        .retry(FAST)
        .build()
        .unwrap()
}

#[tokio::test]
async fn succes_et_user_agent() {
    let (base, seen) = serve(vec![reply(200, r#"{"ok":true}"#)]).await;
    let client = local();
    let response = client.send(client.get(format!("{base}/api?x=1"))).await.unwrap();
    let json: serde_json::Value = read_json(response).await.unwrap();
    assert_eq!(json["ok"], true);
    assert_eq!(seen.lock().unwrap()[0], "GET /api?x=1 | Bestiaire/1.2.3");
}

#[tokio::test]
async fn reprise_apres_503_puis_succes() {
    let (base, seen) = serve(vec![
        reply(503, "").header("Retry-After", "0"),
        reply(502, "<html>Bad gateway</html>"),
        reply(200, "{}"),
    ])
    .await;
    let client = local();
    client.send(client.get(format!("{base}/a"))).await.unwrap();
    assert_eq!(hits(&seen), 3);
}

#[tokio::test]
async fn retry_after_attendu() {
    let (base, seen) = serve(vec![reply(429, "").header("Retry-After", "1"), reply(200, "{}")]).await;
    let client = local();
    let start = Instant::now();
    client.send(client.get(format!("{base}/a"))).await.unwrap();
    assert!(start.elapsed() >= Duration::from_secs(1), "{:?}", start.elapsed());
    assert_eq!(hits(&seen), 2);
}

#[tokio::test]
async fn retry_after_trop_long_rendu_tout_de_suite() {
    let (base, seen) = serve(vec![
        reply(429, r#"{"message":"API rate limit exceeded"}"#).header("Retry-After", "3600"),
    ])
    .await;
    let client = local();
    let start = Instant::now();
    let e = client.send(client.get(format!("{base}/a"))).await.unwrap_err();
    assert!(start.elapsed() < Duration::from_secs(2));
    assert_eq!(e.code, ErrorCode::RateLimited);
    assert_eq!(e.subject.as_deref(), Some("127.0.0.1"));
    assert_eq!(
        e.detail.as_deref(),
        Some("429 API rate limit exceeded (retry-after: 3600)")
    );
    assert_eq!(hits(&seen), 1);
}

#[tokio::test]
async fn tentatives_bornees() {
    let (base, seen) = serve(vec![reply(503, r#"{"message":"maintenance"}"#)]).await;
    let client = local();
    let e = client.send(client.get(format!("{base}/a"))).await.unwrap_err();
    assert_eq!(e.code, ErrorCode::Api);
    assert_eq!(e.detail.as_deref(), Some("503 maintenance"));
    assert_eq!(hits(&seen), FAST.max_attempts as usize);
}

#[tokio::test]
async fn post_non_repris_par_defaut() {
    let (base, seen) = serve(vec![reply(503, ""), reply(200, "{}")]).await;
    let client = local();
    let e = client
        .send(client.post(format!("{base}/a")).body(r#"{"a":1}"#))
        .await
        .unwrap_err();
    assert_eq!(e.code, ErrorCode::Api);
    assert_eq!(hits(&seen), 1);

    // Lecture GraphQL : reprise demandée explicitement.
    let (base, seen) = serve(vec![reply(503, ""), reply(200, "{}")]).await;
    client
        .send_retrying(
            client
                .post(format!("{base}/graphql"))
                .body(r#"{"query":"{ viewer { login } }"}"#),
        )
        .await
        .unwrap();
    assert_eq!(hits(&seen), 2);
    assert!(seen.lock().unwrap()[1].starts_with("POST /graphql"));

    // Lecture GraphQL dont l'appelant lit l'erreur : reprise, puis réponse rendue telle quelle.
    let (base, seen) = serve(vec![reply(502, ""), reply(401, r#"{"message":"Bad credentials"}"#)]).await;
    let response = client
        .send_unchecked_retrying(client.post(format!("{base}/graphql")).body("{}"))
        .await
        .unwrap();
    assert_eq!(response.status().as_u16(), 401);
    assert_eq!(hits(&seen), 2);
}

#[tokio::test]
async fn sans_reprise() {
    let (base, seen) = serve(vec![reply(503, ""), reply(200, "{}")]).await;
    let client = ClientConfig::new(AppIdentity::new("Bestiaire", "1.2.3"))
        .allow_local_network()
        .no_proxy()
        .retry(RetryPolicy::NONE)
        .build()
        .unwrap();
    assert!(client.send(client.get(format!("{base}/a"))).await.is_err());
    assert_eq!(hits(&seen), 1);
}

#[tokio::test]
async fn codes_d_erreur_http() {
    let (base, _) = serve(vec![reply(401, r#"{"message":"Bad credentials"}"#)]).await;
    let client = local();
    let e = client.send(client.get(format!("{base}/a"))).await.unwrap_err();
    assert_eq!(e.code, ErrorCode::TokenRejected);
    assert_eq!(e.detail.as_deref(), Some("401 Bad credentials"));

    let (base, _) = serve(vec![reply(
        403,
        r#"{"message":"Resource not accessible by integration"}"#,
    )])
    .await;
    let e = client.send(client.get(format!("{base}/a"))).await.unwrap_err();
    assert_eq!(e.code, ErrorCode::Forbidden);

    let (base, _) = serve(vec![reply(403, "{}").header("x-ratelimit-remaining", "0")]).await;
    let e = client.send(client.get(format!("{base}/a"))).await.unwrap_err();
    assert_eq!(e.code, ErrorCode::RateLimited);

    let (base, _) = serve(vec![reply(404, r#"{"errorMessages":["Issue does not exist"]}"#)]).await;
    let e = client.send(client.get(format!("{base}/a"))).await.unwrap_err();
    assert_eq!(e.code, ErrorCode::NotFound);
    assert_eq!(e.detail.as_deref(), Some("404 Issue does not exist"));

    let (base, _) = serve(vec![reply(500, "<html>Internal</html>")]).await;
    let e = client.send(client.get(format!("{base}/a"))).await.unwrap_err();
    assert_eq!(e.code, ErrorCode::Api);
    assert_eq!(e.detail.as_deref(), Some("500"));

    let (base, _) = serve(vec![reply(200, "pas du JSON")]).await;
    let response = client.send(client.get(format!("{base}/a"))).await.unwrap();
    let e = read_json::<serde_json::Value>(response).await.unwrap_err();
    assert_eq!(e.code, ErrorCode::Api);
}

#[tokio::test]
async fn delai_depasse() {
    // Le serveur accepte la connexion mais ne répond jamais.
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move {
        let mut sockets = Vec::new();
        loop {
            let (socket, _) = listener.accept().await.unwrap();
            sockets.push(socket);
        }
    });
    let client = ClientConfig::new(AppIdentity::new("Bestiaire", "1.2.3"))
        .allow_local_network()
        .no_proxy()
        .retry(FAST)
        .timeout(Duration::from_millis(200))
        .build()
        .unwrap();
    let e = client
        .send(client.get(format!("http://{address}/a")))
        .await
        .unwrap_err();
    assert_eq!(e.code, ErrorCode::Timeout);
    assert_eq!(e.subject.as_deref(), Some("127.0.0.1"));
}

#[tokio::test]
async fn serveur_injoignable() {
    // Port libéré aussitôt : connexion refusée, reprise puis erreur réseau.
    let address = TcpListener::bind("127.0.0.1:0").await.unwrap().local_addr().unwrap();
    let client = local();
    let e = client
        .send(client.get(format!("http://{address}/a")))
        .await
        .unwrap_err();
    assert_eq!(e.code, ErrorCode::Network);
    assert!(e.detail.is_some());
}

#[tokio::test]
async fn adresse_secrete_absente_de_l_erreur() {
    // L'adresse d'un webhook est son secret : ni son chemin ni ses paramètres dans l'erreur.
    let address = TcpListener::bind("127.0.0.1:0").await.unwrap().local_addr().unwrap();
    let client = local();
    let e = client
        .send(client.post(format!(
            "http://{address}/services/T0/chemin-secret?sig=parametre-secret"
        )))
        .await
        .unwrap_err();
    assert_eq!(e.code, ErrorCode::Network);
    assert_eq!(e.subject.as_deref(), Some("127.0.0.1"));
    assert!(e.detail.is_some());
    let text = format!("{} {e}", serde_json::to_string(&e).unwrap());
    assert!(!text.contains("secret") && !text.contains("/services"), "{text}");
}

#[tokio::test]
async fn ssrf_adresse_ip_locale_refusee() {
    let (base, seen) = serve(vec![reply(200, "{}")]).await;
    let client = public();
    let e = client.send(client.get(format!("{base}/a"))).await.unwrap_err();
    assert_eq!(e.code, ErrorCode::Blocked);
    assert_eq!(e.subject.as_deref(), Some("127.0.0.1"));
    assert_eq!(e.detail.as_deref(), Some("127.0.0.1 loopback"));
    assert_eq!(hits(&seen), 0, "aucune requête ne doit partir");
}

#[tokio::test]
async fn ssrf_nom_local_refuse_a_la_resolution() {
    let (base, seen) = serve(vec![reply(200, "{}")]).await;
    let port = base.rsplit(':').next().unwrap();
    let client = public();
    let e = client
        .send(client.get(format!("http://localhost:{port}/a")))
        .await
        .unwrap_err();
    assert_eq!(e.code, ErrorCode::Blocked, "{e}");
    assert_eq!(e.subject.as_deref(), Some("localhost"));
    // Adresses obtenues et leur catégorie (`127.0.0.1 loopback`, `::1 loopback` selon le poste).
    let detail = e.detail.unwrap_or_default();
    assert!(!detail.is_empty(), "adresses refusées en détail");
    for part in detail.split("; ") {
        assert!(part.ends_with(" loopback"), "{detail}");
    }
    assert_eq!(hits(&seen), 0);
}

/// Client public dont le nom `api.exemple.test` mène au faux serveur `base` (les surcharges
/// de résolution de reqwest passent avant le résolveur public : seul moyen de joindre un
/// serveur local en portée publique, pour tester les redirections).
fn public_via(base: &str) -> HttpClient {
    let address: std::net::SocketAddr = base.trim_start_matches("http://").parse().unwrap();
    ClientConfig::new(AppIdentity::new("Bestiaire", "1.2.3"))
        .no_proxy()
        .retry(FAST)
        .build_with(|builder| builder.resolve("api.exemple.test", address))
        .unwrap()
}

#[tokio::test]
async fn ssrf_redirections_reverifiees() {
    let (target, target_seen) = serve(vec![reply(200, "{}")]).await;
    let target_port = target.rsplit(':').next().unwrap().to_owned();

    // Redirection vers une adresse IP locale écrite en clair : refusée par la politique.
    let location = format!("{target}/secret");
    let (base, seen) = serve(vec![reply(302, "").header("Location", location)]).await;
    let port = base.rsplit(':').next().unwrap();
    let client = public_via(&base);
    let e = client
        .send(client.get(format!("http://api.exemple.test:{port}/a")))
        .await
        .unwrap_err();
    assert_eq!(e.code, ErrorCode::Blocked, "{e}");
    assert_eq!(e.subject.as_deref(), Some("127.0.0.1"));
    assert_eq!(e.detail.as_deref(), Some("127.0.0.1 loopback"));
    assert_eq!(hits(&seen), 1);

    // Redirection vers un nom local : refusée à la résolution.
    let location = format!("http://localhost:{target_port}/secret");
    let (base, _) = serve(vec![reply(302, "").header("Location", location)]).await;
    let port = base.rsplit(':').next().unwrap();
    let client = public_via(&base);
    let e = client
        .send(client.get(format!("http://api.exemple.test:{port}/a")))
        .await
        .unwrap_err();
    assert_eq!(e.code, ErrorCode::Blocked, "{e}");
    assert_eq!(e.subject.as_deref(), Some("localhost"));
    assert!(e.detail.unwrap_or_default().contains("loopback"));
    assert_eq!(hits(&target_seen), 0, "la cible locale ne doit jamais être jointe");
}

#[tokio::test]
async fn redirections_suivies_et_bornees() {
    let (target, target_seen) = serve(vec![reply(200, "{}")]).await;
    let location = format!("{target}/b");
    let (base, _) = serve(vec![reply(302, "").header("Location", location)]).await;
    let client = local();
    client.send(client.get(format!("{base}/a"))).await.unwrap();
    assert_eq!(hits(&target_seen), 1);

    // Boucle de redirections : arrêtée.
    let (base, seen) = serve(vec![reply(302, "").header("Location", "/a")]).await;
    let client = ClientConfig::new(AppIdentity::new("Bestiaire", "1.2.3"))
        .allow_local_network()
        .no_proxy()
        .max_redirects(2)
        .build()
        .unwrap();
    let e = client.send(client.get(format!("{base}/a"))).await.unwrap_err();
    assert_eq!(e.code, ErrorCode::Api, "{e}");
    assert_eq!(hits(&seen), 3);
}

#[tokio::test]
async fn adresse_invalide() {
    let client = local();
    let e = client.send(client.get("ftp://exemple.fr/a")).await.unwrap_err();
    assert_eq!(e.code, ErrorCode::InvalidUrl);
    let e = client.send(client.get("pas une adresse")).await.unwrap_err();
    assert_eq!(e.code, ErrorCode::InvalidUrl);
}

#[tokio::test]
async fn reponse_en_erreur_rendue_telle_quelle() {
    // Reprise comme `send`, puis la réponse en erreur est rendue, corps compris.
    let (base, seen) = serve(vec![
        reply(429, "").header("Retry-After", "0"),
        reply(
            400,
            r#"{"errorMessages":["An issue with key 'PAY-404' does not exist"]}"#,
        ),
    ])
    .await;
    let client = local();
    let response = client.send_unchecked(client.get(format!("{base}/a"))).await.unwrap();
    assert_eq!(response.status().as_u16(), 400);
    let body: serde_json::Value = read_json(response).await.unwrap();
    assert_eq!(body["errorMessages"][0], "An issue with key 'PAY-404' does not exist");
    assert_eq!(hits(&seen), 2);

    // La vérification de l'adresse reste faite.
    let e = public()
        .send_unchecked(public().get(format!("{base}/a")))
        .await
        .unwrap_err();
    assert_eq!(e.code, ErrorCode::Blocked);
}
