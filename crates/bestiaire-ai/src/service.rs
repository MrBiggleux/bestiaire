//! Service IA d'une application : client, clés au trousseau, demandes en cours et règle du
//! poste. C'est l'état que chaque application garde (`AiState`) ; ses commandes Tauri n'ont
//! plus qu'à transmettre (voir « AI layer » dans docs/KIT.md).
//!
//! Repris de Loginu et Makeneko `src-tauri/src/assist.rs` (règle `LOGINU_AI` /
//! `MAKENEKO_AI`, clés `ai:<fournisseur>`, état des clés, aiguillage entre les fournisseurs),
//! eux-mêmes repris de Gitsune `commands.rs` (`ai_stream`).

use std::sync::Arc;

use bestiaire_net::reqwest::Url;
use bestiaire_net::ssrf::is_local_host;
use bestiaire_secrets::SecretStore;
use serde::{Deserialize, Serialize};

use crate::cancel::AiJobs;
use crate::client::{AiClient, Target};
use crate::error::{Error, Result, err};
use crate::message::{AiText, Prompt, Reply, Request, StreamEvent};
use crate::provider::Provider;
use crate::transcribe::{Audio, Transcription};

/// Règle du poste (`LOGINU_AI=off`, `local`…) : postes d'entreprise. C'est un contrôle
/// d'administration : une valeur mal écrite ferme tout, elle n'ouvre rien.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Policy {
    /// Aucune aide IA, quels que soient les réglages.
    pub disabled: bool,
    /// Seul le modèle local est permis (un point d'accès compatible OpenAI, même sur le
    /// réseau de l'entreprise, n'est pas local), et son adresse doit désigner l'ordinateur ou
    /// le réseau local ([`Policy::check_target`]).
    pub local_only: bool,
    /// Variable lue, sujet de l'erreur `aiDisabled`.
    #[serde(skip)]
    pub variable: Option<&'static str>,
}

impl Policy {
    /// Lecture d'une valeur (casse et espaces ignorés) : aucune valeur, une valeur vide, `on`,
    /// `1`, `true`, `yes`, `enabled` ou `all` permettent tout ; `local`, `local-only` ou
    /// `local_only` ne permettent que le modèle local ; `off`, `0`, `false`, `no`, `disabled`,
    /// `disable`, `none` désactivent, comme toute autre valeur : une faute de frappe (`locale`,
    /// `of`) ne doit pas tout permettre.
    pub fn parse(value: Option<&str>) -> Self {
        match value.map(|v| v.trim().to_ascii_lowercase()).as_deref() {
            None | Some("" | "on" | "1" | "true" | "yes" | "enabled" | "all") => Policy::default(),
            Some("local" | "local-only" | "local_only") => Policy {
                local_only: true,
                ..Policy::default()
            },
            Some(_) => Policy {
                disabled: true,
                ..Policy::default()
            },
        }
    }

    /// Règle lue dans la variable d'environnement `variable` (`LOGINU_AI`).
    pub fn from_env(variable: &'static str) -> Self {
        Policy {
            variable: Some(variable),
            ..Self::parse(std::env::var(variable).ok().as_deref())
        }
    }

    pub fn allows(self, provider: Provider) -> bool {
        !self.disabled && (!self.local_only || provider.is_local())
    }

    /// `aiDisabled` (sujet : la variable) si le fournisseur n'est pas permis.
    pub fn check(self, provider: Provider) -> Result<()> {
        if self.allows(provider) {
            return Ok(());
        }
        Err(self.refusal())
    }

    /// Comme [`Self::check`], pour une demande entière : sous la règle `local`, l'adresse du
    /// modèle local doit en plus désigner l'ordinateur ou le réseau local
    /// ([`bestiaire_net::ssrf::is_local_host`], d'après son écriture, sans résolution DNS) ;
    /// sinon un « modèle local » réglé sur `https://relais.exemple.com/v1` enverrait tout au
    /// dehors. Même erreur `aiDisabled`, l'hôte refusé en détail.
    pub fn check_target(self, target: &Target) -> Result<()> {
        self.check(target.provider)?;
        let endpoint = target.endpoint.as_deref().map(str::trim).unwrap_or_default();
        // Sans adresse, rien ne part : le client rend `aiServerUnreachable`.
        if !self.local_only || endpoint.is_empty() {
            return Ok(());
        }
        match Url::parse(endpoint) {
            Ok(url) if is_local_host(&url) => Ok(()),
            Ok(url) => Err(self.refusal().detail(url.host_str().unwrap_or_default())),
            Err(_) => Err(self.refusal()),
        }
    }

    fn refusal(self) -> Error {
        let mut error = Error::new(crate::ErrorCode::AiDisabled);
        if let Some(variable) = self.variable {
            error = error.subject(variable);
        }
        error
    }
}

/// Clés présentes au trousseau, par fournisseur (jamais les clés elles-mêmes).
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct KeyStatus {
    pub anthropic_key: bool,
    pub openai_key: bool,
    pub gemini_key: bool,
    pub compatible_key: bool,
}

/// Clé saisie, nettoyée (`None` : vide).
fn typed(key: Option<String>) -> Option<String> {
    key.map(|k| k.trim().to_string()).filter(|k| !k.is_empty())
}

/// Service IA : à garder dans l'état de l'application.
pub struct Ai {
    client: AiClient,
    secrets: Arc<dyn SecretStore>,
    jobs: AiJobs,
    policy: Policy,
}

impl Ai {
    /// `secrets` : le trousseau de l'application (`KeyringStore::new("loginu")`), où les clés
    /// sont rangées sous `ai:<fournisseur>`.
    pub fn new(client: AiClient, secrets: Arc<dyn SecretStore>) -> Self {
        Self {
            client,
            secrets,
            jobs: AiJobs::default(),
            policy: Policy::default(),
        }
    }

    /// Règle du poste (`Policy::from_env("LOGINU_AI")`).
    pub fn with_policy(mut self, policy: Policy) -> Self {
        self.policy = policy;
        self
    }

    pub fn client(&self) -> &AiClient {
        &self.client
    }

    pub fn jobs(&self) -> &AiJobs {
        &self.jobs
    }

    pub fn policy(&self) -> Policy {
        self.policy
    }

    /// Clé d'API enregistrée (`None` : absente, ou fournisseur sans clé). Lit le trousseau :
    /// hors du fil de l'interface.
    pub fn key(&self, provider: Provider) -> Result<Option<String>> {
        let Some(name) = provider.key_name() else {
            return Ok(None);
        };
        Ok(self.secrets.get(name)?.filter(|k| !k.is_empty()))
    }

    /// Enregistre la clé d'un fournisseur (vide ou `None` : la supprime).
    pub fn set_key(&self, provider: Provider, key: Option<&str>) -> Result<()> {
        let name = provider
            .key_name()
            .ok_or_else(|| err!(InvalidInput, "provider").detail(provider.id()))?;
        match key.map(str::trim).filter(|k| !k.is_empty()) {
            Some(key) => self.secrets.set(name, key)?,
            None => self.secrets.delete(name)?,
        }
        Ok(())
    }

    /// Clés présentes au trousseau.
    pub fn key_status(&self) -> Result<KeyStatus> {
        let has = |provider| self.key(provider).map(|k| k.is_some());
        Ok(KeyStatus {
            anthropic_key: has(Provider::Anthropic)?,
            openai_key: has(Provider::Openai)?,
            gemini_key: has(Provider::Gemini)?,
            compatible_key: has(Provider::Compatible)?,
        })
    }

    /// Clé saisie, sinon celle du trousseau (lue dans un fil à part).
    async fn key_or_stored(&self, provider: Provider, key: Option<String>) -> Result<Option<String>> {
        if let Some(key) = typed(key) {
            return Ok(Some(key));
        }
        let Some(name) = provider.key_name() else {
            return Ok(None);
        };
        let secrets = self.secrets.clone();
        tokio::task::spawn_blocking(move || secrets.get(name))
            .await
            .map_err(|e| err!(Internal).detail(e))?
            .map(|k| k.filter(|k| !k.is_empty()))
            .map_err(Error::from)
    }

    /// Vérifie la clé saisie (`key`) ou, à défaut, celle du trousseau : Claude, OpenAI et
    /// Gemini. Le point d'accès compatible se vérifie par [`Self::models`].
    pub async fn check(&self, provider: Provider, key: Option<String>) -> Result<()> {
        self.policy.check(provider)?;
        let key = self
            .key_or_stored(provider, key)
            .await?
            .ok_or_else(|| err!(AiKeyMissing, provider.label()))?;
        self.client.check_key(provider, &key).await
    }

    /// Modèles proposés (service en ligne, serveur local ou point d'accès compatible), avec
    /// la clé saisie (`key`) ou celle du trousseau : sert aussi de test de connexion.
    pub async fn models(&self, target: &Target, key: Option<String>) -> Result<Vec<String>> {
        self.policy.check_target(target)?;
        let key = self.key_or_stored(target.provider, key).await?;
        self.client.models(target, key.as_deref()).await
    }

    /// Envoie `request` à `target` comme demande `op_id` (annulable par [`Self::cancel`]) :
    /// règle du poste, clé du trousseau, texte et appels d'outils en flux (`on_event`).
    pub async fn stream(
        &self,
        op_id: &str,
        target: &Target,
        request: &Request,
        on_event: impl FnMut(&StreamEvent) + Send,
    ) -> Result<Reply> {
        let provider = target.provider;
        self.policy.check_target(target)?;
        let key = self.key_or_stored(provider, None).await?;
        self.jobs
            .run(op_id, |cancel| async move {
                self.client
                    .stream(target, key.as_deref(), request, &cancel, on_event)
                    .await
            })
            .await
    }

    /// Forme courte des aides des applications : une consigne et un message, texte en flux.
    pub async fn complete(
        &self,
        op_id: &str,
        target: &Target,
        prompt: &Prompt,
        mut on_text: impl FnMut(&str) + Send,
    ) -> Result<AiText> {
        let request = Request::from(prompt);
        let reply = self
            .stream(op_id, target, &request, |event| {
                if let StreamEvent::Text { text } = event {
                    on_text(text);
                }
            })
            .await?;
        Ok(reply.into())
    }

    /// Transcrit `audio` chez `target` comme demande `op_id` (annulable par [`Self::cancel`]) :
    /// règle du poste, clé du trousseau. `None` si annulée.
    pub async fn transcribe(
        &self,
        op_id: &str,
        target: &Target,
        audio: &Audio,
        model: Option<&str>,
        language: Option<&str>,
    ) -> Result<Option<Transcription>> {
        let provider = target.provider;
        self.policy.check_target(target)?;
        let key = self.key_or_stored(provider, None).await?;
        self.jobs
            .run(op_id, |cancel| async move {
                self.client
                    .transcribe(target, key.as_deref(), audio, model, language, &cancel)
                    .await
            })
            .await
    }

    /// Interrompt la demande `op_id` (le texte déjà reçu est gardé).
    pub fn cancel(&self, op_id: &str) {
        self.jobs.cancel(op_id);
    }
}

#[cfg(test)]
mod tests {
    use bestiaire_net::AppIdentity;
    use bestiaire_secrets::{MemoryStore, UnavailableStore};

    use super::*;
    use crate::ErrorCode;

    #[test]
    fn regle_du_poste() {
        assert_eq!(Policy::parse(None), Policy::default());
        for allowed in ["", "  ", "on", "1", "true", "yes", "enabled", "all", " On "] {
            assert_eq!(Policy::parse(Some(allowed)), Policy::default(), "{allowed:?}");
        }
        for disabled in [" OFF ", "0", "false", "no", "disabled", "disable", "none"] {
            let policy = Policy::parse(Some(disabled));
            assert!(policy.disabled && !policy.local_only, "{disabled:?}");
        }
        // Valeur inconnue ou mal écrite : tout est fermé, rien n'est permis par défaut.
        for unknown in ["locale", "of", "local only", "2", "non", "offline", "cloud"] {
            let policy = Policy::parse(Some(unknown));
            assert!(policy.disabled, "{unknown:?}");
            assert!(!policy.allows(Provider::Local), "{unknown:?}");
        }
        for local in ["local", " Local ", "local-only", "LOCAL_ONLY"] {
            let policy = Policy::parse(Some(local));
            assert!(policy.local_only && !policy.disabled, "{local:?}");
        }
        let local = Policy::parse(Some("local"));
        assert!(local.allows(Provider::Local));
        // Un point d'accès compatible OpenAI n'est pas local.
        for provider in [Provider::Compatible, Provider::Anthropic, Provider::Copilot] {
            assert!(!local.allows(provider));
        }
        let off = Policy {
            variable: Some("LOGINU_AI"),
            ..Policy::parse(Some("off"))
        };
        let error = off.check(Provider::Local).unwrap_err();
        assert_eq!(
            (error.code, error.subject.as_deref()),
            (ErrorCode::AiDisabled, Some("LOGINU_AI"))
        );
        assert_eq!(
            serde_json::to_value(off).unwrap(),
            serde_json::json!({ "disabled": true, "localOnly": false })
        );
    }

    #[test]
    fn regle_locale_et_adresse_du_modele() {
        let local = Policy {
            variable: Some("LOGINU_AI"),
            ..Policy::parse(Some("local"))
        };
        let target = |endpoint: &str| Target::new(Provider::Local, "qwen3").endpoint(endpoint);
        for endpoint in [
            "http://localhost:11434/v1",
            " http://127.0.0.1:1234/v1/ ",
            "http://[::1]:8080/v1",
            "http://192.168.1.20:8000/v1",
            "http://serveur-ia:8000/v1",
            "https://llm.corp.internal/v1",
        ] {
            assert_eq!(local.check_target(&target(endpoint)), Ok(()), "{endpoint}");
        }
        // Sans adresse, rien ne part : le client le dira (`aiServerUnreachable`).
        assert_eq!(local.check_target(&Target::new(Provider::Local, "")), Ok(()));
        // Un « modèle local » réglé sur un relais extérieur : refusé, l'hôte en détail.
        for (endpoint, host) in [
            ("https://relay.example.com/v1", Some("relay.example.com")),
            ("http://localhost@relay.example.com/v1", Some("relay.example.com")),
            ("http://8.8.8.8/v1", Some("8.8.8.8")),
            ("http://[64:ff9b::808:808]/v1", Some("[64:ff9b::808:808]")),
            ("relay.example.com/v1", None),
        ] {
            let error = local.check_target(&target(endpoint)).unwrap_err();
            assert_eq!(
                (error.code, error.subject.as_deref(), error.detail.as_deref()),
                (ErrorCode::AiDisabled, Some("LOGINU_AI"), host),
                "{endpoint}"
            );
        }
        // Les autres fournisseurs restent refusés, avec ou sans adresse locale.
        let compatible = Target::new(Provider::Compatible, "").endpoint("http://localhost:1234/v1");
        assert_eq!(local.check_target(&compatible).unwrap_err().code, ErrorCode::AiDisabled);
        // Sans la règle `local`, l'adresse est libre.
        assert_eq!(
            Policy::default().check_target(&target("https://relay.example.com/v1")),
            Ok(())
        );
        assert_eq!(
            Policy::parse(Some("off"))
                .check_target(&target("http://localhost/v1"))
                .unwrap_err()
                .code,
            ErrorCode::AiDisabled
        );
    }

    fn ai(store: Arc<dyn SecretStore>) -> Ai {
        Ai::new(AiClient::new(AppIdentity::new("Test", "1.0")).unwrap(), store)
    }

    #[test]
    fn cles_au_trousseau() {
        let store = Arc::new(MemoryStore::default());
        let ai = ai(store.clone());
        assert_eq!(ai.key_status().unwrap(), KeyStatus::default());
        ai.set_key(Provider::Anthropic, Some("  sk-ant-test  ")).unwrap();
        ai.set_key(Provider::Compatible, Some("cle")).unwrap();
        assert_eq!(ai.key(Provider::Anthropic).unwrap().as_deref(), Some("sk-ant-test"));
        let status = ai.key_status().unwrap();
        assert!(status.anthropic_key && status.compatible_key && !status.openai_key);
        assert_eq!(store.keys(), ["ai:anthropic", "ai:compatible"]);
        ai.set_key(Provider::Anthropic, Some(" ")).unwrap();
        assert_eq!(store.keys(), ["ai:compatible"]);
        assert_eq!(
            ai.set_key(Provider::Copilot, Some("x")).unwrap_err().code,
            ErrorCode::InvalidInput
        );
        assert_eq!(ai.key(Provider::Local).unwrap(), None);
        let broken = self::ai(Arc::new(UnavailableStore));
        assert_eq!(broken.key_status().unwrap_err().code, ErrorCode::AiKeystore);
    }

    /// Les demandes peuvent tourner dans une commande Tauri asynchrone (`Send`).
    #[test]
    fn demandes_envoyables_entre_fils() {
        fn send<T: Send>(_: &T) {}
        let ai = ai(Arc::new(MemoryStore::default()));
        let target = Target::new(Provider::Copilot, "");
        let request = Request::from(&Prompt::new("s", "u"));
        let stream = ai.stream("op", &target, &request, |_| {});
        send(&stream);
        let prompt = Prompt::new("s", "u");
        send(&ai.complete("op", &target, &prompt, |_| {}));
        send(&ai.models(&target, None));
        fn sync<T: Sync>(_: &T) {}
        sync(&ai);
    }

    #[tokio::test]
    async fn cle_absente_et_regle() {
        let ai = ai(Arc::new(MemoryStore::default()));
        let target = Target::new(Provider::Anthropic, "");
        let error = ai
            .complete("op", &target, &Prompt::new("s", "u"), |_| {})
            .await
            .unwrap_err();
        assert_eq!(
            (error.code, error.subject.as_deref()),
            (ErrorCode::AiKeyMissing, Some("Claude"))
        );
        let ai = ai.with_policy(Policy::parse(Some("local")));
        let error = ai.check(Provider::Openai, Some("k".into())).await.unwrap_err();
        assert_eq!(error.code, ErrorCode::AiDisabled);
        assert!(ai.jobs().is_empty());
    }
}
