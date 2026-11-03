//! Fournisseurs et leur catalogue : modèles proposés (du plus rapide au plus capable), pages des
//! clés, serveurs locaux courants. Une seule source : `packages/ai/src/catalog.json` en est la
//! copie générée pour les interfaces (`BESTIAIRE_BLESS=1 cargo test -p bestiaire-ai`).
//!
//! Catalogue repris de Gitsune `src/lib/assist.ts` (même liste dans Loginu, Makeneko et Inkoi),
//! prix en dollars par million de jetons (entrée / sortie) au lieu d'un texte déjà mis en forme.

use serde::{Deserialize, Serialize};

/// Texte envoyé à un modèle local (≈ 6 000 jetons) : sa fenêtre de contexte est souvent de
/// quelques milliers de jetons seulement.
pub const LOCAL_BUDGET: usize = 24_000;
/// Texte envoyé aux autres fournisseurs (≈ 15 000 jetons).
pub const DEFAULT_BUDGET: usize = 60_000;

/// Fournisseur d'une demande.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "kebab-case")]
pub enum Provider {
    /// Claude (API Messages d'Anthropic).
    #[default]
    Anthropic,
    /// OpenAI (API Responses).
    Openai,
    /// Gemini (API Gemini de Google).
    Gemini,
    /// GitHub Copilot, par la CLI de l'utilisateur (pas de clé : voir [`crate::copilot`]).
    Copilot,
    /// Serveur de modèles local compatible OpenAI (pas de clé, adresse choisie).
    Local,
    /// Point d'accès « Chat Completions » avec une clé personnelle (Azure OpenAI, Mistral,
    /// OpenRouter, passerelle d'entreprise…), adresse choisie.
    Compatible,
}

impl Provider {
    /// Tous les fournisseurs, dans l'ordre des réglages.
    pub const ALL: [Provider; 6] = [
        Provider::Anthropic,
        Provider::Openai,
        Provider::Gemini,
        Provider::Copilot,
        Provider::Local,
        Provider::Compatible,
    ];

    /// Identifiant sérialisé (`anthropic`, `compatible`…).
    pub fn id(self) -> &'static str {
        match self {
            Provider::Anthropic => "anthropic",
            Provider::Openai => "openai",
            Provider::Gemini => "gemini",
            Provider::Copilot => "copilot",
            Provider::Local => "local",
            Provider::Compatible => "compatible",
        }
    }

    /// Clé du trousseau de sa clé d'API (`None` : pas de clé, Copilot et modèle local).
    pub fn key_name(self) -> Option<&'static str> {
        match self {
            Provider::Anthropic => Some("ai:anthropic"),
            Provider::Openai => Some("ai:openai"),
            Provider::Gemini => Some("ai:gemini"),
            Provider::Compatible => Some("ai:compatible"),
            Provider::Copilot | Provider::Local => None,
        }
    }

    /// Nom de marque, sujet des erreurs (`Claude`). Le modèle local et le point d'accès
    /// compatible n'en ont pas : leurs erreurs citent l'hôte de leur adresse, et ce nom est
    /// leur identifiant, que l'interface traduit.
    pub fn label(self) -> &'static str {
        match self {
            Provider::Anthropic => "Claude",
            Provider::Openai => "OpenAI",
            Provider::Gemini => "Gemini",
            Provider::Copilot => "GitHub Copilot",
            Provider::Local => "local",
            Provider::Compatible => "compatible",
        }
    }

    /// Taille du texte envoyé (en caractères) : réduite pour un modèle local.
    pub fn input_budget(self) -> usize {
        match self {
            Provider::Local => LOCAL_BUDGET,
            _ => DEFAULT_BUDGET,
        }
    }

    /// Adresse choisie par l'utilisateur (`endpoint`) : modèle local et point d'accès
    /// compatible.
    pub fn needs_endpoint(self) -> bool {
        matches!(self, Provider::Local | Provider::Compatible)
    }

    /// Appels d'outils possibles (pas par Copilot CLI, lancée sans outils).
    pub fn supports_tools(self) -> bool {
        self != Provider::Copilot
    }

    /// Rien ne quitte la machine ni le réseau local (règle `local` du poste).
    pub fn is_local(self) -> bool {
        self == Provider::Local
    }

    /// Fiche du catalogue : modèles proposés, page des clés.
    pub fn info(self) -> &'static ProviderInfo {
        CATALOG.iter().find(|p| p.provider == self).unwrap_or(&CATALOG[0])
    }

    /// Modèle proposé par défaut (le plus rapide ; `auto` pour Copilot ; vide pour un serveur,
    /// dont le modèle se choisit dans sa liste).
    pub fn default_model(self) -> &'static str {
        self.info().default_model
    }
}

/// Gamme d'un modèle (texte d'aide traduit par l'interface).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Tier {
    Fast,
    Balanced,
    Capable,
}

/// Modèle proposé dans les réglages.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KnownModel {
    /// Identifiant envoyé à l'API.
    pub id: &'static str,
    /// Nom affiché.
    pub name: &'static str,
    pub tier: Tier,
    /// Prix en dollars par million de jetons envoyés.
    pub input_price: f64,
    /// Prix en dollars par million de jetons reçus.
    pub output_price: f64,
}

/// Fournisseur dans le catalogue.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderInfo {
    pub provider: Provider,
    /// Nom de marque (`Provider::label`) ; `None` : à traduire par l'interface.
    pub brand: Option<&'static str>,
    pub models: &'static [KnownModel],
    pub default_model: &'static str,
    /// Page où créer une clé d'API.
    pub keys_url: Option<&'static str>,
    /// Début des clés, exemple du champ (`sk-ant-…`).
    pub key_placeholder: Option<&'static str>,
}

const fn model(id: &'static str, name: &'static str, tier: Tier, input_price: f64, output_price: f64) -> KnownModel {
    KnownModel {
        id,
        name,
        tier,
        input_price,
        output_price,
    }
}

const ANTHROPIC_MODELS: [KnownModel; 3] = [
    model("claude-haiku-5-5", "Claude Haiku 5.5", Tier::Fast, 0.10, 0.50),
    model("claude-sonnet-5-5", "Claude Sonnet 5.5", Tier::Balanced, 2.0, 10.0),
    model("claude-opus-5-5", "Claude Opus 5.5", Tier::Capable, 4.0, 20.0),
];

const OPENAI_MODELS: [KnownModel; 3] = [
    model("gpt-6-luna", "GPT-6 Luna", Tier::Fast, 0.10, 0.50),
    model("gpt-6.1-sol", "GPT-6.1 Sol", Tier::Balanced, 2.0, 10.0),
    model("gpt-6-astra", "GPT-6 Astra", Tier::Capable, 10.0, 50.0),
];

/// Prix de lancement (Google les relève fin 2026 pour Flash et Argon).
const GEMINI_MODELS: [KnownModel; 3] = [
    model("gemini-3.5-flash-lite", "Gemini 3.5 Flash-Lite", Tier::Fast, 0.30, 2.50),
    model("gemini-3.8-flash", "Gemini 3.8 Flash", Tier::Balanced, 0.75, 3.75),
    model("gemini-4-argon", "Gemini 4 Argon", Tier::Capable, 2.0, 10.0),
];

/// Copilot : `auto` laisse Copilot choisir le modèle (selon l'abonnement).
pub const COPILOT_AUTO: &str = "auto";

/// Installation de GitHub Copilot CLI (documentation de GitHub).
pub const COPILOT_INSTALL_URL: &str = "https://docs.github.com/en/copilot/how-tos/set-up/install-copilot-cli";

/// Fournisseurs, dans l'ordre des réglages.
pub const CATALOG: [ProviderInfo; 6] = [
    ProviderInfo {
        provider: Provider::Anthropic,
        brand: Some("Claude"),
        models: &ANTHROPIC_MODELS,
        default_model: ANTHROPIC_MODELS[0].id,
        keys_url: Some("https://platform.claude.com/settings/keys"),
        key_placeholder: Some("sk-ant-…"),
    },
    ProviderInfo {
        provider: Provider::Openai,
        brand: Some("OpenAI"),
        models: &OPENAI_MODELS,
        default_model: OPENAI_MODELS[0].id,
        keys_url: Some("https://platform.openai.com/api-keys"),
        key_placeholder: Some("sk-…"),
    },
    ProviderInfo {
        provider: Provider::Gemini,
        brand: Some("Gemini"),
        models: &GEMINI_MODELS,
        default_model: GEMINI_MODELS[0].id,
        keys_url: Some("https://aistudio.google.com/apikey"),
        key_placeholder: Some("AIza…"),
    },
    ProviderInfo {
        provider: Provider::Copilot,
        brand: Some("GitHub Copilot"),
        models: &[],
        default_model: COPILOT_AUTO,
        keys_url: None,
        key_placeholder: None,
    },
    ProviderInfo {
        provider: Provider::Local,
        brand: None,
        models: &[],
        default_model: "",
        keys_url: None,
        key_placeholder: None,
    },
    ProviderInfo {
        provider: Provider::Compatible,
        brand: None,
        models: &[],
        default_model: "",
        keys_url: None,
        key_placeholder: None,
    },
];

/// Serveur de modèles local courant (API compatible OpenAI) et son adresse par défaut.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalServer {
    pub id: &'static str,
    pub name: &'static str,
    pub url: &'static str,
    pub site: &'static str,
}

/// Serveurs locaux courants ; le premier est proposé par défaut.
pub const LOCAL_SERVERS: [LocalServer; 4] = [
    LocalServer {
        id: "lmstudio",
        name: "LM Studio",
        url: "http://localhost:1234/v1",
        site: "https://lmstudio.ai",
    },
    LocalServer {
        id: "ollama",
        name: "Ollama",
        url: "http://localhost:11434/v1",
        site: "https://ollama.com",
    },
    LocalServer {
        id: "jan",
        name: "Jan",
        url: "http://localhost:1337/v1",
        site: "https://jan.ai",
    },
    LocalServer {
        id: "llamacpp",
        name: "llama.cpp",
        url: "http://localhost:8080/v1",
        site: "https://github.com/ggml-org/llama.cpp",
    },
];

/// Points d'accès compatibles OpenAI connus (repris de Kodama), exemples d'adresse.
pub const COMPATIBLE_EXAMPLES: [&str; 3] = [
    "https://api.mistral.ai/v1",
    "https://openrouter.ai/api/v1",
    "https://<ressource>.openai.azure.com/openai/v1",
];

/// Le catalogue en JSON, copié dans `packages/ai/src/catalog.json` pour les interfaces.
pub fn catalog_json() -> String {
    let value = serde_json::json!({
        "providers": CATALOG,
        "budgets": { "local": LOCAL_BUDGET, "default": DEFAULT_BUDGET },
        "localServers": LOCAL_SERVERS,
        "compatibleExamples": COMPATIBLE_EXAMPLES,
        "copilotAuto": COPILOT_AUTO,
        "copilotInstallUrl": COPILOT_INSTALL_URL,
    });
    let mut text = serde_json::to_string_pretty(&sorted(value)).unwrap_or_default();
    text.push('\n');
    text
}

/// Clés triées, quelles que soient les fonctions de `serde_json` choisies par l'espace de
/// travail (`preserve_order` garde l'ordre d'insertion) : copie identique partout.
fn sorted(value: serde_json::Value) -> serde_json::Value {
    match value {
        serde_json::Value::Object(map) => {
            let mut entries: Vec<_> = map.into_iter().collect();
            entries.sort_by(|a, b| a.0.cmp(&b.0));
            serde_json::Value::Object(entries.into_iter().map(|(k, v)| (k, sorted(v))).collect())
        }
        serde_json::Value::Array(items) => serde_json::Value::Array(items.into_iter().map(sorted).collect()),
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    #[test]
    fn identifiants_et_cles() {
        for provider in Provider::ALL {
            let id = serde_json::to_value(provider).unwrap();
            assert_eq!(id, provider.id());
            assert_eq!(serde_json::from_value::<Provider>(id).unwrap(), provider);
            assert_eq!(provider.info().provider, provider);
        }
        assert_eq!(Provider::Compatible.key_name(), Some("ai:compatible"));
        assert_eq!(Provider::Local.key_name(), None);
        assert_eq!(Provider::Local.input_budget(), LOCAL_BUDGET);
        assert_eq!(Provider::Compatible.input_budget(), DEFAULT_BUDGET);
        assert_eq!(Provider::Anthropic.default_model(), "claude-haiku-5-5");
        assert_eq!(Provider::Copilot.default_model(), COPILOT_AUTO);
        assert!(!Provider::Copilot.supports_tools());
    }

    /// La copie lue par les interfaces est à jour. `BESTIAIRE_BLESS=1 cargo test -p
    /// bestiaire-ai` la régénère.
    #[test]
    fn interface_copy_is_up_to_date() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packages/ai/src/catalog.json");
        let expected = catalog_json();
        if std::env::var_os("BESTIAIRE_BLESS").is_some() {
            std::fs::write(&path, &expected).unwrap();
        }
        let actual = std::fs::read_to_string(&path).unwrap_or_default();
        assert!(
            actual == expected,
            "packages/ai/src/catalog.json n'est pas à jour : BESTIAIRE_BLESS=1 cargo test -p bestiaire-ai"
        );
    }
}
