//! Transcription d'un son par le fournisseur choisi (API `audio/transcriptions` au format
//! d'OpenAI) : OpenAI, et les serveurs qui la proposent (modèle local, point d'accès
//! compatible). Claude, Gemini et Copilot ne l'ont pas : refus explicite
//! (`InvalidInput`, sujet `audio`).
//!
//! Réponse `verbose_json` : texte, langue et phrases horodatées. Pas de reprise automatique
//! (formulaire envoyé une fois), annulation à tout moment.

use std::time::Duration;

use bestiaire_net::reqwest::multipart::{Form, Part};
use serde::{Deserialize, Serialize};

use crate::client::{AiClient, Target};
use crate::error::{Error, ErrorCode, Result, err};
use crate::{Cancel, Provider};

/// Taille maximale d'un son envoyé (limite de l'API d'OpenAI).
pub const MAX_AUDIO: usize = 25 * 1024 * 1024;

/// Modèle de transcription par défaut : celui qui rend des phrases horodatées.
pub const TRANSCRIPTION_MODEL: &str = "whisper-1";

/// Attente de la réponse : un long enregistrement prend plusieurs minutes.
const WAIT: Duration = Duration::from_secs(15 * 60);

/// Son à transcrire, tel quel (WebM/Opus, M4A, MP3, WAV, Ogg, FLAC…).
#[derive(Debug, Clone)]
pub struct Audio {
    pub bytes: Vec<u8>,
    /// Nom du fichier : son extension indique le format au service.
    pub file_name: String,
    pub mime: String,
}

/// Phrase transcrite : début et fin en millisecondes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Segment {
    pub start: u64,
    pub end: u64,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Transcription {
    /// Langue détectée ou choisie (code ISO 639-1 quand le service le donne).
    pub language: String,
    pub text: String,
    pub segments: Vec<Segment>,
}

impl Provider {
    /// Le fournisseur sait transcrire un son (API `audio/transcriptions`).
    pub fn transcribes(self) -> bool {
        matches!(self, Provider::Openai | Provider::Local | Provider::Compatible)
    }
}

#[derive(Deserialize)]
struct Verbose {
    #[serde(default)]
    language: String,
    #[serde(default)]
    text: String,
    #[serde(default)]
    duration: Option<f64>,
    #[serde(default)]
    segments: Vec<VerboseSegment>,
}

#[derive(Deserialize)]
struct VerboseSegment {
    start: f64,
    end: f64,
    text: String,
}

/// Langues renvoyées en toutes lettres par OpenAI (`french`) : en code ISO quand il est connu.
fn language_code(language: &str) -> String {
    match language.to_ascii_lowercase().as_str() {
        "french" => "fr".into(),
        "english" => "en".into(),
        "serbian" => "sr".into(),
        "german" => "de".into(),
        "spanish" => "es".into(),
        "italian" => "it".into(),
        "portuguese" => "pt".into(),
        "dutch" => "nl".into(),
        other => other.into(),
    }
}

fn millis(seconds: f64) -> u64 {
    (seconds.max(0.0) * 1000.0).round() as u64
}

/// Lit une réponse `verbose_json` (ou `json` sans phrases : une seule, sur toute la durée).
pub(crate) fn parse(body: &str) -> Option<Transcription> {
    let verbose: Verbose = serde_json::from_str(body).ok()?;
    let mut segments: Vec<Segment> = verbose
        .segments
        .into_iter()
        .filter_map(|s| {
            let text = s.text.trim().to_string();
            (!text.is_empty()).then(|| Segment {
                start: millis(s.start),
                end: millis(s.end),
                text,
            })
        })
        .collect();
    let text = verbose.text.trim().to_string();
    if segments.is_empty() && !text.is_empty() {
        segments.push(Segment {
            start: 0,
            end: millis(verbose.duration.unwrap_or(0.0)),
            text: text.clone(),
        });
    }
    Some(Transcription {
        language: language_code(&verbose.language),
        text,
        segments,
    })
}

impl AiClient {
    /// Transcrit `audio` chez `target` (`model` : modèle de transcription, par défaut
    /// [`TRANSCRIPTION_MODEL`] ; `language` : code ISO, sinon détectée). `None` si annulée.
    pub async fn transcribe(
        &self,
        target: &Target,
        key: Option<&str>,
        audio: &Audio,
        model: Option<&str>,
        language: Option<&str>,
        cancel: &Cancel,
    ) -> Result<Option<Transcription>> {
        let provider = target.provider;
        if !provider.transcribes() {
            return Err(err!(InvalidInput, "audio").detail(provider.id()));
        }
        if audio.bytes.is_empty() || audio.bytes.len() > MAX_AUDIO {
            return Err(err!(InvalidInput, "audioSize").detail(audio.bytes.len()));
        }
        let (url, client, key) = self.transcription_endpoint(target, key)?;
        let model = model.filter(|m| !m.trim().is_empty()).unwrap_or(TRANSCRIPTION_MODEL);
        let part = Part::bytes(audio.bytes.clone())
            .file_name(audio.file_name.clone())
            .mime_str(&audio.mime)
            .map_err(|e| err!(InvalidInput, "audio").detail(e))?;
        let mut form = Form::new()
            .part("file", part)
            .text("model", model.to_string())
            .text("response_format", "verbose_json")
            .text("timestamp_granularities[]", "segment");
        if let Some(language) = language.filter(|l| !l.is_empty() && *l != "auto") {
            form = form.text("language", language.to_string());
        }
        let mut builder = client.post(&url).multipart(form);
        if let Some(key) = key {
            builder = builder.bearer_auth(key);
        }
        let ctx = self.context(target, &url, model);
        let response = tokio::select! {
            biased;
            _ = cancel.cancelled() => return Ok(None),
            sent = tokio::time::timeout(WAIT, client.send_unchecked(builder)) => sent,
        };
        let response = match response {
            Err(_) => return Err(crate::client::timeout_error(&ctx)),
            Ok(response) => response.map_err(|e| crate::client::network_error(&ctx, e))?,
        };
        let status = response.status().as_u16();
        let body = tokio::select! {
            biased;
            _ = cancel.cancelled() => return Ok(None),
            body = response.text() => body.map_err(|e| err!(Network, ctx.host.clone()).detail(e.without_url()))?,
        };
        if !(200..300).contains(&status) {
            return Err(crate::wire::http_error(&ctx, status, &body));
        }
        parse(&body).map(Some).ok_or_else(|| {
            Error::new(ErrorCode::AiProvider)
                .subject(ctx.host.clone())
                .detail("réponse illisible")
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn langue_en_code_et_phrases_vides_ignorees() {
        let t = parse(r#"{"language":"English","text":"Hi","segments":[{"start":0.5,"end":1.2504,"text":" Hi "},{"start":1.3,"end":1.4,"text":""}]}"#).unwrap();
        assert_eq!(t.language, "en");
        assert_eq!(
            t.segments,
            vec![Segment {
                start: 500,
                end: 1250,
                text: "Hi".into()
            }]
        );
        assert!(parse("pas du json").is_none());
        let vide = parse(r#"{"text":""}"#).unwrap();
        assert!(vide.segments.is_empty());
    }

    #[test]
    fn fournisseurs_qui_transcrivent() {
        assert!(Provider::Openai.transcribes());
        assert!(!Provider::Anthropic.transcribes());
        assert!(!Provider::Gemini.transcribes());
    }
}
