//! Faux serveur HTTP local pour les tests des connecteurs (repris des tests d'Inkoi) : répond
//! selon le début de « MÉTHODE chemin » (ou du chemin seul) et note chaque requête. `{base}`
//! dans les en-têtes et le corps d'une réponse devient l'adresse du serveur (en-têtes `Link`
//! de GitHub, adresses absolues).

use std::sync::{Arc, Mutex};

use serde_json::Value;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

/// Requêtes reçues : « MÉTHODE chemin | user agent | corps | Authorization | X-Atlassian-Token ».
pub type Seen = Arc<Mutex<Vec<String>>>;

/// Réponse du faux serveur : statut, en-têtes, corps (vide si `null`).
#[derive(Clone, Debug)]
pub struct Reply {
    status: u16,
    headers: Vec<(&'static str, String)>,
    body: String,
}

impl Reply {
    pub fn json(status: u16, body: impl ToString) -> Self {
        Self {
            status,
            headers: Vec::new(),
            body: body.to_string(),
        }
    }

    pub fn value(status: u16, body: Value) -> Self {
        Self::json(
            status,
            if body.is_null() {
                String::new()
            } else {
                body.to_string()
            },
        )
    }

    pub fn header(mut self, name: &'static str, value: impl Into<String>) -> Self {
        self.headers.push((name, value.into()));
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

/// Serveur à réponses fixes : `(route, statut, corps)`. Une route `début*extrait` exige aussi
/// l'extrait plus loin dans l'adresse ou dans le corps de la requête (paramètre de
/// pagination, requête GraphQL, par exemple). Sans route correspondante : 404.
pub async fn serve(routes: Vec<(&'static str, u16, Value)>) -> (String, Seen) {
    serve_replies(
        routes
            .into_iter()
            .map(|(route, status, body)| (route, vec![Reply::value(status, body)]))
            .collect(),
    )
    .await
}

/// Serveur à réponses successives : chaque route rend ses réponses dans l'ordre, puis la
/// dernière (reprises sur 429 / 503, `Retry-After`).
pub async fn serve_replies(routes: Vec<(&'static str, Vec<Reply>)>) -> (String, Seen) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let seen: Seen = Arc::default();
    let log = seen.clone();
    tokio::spawn(async move {
        let mut served = vec![0usize; routes.len()];
        loop {
            let (mut socket, _) = listener.accept().await.unwrap();
            let request = read_request(&mut socket).await;
            let mut words = request.split_whitespace();
            let method = words.next().unwrap_or_default().to_owned();
            let path = words.next().unwrap_or_default().to_owned();
            let line = format!("{method} {path}");
            let header = |name: &str| {
                request
                    .lines()
                    .find_map(|l| {
                        let (key, value) = l.split_once(": ")?;
                        key.eq_ignore_ascii_case(name).then(|| value.to_owned())
                    })
                    .unwrap_or_else(|| "-".into())
            };
            let body = request.split_once("\r\n\r\n").map(|(_, b)| b).unwrap_or_default();
            log.lock().unwrap().push(format!(
                "{line} | {} | {body} | {} | {}",
                header("user-agent"),
                header("authorization"),
                header("x-atlassian-token")
            ));
            let target = |route: &str| {
                if route.starts_with('/') {
                    path.as_str()
                } else {
                    line.as_str()
                }
            };
            let found = routes.iter().position(|(route, _)| match route.split_once('*') {
                Some((start, needle)) => {
                    target(start).starts_with(start) && (target(start).contains(needle) || body.contains(needle))
                }
                None => target(route).starts_with(route),
            });
            let reply = match found {
                Some(index) => {
                    let replies = &routes[index].1;
                    let reply = replies[served[index].min(replies.len() - 1)].clone();
                    served[index] += 1;
                    reply
                }
                None => Reply::json(404, r#"{"errorMessages":["Issue does not exist"]}"#),
            };
            let base = format!("http://{address}");
            let body = reply.body.replace("{base}", &base);
            let mut head = format!(
                "HTTP/1.1 {} X\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n",
                reply.status,
                body.len()
            );
            for (name, value) in &reply.headers {
                head.push_str(&format!("{name}: {}\r\n", value.replace("{base}", &base)));
            }
            let _ = socket.write_all(format!("{head}\r\n{body}").as_bytes()).await;
            let _ = socket.shutdown().await;
        }
    });
    (format!("http://{address}"), seen)
}
