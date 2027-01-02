//! Réception de logs par le réseau (fonction `listen`), reprise de Loginu
//! (`crates/loginu-ingest`, 6e6cf01) pour son application de bureau, son serveur et Baku.
//! Différences : [`IngestPorts`] (ports seuls, sur la boucle locale sauf demande), échecs
//! codés dans [`IngestStatus::failures`], en-tête `x-log-source` accepté.
//!
//! **Sûreté** : rien n'écoute tant que l'application ne le demande ([`IngestConfig`] vide par
//! défaut) ; [`IngestPorts`] n'ouvre que la boucle locale (`127.0.0.1`) sauf `network`. Tailles
//! bornées : [`MAX_BODY`] par envoi HTTP, [`otlp::MAX_INFLATED`] décompressé, un datagramme UDP
//! (64 Kio), [`syslog::MAX_MESSAGE`] par message TCP sans fin de ligne, chaque flux en
//! mémoire ([`crate::stream::set_max_bytes`]) et le nombre de flux
//! ([`crate::stream::set_max_streams`] : au-delà, `429` en HTTP, envoi ignoré ailleurs), comme
//! celui des connexions syslog TCP ([`syslog::MAX_CONNECTIONS`]).
//!
//! Une page web ne doit pas pouvoir écrire dans les flux du poste : toute requête HTTP qui
//! porte un en-tête `Origin` est refusée (`403` ; un émetteur de logs n'en envoie pas, un
//! navigateur en met un à chaque `POST`), et un port ouvert sur la boucle locale n'accepte
//! que les requêtes adressées à elle (en-tête `Host`, contre le « DNS rebinding »).
//!
//! - **HTTP** : `POST /ingest` (ou `/ingest/{source}`) reçoit des évènements JSON : un objet,
//!   un tableau, `{"events": [...]}` ou une ligne JSON par évènement (Serilog CLEF, pino…).
//!   `POST /api/events/raw` imite l'API d'ingestion de Seq : le sink Seq de Serilog peut
//!   envoyer ses évènements à Loginu sans changer de configuration.
//! - **UDP** : un évènement log4j XML par datagramme (log4net `UdpAppender`, NLog).
//! - **Syslog** (UDP et TCP sur le même port, 514 par défaut) : RFC 5424, et RFC 3164
//!   précédé de sa priorité (voir [`syslog`]).
//! - **OpenTelemetry** (OTLP/HTTP, 4318 par défaut) : `POST /v1/traces` et `POST /v1/logs`,
//!   en protobuf ou en JSON (voir [`otlp`]). Les routes sont aussi servies sur le port HTTP.
//!
//! Chaque émetteur alimente un flux ([`crate::stream`]), ouvert dans une vue comme un fichier.

use std::net::{IpAddr, Ipv4Addr, SocketAddr};

use axum::body::Bytes;
use axum::extract::{ConnectInfo, DefaultBodyLimit, Path, Query, Request};
use axum::http::{HeaderMap, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use bestiaire_logparse::FormatKind;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::net::{TcpListener, UdpSocket};
use tokio::task::JoinHandle;

use crate::stream::{self, sanitize_name};

pub mod otlp;
pub mod syslog;

/// Taille maximale d'un envoi HTTP.
pub const MAX_BODY: usize = 16 * 1024 * 1024;

/// Ports habituels : Seq (HTTP, `Serilog.Sinks.Seq`), log4net `UdpAppender` (UDP), syslog et
/// OTLP/HTTP. Syslog demande des droits d'administrateur sous 1024 : 5514 est proposé.
pub const DEFAULT_HTTP_PORT: u16 = 5341;
pub const DEFAULT_UDP_PORT: u16 = 7071;
pub const DEFAULT_SYSLOG_PORT: u16 = 5514;
pub const DEFAULT_OTLP_PORT: u16 = 4318;

/// Réglages d'une application : un port par protocole (`None` : désactivé), sur la boucle
/// locale sauf `network` (toutes les interfaces, pour d'autres machines).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", default)]
pub struct IngestPorts {
    pub http: Option<u16>,
    pub udp: Option<u16>,
    pub syslog: Option<u16>,
    pub otlp: Option<u16>,
    pub network: bool,
}

impl IngestPorts {
    /// Adresses d'écoute : `127.0.0.1:port`, ou `0.0.0.0:port` avec `network`.
    pub fn config(&self) -> IngestConfig {
        let ip = if self.network {
            Ipv4Addr::UNSPECIFIED
        } else {
            Ipv4Addr::LOCALHOST
        };
        let addr = |port: Option<u16>| port.map(|p| SocketAddr::from((ip, p)));
        IngestConfig {
            http: addr(self.http),
            udp: addr(self.udp),
            syslog: addr(self.syslog),
            otlp: addr(self.otlp),
        }
    }
}

/// Adresses d'écoute : `None` désactive le protocole (tout est désactivé par défaut).
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IngestConfig {
    pub http: Option<SocketAddr>,
    pub udp: Option<SocketAddr>,
    /// Syslog : même adresse en UDP et en TCP.
    #[serde(default)]
    pub syslog: Option<SocketAddr>,
    /// OpenTelemetry (OTLP/HTTP) : port des exportateurs (4318 par défaut côté .NET).
    #[serde(default)]
    pub otlp: Option<SocketAddr>,
}

/// État de l'écoute, pour l'interface.
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IngestStatus {
    pub http: Option<SocketAddr>,
    pub udp: Option<SocketAddr>,
    /// Syslog en UDP et en TCP (adresses distinctes avec le port 0 des tests).
    pub syslog: Option<SocketAddr>,
    pub syslog_tcp: Option<SocketAddr>,
    pub otlp: Option<SocketAddr>,
    /// Erreur d'ouverture d'un port (déjà utilisé, droits…), en texte technique.
    pub error: Option<String>,
    /// Les mêmes échecs, codés, pour une interface qui les traduit.
    #[serde(default)]
    pub failures: Vec<IngestFailure>,
}

/// Un port qui n'a pas pu être ouvert.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IngestFailure {
    pub protocol: Protocol,
    pub address: SocketAddr,
    /// Port déjà utilisé.
    pub in_use: bool,
    /// Droits insuffisants (port inférieur à 1024 sous Linux et macOS).
    pub denied: bool,
    /// Message du système.
    pub detail: String,
}

/// Protocole d'écoute : un port (deux sockets pour syslog, UDP et TCP).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Protocol {
    Http,
    Otlp,
    Udp,
    Syslog,
}

use Protocol as Kind;

/// Échec d'ouverture : le texte de Loginu (`UDP 127.0.0.1:7071: …`) et sa forme codée.
struct OpenError {
    text: String,
    failure: IngestFailure,
}

fn open_error(kind: Kind, name: &str, addr: SocketAddr, e: &std::io::Error) -> OpenError {
    OpenError {
        text: format!("{name} {addr}: {e}"),
        failure: IngestFailure {
            protocol: kind,
            address: addr,
            in_use: e.kind() == std::io::ErrorKind::AddrInUse,
            denied: e.kind() == std::io::ErrorKind::PermissionDenied,
            detail: e.to_string(),
        },
    }
}

/// Un protocole ouvert : l'adresse demandée, les adresses obtenues et ses tâches.
struct Part {
    kind: Kind,
    requested: SocketAddr,
    /// Adresse locale (UDP pour syslog) et, pour syslog, celle de TCP.
    local: Option<SocketAddr>,
    local_tcp: Option<SocketAddr>,
    tasks: Vec<JoinHandle<()>>,
}

impl Part {
    /// Arrête ses tâches et attend qu'elles soient terminées : leurs sockets sont alors
    /// fermés, et le port peut être rouvert tout de suite (sinon « Address already in use »).
    async fn shutdown(mut self) {
        let tasks = std::mem::take(&mut self.tasks);
        for task in &tasks {
            task.abort();
        }
        for task in tasks {
            let _ = task.await;
        }
    }
}

impl Drop for Part {
    fn drop(&mut self) {
        for task in &self.tasks {
            task.abort();
        }
    }
}

/// Écoute en cours. `reconfigure` ne touche qu'aux protocoles modifiés : les autres
/// continuent de recevoir, sans fermer ni rouvrir leur port.
#[derive(Default)]
pub struct Listener {
    status: IngestStatus,
    parts: Vec<Part>,
}

impl Listener {
    pub fn status(&self) -> &IngestStatus {
        &self.status
    }

    /// Ferme tous les ports et attend leur fermeture effective.
    pub async fn shutdown(mut self) {
        for part in std::mem::take(&mut self.parts) {
            part.shutdown().await;
        }
    }

    pub fn stop(self) {}

    /// Applique une nouvelle configuration : les protocoles retirés ou dont l'adresse change
    /// sont arrêtés (fermeture attendue), puis ceux qui manquent sont ouverts. Un port
    /// indisponible est signalé dans `status().error` sans empêcher les autres de fonctionner ;
    /// il est retenté à la configuration suivante.
    pub async fn reconfigure(&mut self, config: &IngestConfig) -> &IngestStatus {
        let wanted: Vec<(Kind, SocketAddr)> = [
            (Kind::Http, config.http),
            (Kind::Otlp, config.otlp),
            (Kind::Udp, config.udp),
            (Kind::Syslog, config.syslog),
        ]
        .into_iter()
        .filter_map(|(kind, addr)| addr.map(|addr| (kind, addr)))
        .collect();

        let (kept, stale): (Vec<Part>, Vec<Part>) = std::mem::take(&mut self.parts)
            .into_iter()
            .partition(|p| wanted.contains(&(p.kind, p.requested)));
        for part in stale {
            part.shutdown().await;
        }
        self.parts = kept;

        let mut errors = Vec::new();
        for (kind, addr) in wanted {
            if self.parts.iter().any(|p| p.kind == kind) {
                continue;
            }
            match open(kind, addr).await {
                Ok(part) => self.parts.push(part),
                Err(e) => errors.push(e),
            }
        }

        let mut status = IngestStatus::default();
        for part in &self.parts {
            match part.kind {
                Kind::Http => status.http = part.local,
                Kind::Otlp => status.otlp = part.local,
                Kind::Udp => status.udp = part.local,
                Kind::Syslog => {
                    status.syslog = part.local;
                    status.syslog_tcp = part.local_tcp;
                }
            }
        }
        status.error = (!errors.is_empty()).then(|| {
            errors
                .iter()
                .map(|e: &Vec<OpenError>| e.iter().map(|e| e.text.as_str()).collect::<Vec<_>>().join(" ; "))
                .collect::<Vec<_>>()
                .join(" ; ")
        });
        status.failures = errors.into_iter().flatten().map(|e| e.failure).collect();
        self.status = status;
        &self.status
    }
}

/// Ouvre un protocole. Syslog demande ses deux sockets (UDP et TCP) : si l'un manque, aucun
/// n'est gardé, pour que le port soit retenté en entier.
async fn open(kind: Kind, addr: SocketAddr) -> Result<Part, Vec<OpenError>> {
    let part = |local, local_tcp, tasks| Part {
        kind,
        requested: addr,
        local,
        local_tcp,
        tasks,
    };
    match kind {
        // HTTP et OTLP : les mêmes routes, sur le port de chacun.
        Kind::Http | Kind::Otlp => {
            let name = if kind == Kind::Otlp { "OTLP" } else { "HTTP" };
            let listener = TcpListener::bind(addr)
                .await
                .map_err(|e| vec![open_error(kind, name, addr, &e)])?;
            let local = listener.local_addr().ok();
            // Boucle locale : seules les requêtes qui lui sont adressées sont servies.
            let app = if addr.ip().is_loopback() {
                router().layer(middleware::from_fn(loopback_host_only))
            } else {
                router()
            };
            let app = app.into_make_service_with_connect_info::<SocketAddr>();
            let task = tokio::spawn(async move {
                let _ = axum::serve(listener, app).await;
            });
            Ok(part(local, None, vec![task]))
        }
        Kind::Udp => {
            let socket = UdpSocket::bind(addr)
                .await
                .map_err(|e| vec![open_error(kind, "UDP", addr, &e)])?;
            let local = socket.local_addr().ok();
            Ok(part(local, None, vec![tokio::spawn(receive_udp(socket))]))
        }
        // Ports inférieurs à 1024 (514) : droits d'administrateur sous Linux et macOS.
        Kind::Syslog => {
            let udp = UdpSocket::bind(addr).await;
            let tcp = TcpListener::bind(addr).await;
            match (udp, tcp) {
                (Ok(udp), Ok(tcp)) => {
                    let (local, local_tcp) = (udp.local_addr().ok(), tcp.local_addr().ok());
                    let tasks = vec![
                        tokio::spawn(syslog::receive_udp(udp)),
                        tokio::spawn(syslog::accept_tcp(tcp)),
                    ];
                    Ok(part(local, local_tcp, tasks))
                }
                (udp, tcp) => Err([
                    udp.err().map(|e| open_error(kind, "Syslog UDP", addr, &e)),
                    tcp.err().map(|e| open_error(kind, "Syslog TCP", addr, &e)),
                ]
                .into_iter()
                .flatten()
                .collect()),
            }
        }
    }
}

/// Ouvre les ports demandés (à appeler dans un runtime tokio). Un port indisponible est
/// signalé dans `status().error` sans empêcher les autres de fonctionner.
pub async fn listen(config: &IngestConfig) -> Listener {
    let mut listener = Listener::default();
    listener.reconfigure(config).await;
    listener
}

/// Routes HTTP d'ingestion, à fusionner dans un autre routeur (serveur Loginu). Le service
/// doit fournir `ConnectInfo<SocketAddr>` (`into_make_service_with_connect_info`). Une requête
/// qui porte un en-tête `Origin` (envoyée par une page web) est refusée par `403`.
pub fn router() -> Router {
    Router::new()
        .route("/ingest", post(ingest))
        .route("/ingest/{source}", post(ingest_named))
        .route("/api/events/raw", post(seq_raw))
        .route("/v1/traces", post(otlp::traces))
        .route("/v1/logs", post(otlp::logs))
        .layer(DefaultBodyLimit::max(MAX_BODY))
        .layer(middleware::from_fn(no_web_page))
}

/// Refuse ce qu'envoie une page web : sans préparation (requête « simple », `no-cors`), un
/// site quelconque pourrait sinon écrire dans les flux du poste. Un navigateur joint `Origin`
/// à chaque `POST`, même de même origine ; un émetteur de logs n'en envoie pas.
async fn no_web_page(request: Request, next: Next) -> Response {
    if request.headers().contains_key(header::ORIGIN) {
        return StatusCode::FORBIDDEN.into_response();
    }
    next.run(request).await
}

/// Port ouvert sur la boucle locale : l'en-tête `Host` doit la désigner. Un nom de domaine
/// qu'un site fait pointer après coup vers `127.0.0.1` (« DNS rebinding ») est ainsi refusé.
async fn loopback_host_only(request: Request, next: Next) -> Response {
    let host = request.headers().get(header::HOST).and_then(|v| v.to_str().ok());
    if !host.is_some_and(is_loopback_host) {
        return StatusCode::FORBIDDEN.into_response();
    }
    next.run(request).await
}

/// Vrai si `host` (valeur de l'en-tête `Host`, port compris) désigne la boucle locale :
/// `localhost`, un nom en `.localhost`, `127.0.0.0/8`, `[::1]`, ou le nom que les conteneurs
/// du poste donnent à leur hôte (Docker Desktop, Podman), qu'aucun site ne peut porter.
fn is_loopback_host(host: &str) -> bool {
    let host = host.trim();
    if let Some(rest) = host.strip_prefix('[') {
        // `[::1]:5341`
        return rest
            .split_once(']')
            .and_then(|(ip, _)| ip.parse::<std::net::Ipv6Addr>().ok())
            .is_some_and(|ip| ip.is_loopback() || ip.to_ipv4_mapped().is_some_and(|v4| v4.is_loopback()));
    }
    let name = host.rsplit_once(':').map_or(host, |(name, _)| name);
    let name = name.strip_suffix('.').unwrap_or(name).to_ascii_lowercase();
    match name.parse::<Ipv4Addr>() {
        Ok(ip) => ip.is_loopback(),
        Err(_) => {
            name == "localhost"
                || name.ends_with(".localhost")
                || matches!(name.as_str(), "host.docker.internal" | "host.containers.internal")
        }
    }
}

#[derive(Deserialize)]
struct SourceQuery {
    source: Option<String>,
}

#[derive(Serialize)]
struct Accepted {
    events: usize,
    source: String,
}

async fn ingest(
    ConnectInfo(remote): ConnectInfo<SocketAddr>,
    Query(query): Query<SourceQuery>,
    headers: HeaderMap,
    body: Bytes,
) -> impl IntoResponse {
    accept(source_name(query.source, &headers), remote.ip(), &body)
}

async fn ingest_named(
    ConnectInfo(remote): ConnectInfo<SocketAddr>,
    Path(source): Path<String>,
    body: Bytes,
) -> impl IntoResponse {
    accept(Some(source), remote.ip(), &body)
}

/// API d'ingestion de Seq (`Serilog.Sinks.Seq`) : CLEF, ou l'ancien format `{"Events": […]}`.
async fn seq_raw(
    ConnectInfo(remote): ConnectInfo<SocketAddr>,
    Query(query): Query<SourceQuery>,
    headers: HeaderMap,
    body: Bytes,
) -> impl IntoResponse {
    let (status, _) = accept(source_name(query.source, &headers), remote.ip(), &body);
    let reply = serde_json::json!({ "MinimumLevelAccepted": null });
    (
        if status.is_success() {
            StatusCode::CREATED
        } else {
            status
        },
        Json(reply),
    )
}

fn header(headers: &HeaderMap, name: &str) -> Option<String> {
    headers.get(name)?.to_str().ok().map(str::to_owned)
}

/// Nom de flux demandé : `?source=`, puis l'en-tête `x-loginu-source` (Loginu) ou
/// `x-log-source`.
fn source_name(query: Option<String>, headers: &HeaderMap) -> Option<String> {
    query
        .or_else(|| header(headers, "x-loginu-source"))
        .or_else(|| header(headers, "x-log-source"))
}

fn accept(name: Option<String>, remote: IpAddr, body: &[u8]) -> (StatusCode, Json<Accepted>) {
    let source = name
        .map(|n| sanitize_name(&n))
        .unwrap_or_else(|| sanitize_name(&format!("http-{remote}")));
    let (lines, events) = json_lines(body);
    let stored = stream::append_bounded(
        &source,
        FormatKind::Json,
        "http",
        &remote.to_string(),
        &lines,
        events as u64,
    );
    (accepted_status(events, stored), Json(Accepted { events, source }))
}

/// Statut d'un envoi : `400` sans évènement, `429` si le flux n'a pas pu être créé (trop de
/// flux, voir [`crate::stream::set_max_streams`]), `202` sinon.
fn accepted_status(events: usize, stored: bool) -> StatusCode {
    if events == 0 {
        StatusCode::BAD_REQUEST
    } else if !stored {
        StatusCode::TOO_MANY_REQUESTS
    } else {
        StatusCode::ACCEPTED
    }
}

/// Une ligne JSON par évènement, quel que soit l'envoi : objet, tableau, `{"events": […]}`,
/// lignes JSON ou texte (une ligne = un évènement).
pub fn json_lines(body: &[u8]) -> (Vec<u8>, usize) {
    let text = String::from_utf8_lossy(body);
    let text = text.trim_start_matches('\u{feff}').trim();
    let mut out = Vec::with_capacity(text.len() + 1);
    let mut events = 0;
    let mut push = |value: &Value| {
        if let Ok(line) = serde_json::to_vec(value) {
            out.extend_from_slice(&line);
            out.push(b'\n');
            events += 1;
        }
    };
    match serde_json::from_str::<Value>(text) {
        Ok(Value::Array(items)) => items.iter().for_each(&mut push),
        Ok(Value::Object(object)) => {
            let batch = object
                .iter()
                .find(|(k, v)| k.eq_ignore_ascii_case("events") && v.is_array());
            match batch {
                Some((_, Value::Array(items))) if object.len() == 1 => items.iter().for_each(&mut push),
                _ => push(&Value::Object(object)),
            }
        }
        _ => {
            // Lignes JSON (ou texte) : gardées telles quelles, une par évènement.
            for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
                out.extend_from_slice(line.as_bytes());
                out.push(b'\n');
                events += 1;
            }
        }
    }
    (out, events)
}

async fn receive_udp(socket: UdpSocket) {
    let mut buffer = vec![0u8; 65_536];
    loop {
        let Ok((len, remote)) = socket.recv_from(&mut buffer).await else {
            continue;
        };
        let data = &buffer[..len];
        // log4net envoie souvent dans l'encodage du système (Windows-1252).
        let text = bestiaire_logparse::encoding::decode_text(data);
        let trimmed = text.trim_start_matches('\u{feff}').trim();
        if trimmed.is_empty() {
            continue;
        }
        if trimmed.starts_with('<') {
            let name = log4j_app(trimmed).unwrap_or_else(|| format!("udp-{}", remote.ip()));
            let events = trimmed.matches("<log4j:event").count().max(1);
            stream::append_bounded(
                &sanitize_name(&name),
                FormatKind::Log4jXml,
                "udp",
                &remote.to_string(),
                trimmed.as_bytes(),
                events as u64,
            );
        } else {
            let (lines, events) = json_lines(trimmed.as_bytes());
            let name = sanitize_name(&format!("udp-{}-json", remote.ip()));
            stream::append_bounded(
                &name,
                FormatKind::Json,
                "udp",
                &remote.to_string(),
                &lines,
                events as u64,
            );
        }
    }
}

/// Application émettrice d'un évènement log4net (`log4japp`), sans « .exe » ni processus.
fn log4j_app(xml: &str) -> Option<String> {
    let start = xml.find(r#"name="log4japp" value=""#)? + r#"name="log4japp" value=""#.len();
    let value = &xml[start..start + xml[start..].find('"')?];
    let value = value.split('(').next().unwrap_or(value).trim();
    let value = value.strip_suffix(".exe").unwrap_or(value);
    (!value.is_empty()).then(|| value.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    #[test]
    fn normalizes_bodies_to_json_lines() {
        let lines = |body: &str| String::from_utf8(json_lines(body.as_bytes()).0).unwrap();
        assert_eq!(lines(r#"{"a":1}"#), "{\"a\":1}\n");
        assert_eq!(lines(r#"[{"a":1},{"a":2}]"#), "{\"a\":1}\n{\"a\":2}\n");
        assert_eq!(lines(r#"{"Events":[{"a":1}]}"#), "{\"a\":1}\n");
        assert_eq!(lines("{\"a\":1}\n\n{\"a\":2}\n"), "{\"a\":1}\n{\"a\":2}\n");
        assert_eq!(json_lines(b"texte libre").1, 1);
        assert_eq!(json_lines(b"  ").1, 0);
        assert_eq!(
            log4j_app(r#"<log4j:data name="log4japp" value="Shop.Api.exe(1234)" />"#).as_deref(),
            Some("Shop.Api")
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn receives_http_and_udp_events() {
        let listener = listen(&IngestConfig {
            http: Some("127.0.0.1:0".parse().unwrap()),
            udp: Some("127.0.0.1:0".parse().unwrap()),
            ..Default::default()
        })
        .await;
        let status = listener.status().clone();
        assert!(status.error.is_none());

        let body = r#"{"@t":"2024-06-16T09:00:00Z","@m":"bonjour"}"#;
        let request = format!(
            "POST /ingest?source=test-http HTTP/1.1\r\nHost: localhost\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        let mut tcp = tokio::net::TcpStream::connect(status.http.unwrap()).await.unwrap();
        tcp.write_all(request.as_bytes()).await.unwrap();
        let mut reply = String::new();
        tcp.read_to_string(&mut reply).await.unwrap();
        assert!(reply.starts_with("HTTP/1.1 202"), "{reply}");

        let udp = UdpSocket::bind("127.0.0.1:0").await.unwrap();
        let xml = r#"<log4j:event logger="L" timestamp="1" level="INFO" thread="1"><log4j:message>salut</log4j:message><log4j:properties><log4j:data name="log4japp" value="Test.Udp.exe" /></log4j:properties></log4j:event>"#;
        udp.send_to(xml.as_bytes(), status.udp.unwrap()).await.unwrap();

        let mut found = false;
        for _ in 0..50 {
            let streams = stream::list();
            if streams.iter().any(|s| s.name == "Test.Udp")
                && streams.iter().any(|s| s.name == "test-http" && s.events == 1)
            {
                found = true;
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        }
        assert!(found, "{:?}", stream::list());
        listener.stop();
    }

    /// Port libre (fixe) : les redémarrages doivent rouvrir exactement le même.
    fn free_port() -> SocketAddr {
        std::net::TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
    }

    async fn post_status(addr: SocketAddr) -> String {
        let request = "POST /ingest?source=test-restart HTTP/1.1\r\nHost: localhost\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{}";
        let mut tcp = tokio::net::TcpStream::connect(addr).await.unwrap();
        tcp.write_all(request.as_bytes()).await.unwrap();
        let mut reply = String::new();
        tcp.read_to_string(&mut reply).await.unwrap();
        reply.lines().next().unwrap_or_default().to_owned()
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn reconfigures_only_what_changed_and_reopens_ports_at_once() {
        let (http, udp) = (free_port(), free_port());
        let both = IngestConfig {
            http: Some(http),
            udp: Some(udp),
            ..Default::default()
        };
        let http_only = IngestConfig {
            http: Some(http),
            ..Default::default()
        };
        let mut listener = listen(&both).await;
        assert!(listener.status().error.is_none(), "{:?}", listener.status());

        // Une connexion ouverte avant : le port HTTP, inchangé, n'est pas rouvert.
        let mut kept = tokio::net::TcpStream::connect(http).await.unwrap();
        // Désactiver puis réactiver aussitôt, plusieurs fois : jamais « déjà utilisé ».
        for _ in 0..20 {
            let status = listener.reconfigure(&http_only).await;
            assert!(status.error.is_none(), "{:?}", status.error);
            assert_eq!((status.http, status.udp), (Some(http), None));
            let status = listener.reconfigure(&both).await;
            assert!(status.error.is_none(), "{:?}", status.error);
            assert_eq!(status.udp, Some(udp));
        }
        let request = "POST /ingest?source=test-kept HTTP/1.1\r\nHost: localhost\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{}";
        kept.write_all(request.as_bytes()).await.unwrap();
        let mut reply = String::new();
        kept.read_to_string(&mut reply).await.unwrap();
        assert!(reply.starts_with("HTTP/1.1 202"), "{reply}");

        // Port changé, puis arrêt complet et nouvelle écoute sur les mêmes ports.
        let other = free_port();
        let status = listener
            .reconfigure(&IngestConfig {
                http: Some(other),
                ..Default::default()
            })
            .await
            .clone();
        assert_eq!((status.http, status.udp), (Some(other), None));
        assert!(post_status(other).await.starts_with("HTTP/1.1 202"));
        listener.shutdown().await;
        let listener = listen(&both).await;
        assert!(listener.status().error.is_none(), "{:?}", listener.status());
        assert!(post_status(http).await.starts_with("HTTP/1.1 202"));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn reports_a_busy_port_and_retries_it() {
        let busy = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
        let addr = busy.local_addr().unwrap();
        let config = IngestConfig {
            udp: Some(addr),
            ..Default::default()
        };
        let mut listener = listen(&config).await;
        assert!(listener.status().error.as_deref().unwrap().starts_with("UDP"));
        let failure = &listener.status().failures[0];
        assert_eq!((failure.protocol, failure.address), (Protocol::Udp, addr));
        assert!(failure.in_use, "{failure:?}");
        drop(busy);
        let status = listener.reconfigure(&config).await;
        assert!(status.error.is_none(), "{:?}", status.error);
        assert_eq!(status.udp, Some(addr));
        assert!(status.failures.is_empty());
    }

    #[test]
    fn ports_listen_on_the_loopback_unless_the_network_is_asked() {
        assert_eq!(IngestPorts::default().config().http, None);
        let ports = IngestPorts {
            http: Some(DEFAULT_HTTP_PORT),
            otlp: Some(DEFAULT_OTLP_PORT),
            ..Default::default()
        };
        assert_eq!(ports.config().http, Some("127.0.0.1:5341".parse().unwrap()));
        assert_eq!(ports.config().udp, None);
        let network = IngestPorts { network: true, ..ports };
        assert_eq!(network.config().otlp, Some("0.0.0.0:4318".parse().unwrap()));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn names_a_stream_from_the_generic_header() {
        let listener = listen(&IngestConfig {
            http: Some("127.0.0.1:0".parse().unwrap()),
            ..Default::default()
        })
        .await;
        let body = r#"{"@m":"x"}"#;
        let request = format!(
            "POST /api/events/raw HTTP/1.1\r\nHost: localhost\r\nx-log-source: test-entete\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        let mut tcp = tokio::net::TcpStream::connect(listener.status().http.unwrap())
            .await
            .unwrap();
        tcp.write_all(request.as_bytes()).await.unwrap();
        let mut reply = String::new();
        tcp.read_to_string(&mut reply).await.unwrap();
        assert!(reply.starts_with("HTTP/1.1 201"), "{reply}");
        assert!(stream::list().iter().any(|s| s.name == "test-entete"));
        listener.shutdown().await;
    }

    /// Première ligne de la réponse à un `POST /ingest/{source}` muni des en-têtes donnés.
    async fn post_with(addr: SocketAddr, source: &str, headers: &str) -> String {
        let request =
            format!("POST /ingest/{source} HTTP/1.1\r\n{headers}Content-Length: 2\r\nConnection: close\r\n\r\n{{}}");
        let mut tcp = tokio::net::TcpStream::connect(addr).await.unwrap();
        tcp.write_all(request.as_bytes()).await.unwrap();
        let mut reply = String::new();
        tcp.read_to_string(&mut reply).await.unwrap();
        reply.lines().next().unwrap_or_default().to_owned()
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn refuses_web_pages_and_foreign_hosts() {
        let listener = listen(&IngestConfig {
            http: Some("127.0.0.1:0".parse().unwrap()),
            ..Default::default()
        })
        .await;
        let addr = listener.status().http.unwrap();
        let port = addr.port();
        let created = |name: &str| stream::list().iter().any(|s| s.name == name);

        // Une page web (requête « simple », même sans lecture de la réponse) : refusée.
        for origin in ["https://site.example", "null", &format!("http://localhost:{port}")] {
            let headers = format!("Host: localhost:{port}\r\nOrigin: {origin}\r\nContent-Type: text/plain\r\n");
            assert_eq!(
                post_with(addr, "test-origine", &headers).await,
                "HTTP/1.1 403 Forbidden",
                "{origin}"
            );
        }
        assert!(!created("test-origine"));

        // Boucle locale : un nom qui ne la désigne pas (« DNS rebinding »), ou aucun, est refusé.
        for host in [
            format!("Host: site.example:{port}\r\n"),
            "Host: 192.168.1.10\r\n".into(),
            String::new(),
        ] {
            assert_eq!(
                post_with(addr, "test-hote", &host).await,
                "HTTP/1.1 403 Forbidden",
                "{host}"
            );
        }
        assert!(!created("test-hote"));

        // Un émetteur de logs du poste : reçu.
        for host in [
            format!("localhost:{port}"),
            format!("127.0.0.1:{port}"),
            format!("[::1]:{port}"),
        ] {
            let headers = format!("Host: {host}\r\n");
            assert_eq!(
                post_with(addr, "test-local", &headers).await,
                "HTTP/1.1 202 Accepted",
                "{host}"
            );
        }
        assert!(created("test-local"));
        listener.shutdown().await;
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn network_listener_accepts_any_host_but_no_web_page() {
        // Toutes les interfaces (`network`) : d'autres machines l'appellent par son nom.
        let listener = listen(&IngestConfig {
            http: Some("0.0.0.0:0".parse().unwrap()),
            ..Default::default()
        })
        .await;
        let addr = SocketAddr::from((Ipv4Addr::LOCALHOST, listener.status().http.unwrap().port()));
        let host = "Host: logs.exemple.fr:5341\r\n";
        assert_eq!(post_with(addr, "test-reseau", host).await, "HTTP/1.1 202 Accepted");
        let page = format!("{host}Origin: https://site.example\r\n");
        assert_eq!(post_with(addr, "test-reseau", &page).await, "HTTP/1.1 403 Forbidden");
        listener.shutdown().await;
    }

    #[test]
    fn recognizes_loopback_hosts() {
        for host in [
            "localhost",
            "LOCALHOST:5341",
            "localhost.",
            "api.localhost:5341",
            "127.0.0.1",
            "127.0.0.1:5341",
            "127.8.9.10:80",
            "[::1]",
            "[::1]:5341",
            "[::ffff:127.0.0.1]:5341",
            "host.docker.internal:5341",
            "host.containers.internal",
        ] {
            assert!(is_loopback_host(host), "{host}");
        }
        for host in [
            "",
            "site.example",
            "site.example:5341",
            "localhost.site.example",
            "127.0.0.1.site.example",
            "notlocalhost",
            "0.0.0.0:5341",
            "192.168.1.10",
            "[::]",
            "[2606:4700::1111]:5341",
            "::1",
        ] {
            assert!(!is_loopback_host(host), "{host}");
        }
    }

    #[test]
    fn too_many_streams_is_a_429() {
        assert_eq!(accepted_status(0, true), StatusCode::BAD_REQUEST);
        assert_eq!(accepted_status(2, true), StatusCode::ACCEPTED);
        assert_eq!(accepted_status(2, false), StatusCode::TOO_MANY_REQUESTS);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn bounds_syslog_tcp_connections() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let task = tokio::spawn(syslog::accept_tcp_within(listener, 1));
        // Fermée par le serveur (lecture : fin de flux) ou toujours ouverte après 200 ms ?
        async fn closed(tcp: &mut tokio::net::TcpStream) -> bool {
            let mut byte = [0u8; 1];
            let read = tokio::time::timeout(std::time::Duration::from_millis(200), tcp.read(&mut byte)).await;
            matches!(read, Ok(Ok(0)) | Ok(Err(_)))
        }
        // Aucun message n'est envoyé : le flux `syslog-127.0.0.1` reste au test ci-dessus.
        let mut first = tokio::net::TcpStream::connect(addr).await.unwrap();
        assert!(!closed(&mut first).await);
        let mut second = tokio::net::TcpStream::connect(addr).await.unwrap();
        assert!(closed(&mut second).await, "connexion de trop gardée");
        // La première fermée, sa place est rendue.
        drop(first);
        let mut kept = false;
        for _ in 0..50 {
            let mut next = tokio::net::TcpStream::connect(addr).await.unwrap();
            if !closed(&mut next).await {
                kept = true;
                break;
            }
        }
        assert!(kept, "place jamais rendue");
        task.abort();
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn receives_syslog_over_udp_and_tcp() {
        let listener = listen(&IngestConfig {
            syslog: Some("127.0.0.1:0".parse().unwrap()),
            ..Default::default()
        })
        .await;
        let status = listener.status().clone();
        assert!(status.error.is_none(), "{:?}", status.error);

        // UDP : un datagramme, deux messages (un par ligne). Seul ce test crée un flux
        // syslog : `syslog-127.0.0.1` lui est propre (127.0.0.2 n'existe pas sous macOS).
        let udp = UdpSocket::bind("127.0.0.1:0").await.unwrap();
        udp.send_to(
            b"<34>Oct 11 22:14:15 srv su: 'su root' failed\n<165>1 2026-10-19T09:41:02Z srv app - - - ok",
            status.syslog.unwrap(),
        )
        .await
        .unwrap();

        // TCP depuis la même adresse : comptage d'octets puis fin de ligne, en morceaux.
        let mut tcp = tokio::net::TcpStream::connect(status.syslog_tcp.unwrap())
            .await
            .unwrap();
        let counted = "<13>1 2026-10-19T09:41:03Z srv app - - - multi\nligne";
        let payload = format!("{} {counted}<14>Oct 19 09:41:04 srv app: fin\n", counted.len());
        let (first, second) = payload.split_at(20);
        tcp.write_all(first.as_bytes()).await.unwrap();
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        tcp.write_all(second.as_bytes()).await.unwrap();
        tcp.shutdown().await.unwrap();

        let mut events = 0;
        for _ in 0..50 {
            events = stream::list()
                .iter()
                .find(|s| s.name == "syslog-127.0.0.1")
                .map_or(0, |s| s.events);
            if events == 4 {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        }
        assert_eq!(events, 4, "{:?}", stream::list());
        let info = stream::list()
            .into_iter()
            .find(|s| s.name == "syslog-127.0.0.1")
            .unwrap();
        assert_eq!(info.format, FormatKind::Syslog5424);
        listener.stop();
    }
}
