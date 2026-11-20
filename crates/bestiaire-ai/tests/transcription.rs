//! Transcription d'un son par le fournisseur (`audio/transcriptions`) contre un faux serveur :
//! phrases horodatées, langue, formulaire envoyé, refus (fournisseur, taille, clé), erreur HTTP.

#[allow(dead_code)] // Faux serveur partagé avec `flux.rs`.
mod mock;

use bestiaire_ai::{AiClient, AppIdentity, Audio, Cancel, ErrorCode, MAX_AUDIO, Provider, Segment, Target};
use mock::{Reply as R, serve};

const VERBOSE: &str = r#"{"task":"transcribe","language":"french","duration":4.2,
  "text":" Bonjour à tous. Rendez-vous demain.",
  "segments":[{"id":0,"start":0.0,"end":1.84,"text":" Bonjour à tous."},
              {"id":1,"start":1.84,"end":4.2,"text":" Rendez-vous demain."},
              {"id":2,"start":4.2,"end":4.2,"text":"  "}]}"#;

fn client(base: &str) -> AiClient {
    AiClient::with_config(AppIdentity::new("Bestiaire", "1.2.3"), |c| c.no_proxy())
        .unwrap()
        .with_base_url(Provider::Openai, format!("{base}/v1"))
}

fn audio(bytes: &[u8]) -> Audio {
    Audio {
        bytes: bytes.to_vec(),
        file_name: "note.webm".into(),
        mime: "audio/webm".into(),
    }
}

#[tokio::test]
async fn phrases_horodatees_et_langue() {
    let (base, log) = serve(vec![("POST /v1/audio/transcriptions", vec![R::json(200, VERBOSE)])]).await;
    let result = client(&base)
        .transcribe(
            &Target::new(Provider::Openai, "gpt-5"),
            Some("sk-test"),
            &audio(b"SON"),
            None,
            Some("fr"),
            &Cancel::new(),
        )
        .await
        .unwrap()
        .unwrap();
    assert_eq!(result.language, "fr");
    assert_eq!(result.text, "Bonjour à tous. Rendez-vous demain.");
    assert_eq!(
        result.segments,
        vec![
            Segment {
                start: 0,
                end: 1840,
                text: "Bonjour à tous.".into()
            },
            Segment {
                start: 1840,
                end: 4200,
                text: "Rendez-vous demain.".into()
            },
        ]
    );
    let seen = log.lock().unwrap()[0].clone();
    assert_eq!(seen.header("authorization"), Some("Bearer sk-test"));
    assert!(seen.header("content-type").unwrap().starts_with("multipart/form-data"));
    for part in [
        "name=\"file\"; filename=\"note.webm\"",
        "SON",
        "whisper-1",
        "verbose_json",
        "timestamp_granularities[]",
        "name=\"language\"",
    ] {
        assert!(seen.body.contains(part), "{part} absent du formulaire");
    }
}

#[tokio::test]
async fn serveur_compatible_sans_phrases() {
    let (base, log) = serve(vec![(
        "POST /v1/audio/transcriptions",
        vec![R::json(200, r#"{"text":"Texte seul.","duration":2.5}"#)],
    )])
    .await;
    let mut target = Target::new(Provider::Local, "");
    target.endpoint = Some(format!("{base}/v1"));
    let result = client(&base)
        .transcribe(
            &target,
            None,
            &audio(b"SON"),
            Some("large-v3"),
            Some("auto"),
            &Cancel::new(),
        )
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        result.segments,
        vec![Segment {
            start: 0,
            end: 2500,
            text: "Texte seul.".into()
        }]
    );
    let seen = log.lock().unwrap()[0].clone();
    assert!(seen.body.contains("large-v3"));
    assert!(!seen.body.contains("name=\"language\""), "auto : langue détectée");
    assert_eq!(seen.header("authorization"), None);
}

#[tokio::test]
async fn refus_avant_envoi() {
    let (base, log) = serve(vec![]).await;
    let client = client(&base);
    let cancel = Cancel::new();
    let e = client
        .transcribe(
            &Target::new(Provider::Anthropic, ""),
            Some("k"),
            &audio(b"SON"),
            None,
            None,
            &cancel,
        )
        .await
        .unwrap_err();
    assert_eq!((e.code, e.subject.as_deref()), (ErrorCode::InvalidInput, Some("audio")));
    let openai = Target::new(Provider::Openai, "");
    for bytes in [Vec::new(), vec![0u8; MAX_AUDIO + 1]] {
        let e = client
            .transcribe(&openai, Some("k"), &audio(&bytes), None, None, &cancel)
            .await
            .unwrap_err();
        assert_eq!(
            (e.code, e.subject.as_deref()),
            (ErrorCode::InvalidInput, Some("audioSize"))
        );
    }
    let e = client
        .transcribe(&openai, None, &audio(b"SON"), None, None, &cancel)
        .await
        .unwrap_err();
    assert_eq!(e.code, ErrorCode::AiKeyMissing);
    assert!(log.lock().unwrap().is_empty(), "rien n'est envoyé");
}

#[tokio::test]
async fn erreur_http_et_annulation() {
    let (base, _) = serve(vec![(
        "POST /v1/audio/transcriptions",
        vec![R::json(401, r#"{"error":{"message":"Incorrect API key"}}"#)],
    )])
    .await;
    let client = client(&base);
    let openai = Target::new(Provider::Openai, "");
    let e = client
        .transcribe(&openai, Some("k"), &audio(b"SON"), None, None, &Cancel::new())
        .await
        .unwrap_err();
    assert_eq!(e.code, ErrorCode::AiKeyRejected);
    let cancel = Cancel::new();
    cancel.cancel();
    let none = client
        .transcribe(&openai, Some("k"), &audio(b"SON"), None, None, &cancel)
        .await
        .unwrap();
    assert!(none.is_none());
}
