//! Lecture d'un flux SSE (`text/event-stream`) morceau par morceau : les octets sont gardés
//! jusqu'à la fin d'un évènement (un caractère accentué peut être coupé entre deux paquets),
//! séparateurs `\n\n`, `\r\n\r\n` et `\r\r` reconnus, dernier évènement lu même sans ligne vide
//! finale, commentaires (`: ping`) ignorés.

/// Évènement SSE : nom (`event:`) et données (`data:`, lignes jointes par `\n`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SseEvent {
    pub event: Option<String>,
    pub data: String,
}

/// Découpe les octets reçus en évènements complets.
#[derive(Debug, Default)]
pub struct SseDecoder {
    buffer: Vec<u8>,
}

impl SseDecoder {
    /// Ajoute un morceau reçu et rend les évènements terminés.
    pub fn push(&mut self, bytes: &[u8]) -> Vec<SseEvent> {
        self.buffer.extend_from_slice(bytes);
        let mut events = Vec::new();
        while let Some((end, sep)) = event_end(&self.buffer) {
            let block: Vec<u8> = self.buffer.drain(..end + sep).collect();
            if let Some(event) = parse_block(&block[..end]) {
                events.push(event);
            }
        }
        events
    }

    /// Fin du flux : le dernier évènement, s'il n'a pas été suivi d'une ligne vide.
    pub fn finish(&mut self) -> Option<SseEvent> {
        let block = std::mem::take(&mut self.buffer);
        parse_block(&block)
    }
}

/// Fin du premier évènement complet : position et longueur du séparateur.
fn event_end(buffer: &[u8]) -> Option<(usize, usize)> {
    let found = |pattern: &[u8]| {
        buffer
            .windows(pattern.len())
            .position(|w| w == pattern)
            .map(|i| (i, pattern.len()))
    };
    [found(b"\r\n\r\n"), found(b"\n\n"), found(b"\r\r")]
        .into_iter()
        .flatten()
        .min_by_key(|(position, _)| *position)
}

fn parse_block(block: &[u8]) -> Option<SseEvent> {
    let text = String::from_utf8_lossy(block);
    let mut event = SseEvent::default();
    let mut data: Vec<&str> = Vec::new();
    let mut seen = false;
    for line in text.split(['\n', '\r']) {
        if line.is_empty() || line.starts_with(':') {
            continue;
        }
        let (field, value) = match line.split_once(':') {
            Some((field, value)) => (field, value.strip_prefix(' ').unwrap_or(value)),
            None => (line, ""),
        };
        match field {
            "event" => {
                event.event = Some(value.to_owned());
                seen = true;
            }
            "data" => {
                data.push(value);
                seen = true;
            }
            _ => {}
        }
    }
    event.data = data.join("\n");
    seen.then_some(event)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evenements_coupes_entre_deux_paquets() {
        let mut decoder = SseDecoder::default();
        let stream = "event: delta\ndata: {\"t\":\"é\"}\n\n: ping\n\ndata: a\r\ndata: b\r\n\r\ndata: fin";
        let bytes = stream.as_bytes();
        let cut = stream.find('é').unwrap() + 1;
        let mut events = decoder.push(&bytes[..cut]);
        assert!(events.is_empty());
        events.extend(decoder.push(&bytes[cut..]));
        assert_eq!(events.len(), 2);
        assert_eq!(events[0].event.as_deref(), Some("delta"));
        assert_eq!(events[0].data, "{\"t\":\"é\"}");
        assert_eq!(events[1].data, "a\nb");
        assert_eq!(decoder.finish().unwrap().data, "fin");
        assert_eq!(decoder.finish(), None);
    }

    #[test]
    fn fin_des_evenements() {
        assert_eq!(event_end(b"data: a\n\ndata: b"), Some((7, 2)));
        assert_eq!(event_end(b"data: a\r\n\r\nx"), Some((7, 4)));
        assert_eq!(event_end(b"data: a\r\rx"), Some((7, 2)));
        assert_eq!(event_end(b"data: \xc3"), None);
    }
}
