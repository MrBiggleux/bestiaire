//! Faux serveur HTTP local des tests (même principe que `testing.rs` des connecteurs) : répond
//! selon le début de « MÉTHODE chemin », note chaque requête, et envoie le corps en morceaux
//! espacés (un flux SSE réel arrive par paquets, parfois au milieu d'un caractère). Corps
//! terminé par la fermeture de la connexion (`Connection: close`, sans `Content-Length`).

use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

/// Requête reçue.
#[derive(Debug, Clone)]
pub struct Seen {
    pub line: String,
    pub headers: Vec<(String, String)>,
    pub body: String,
}

impl Seen {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }

    pub fn json(&self) -> serde_json::Value {
        serde_json::from_str(&self.body).unwrap_or_default()
    }
}

pub type Log = Arc<Mutex<Vec<Seen>>>;

/// Réponse : statut, en-têtes, corps en morceaux (attente avant chacun).
#[derive(Clone, Debug)]
pub struct Reply {
    status: u16,
    headers: Vec<(&'static str, String)>,
    chunks: Vec<(Duration, Vec<u8>)>,
    /// Attente avant d'envoyer quoi que ce soit (serveur muet).
    before: Duration,
}

impl Reply {
    pub fn json(status: u16, body: impl Into<String>) -> Self {
        Self {
            status,
            headers: vec![("Content-Type", "application/json".into())],
            chunks: vec![(Duration::ZERO, body.into().into_bytes())],
            before: Duration::ZERO,
        }
    }

    /// Flux SSE enregistré, coupé en morceaux de `size` octets (au milieu des caractères
    /// accentués comme des évènements), espacés de `gap`.
    pub fn sse(stream: &str, size: usize, gap: Duration) -> Self {
        Self {
            status: 200,
            headers: vec![("Content-Type", "text/event-stream".into())],
            chunks: stream.as_bytes().chunks(size).map(|c| (gap, c.to_vec())).collect(),
            before: Duration::ZERO,
        }
    }

    /// Flux SSE dont les morceaux sont donnés, chacun après son attente.
    pub fn sse_parts(parts: Vec<(Duration, &str)>) -> Self {
        Self {
            status: 200,
            headers: vec![("Content-Type", "text/event-stream".into())],
            chunks: parts.into_iter().map(|(d, p)| (d, p.as_bytes().to_vec())).collect(),
            before: Duration::ZERO,
        }
    }

    pub fn header(mut self, name: &'static str, value: impl Into<String>) -> Self {
        self.headers.push((name, value.into()));
        self
    }

    /// Rien n'est envoyé pendant `wait` (modèle qui se charge, service muet).
    pub fn after(mut self, wait: Duration) -> Self {
        self.before = wait;
        self
    }
}

/// Lit une requête entière : en-têtes, puis `Content-Length` octets de corps.
async fn read_request(socket: &mut TcpStream) -> String {
    let mut data = Vec::new();
    let mut buffer = [0; 8192];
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

/// Serveur à réponses successives : chaque route (`début de « MÉTHODE chemin »`) rend ses
/// réponses dans l'ordre, puis la dernière. Sans route : 404.
pub async fn serve(routes: Vec<(&'static str, Vec<Reply>)>) -> (String, Log) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let log: Log = Arc::default();
    let seen = log.clone();
    let routes = Arc::new(routes);
    let served = Arc::new(Mutex::new(vec![0usize; routes.len()]));
    tokio::spawn(async move {
        loop {
            let Ok((mut socket, _)) = listener.accept().await else {
                break;
            };
            let routes = routes.clone();
            let served = served.clone();
            let seen = seen.clone();
            tokio::spawn(async move {
                let request = read_request(&mut socket).await;
                let (head, body) = request.split_once("\r\n\r\n").unwrap_or((&request, ""));
                let mut lines = head.lines();
                let first = lines.next().unwrap_or_default();
                let mut words = first.split_whitespace();
                let line = format!(
                    "{} {}",
                    words.next().unwrap_or_default(),
                    words.next().unwrap_or_default()
                );
                let headers = lines
                    .filter_map(|l| l.split_once(':'))
                    .map(|(k, v)| (k.trim().to_string(), v.trim().to_string()))
                    .collect();
                seen.lock().unwrap().push(Seen {
                    line: line.clone(),
                    headers,
                    body: body.to_string(),
                });
                let reply = {
                    let found = routes.iter().position(|(route, _)| line.starts_with(route));
                    match found {
                        Some(index) => {
                            let mut served = served.lock().unwrap();
                            let replies = &routes[index].1;
                            let reply = replies[served[index].min(replies.len() - 1)].clone();
                            served[index] += 1;
                            reply
                        }
                        None => Reply::json(404, r#"{"error":{"message":"route inconnue"}}"#),
                    }
                };
                tokio::time::sleep(reply.before).await;
                let mut head = format!("HTTP/1.1 {} X\r\nConnection: close\r\n", reply.status);
                for (name, value) in &reply.headers {
                    head.push_str(&format!("{name}: {value}\r\n"));
                }
                head.push_str("\r\n");
                if socket.write_all(head.as_bytes()).await.is_err() {
                    return;
                }
                let _ = socket.flush().await;
                for (wait, chunk) in &reply.chunks {
                    tokio::time::sleep(*wait).await;
                    if socket.write_all(chunk).await.is_err() || socket.flush().await.is_err() {
                        return;
                    }
                }
                let _ = socket.shutdown().await;
            });
        }
    });
    (format!("http://{address}"), log)
}
