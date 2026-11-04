//! Outils communs pour écrire les consignes : les consignes elles-mêmes restent dans chaque
//! application (messages de commit dans Gitsune, explications de logs dans Loginu…).
//!
//! Repris de Loginu et Makeneko `src-tauri/src/ai.rs` (`AiOptions`, `bounded`,
//! `bounded_lines`, `tail`, `os_name`, règle sur le masquage) et de Gitsune
//! `src/lib/assist.ts` (`promptLanguage`, ici côté moteur aussi).

use serde::{Deserialize, Serialize};

use crate::client::Target;

/// Fournisseur, modèle, adresse et langue d'une demande, tels que l'interface les envoie
/// (`{ provider, model, endpoint?, language }`) : à aplatir dans la demande d'une aide
/// (`#[serde(flatten)] options: AiOptions`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AiOptions {
    #[serde(flatten)]
    pub target: Target,
    /// Langue de la réponse, en toutes lettres et en anglais (« French ») ; vide : l'anglais.
    #[serde(default)]
    pub language: String,
}

impl AiOptions {
    /// Langue de la réponse (`English` à défaut).
    pub fn language(&self) -> &str {
        match self.language.trim() {
            "" => "English",
            language => language,
        }
    }
}

/// Langue de l'interface en toutes lettres, pour la consigne (`fr` → `French`) ; une langue
/// inconnue donne l'anglais.
pub fn prompt_language(code: &str) -> &'static str {
    match code
        .split(['-', '_'])
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase()
        .as_str()
    {
        "fr" => "French",
        "sr" => "Serbian (Latin script)",
        "de" => "German",
        "es" => "Spanish",
        "it" => "Italian",
        _ => "English",
    }
}

/// Règle commune des consignes : valeurs masquées avant l'envoi (voir [`crate::redact`]).
pub const MASK_RULE: &str = "`••••••` stands for a value masked before sending (password, token, key, connection \
                             string): never ask for it.";

/// Consigne en une phrase d'introduction suivie de règles (« Rules: » puis une ligne `- `
/// par règle).
pub fn system_prompt<S: AsRef<str>>(intro: &str, rules: &[S]) -> String {
    let mut text = intro.trim_end().to_string();
    if !rules.is_empty() {
        text.push_str("\nRules:");
        for rule in rules {
            text.push_str("\n- ");
            text.push_str(rule.as_ref().trim());
        }
    }
    text
}

/// Texte entre balises (`<event>\n…\n</event>`), pour séparer les données de la consigne.
pub fn tagged(tag: &str, text: &str) -> String {
    format!("<{tag}>\n{}\n</{tag}>", text.trim_end_matches('\n'))
}

/// Coupe `text` à `max` caractères (contexte borné), en le signalant au modèle.
pub fn bounded(text: &str, max: usize) -> String {
    match text.char_indices().nth(max) {
        None => text.to_string(),
        Some((end, _)) => format!("{}\n[… truncated]", &text[..end]),
    }
}

/// Fin de `text` (les dernières lignes d'une sortie sont les plus utiles).
pub fn tail(text: &str, max: usize) -> String {
    let count = text.chars().count();
    if count <= max {
        return text.to_string();
    }
    let start = text.char_indices().nth(count - max).map(|(i, _)| i).unwrap_or_default();
    format!("[… beginning truncated]\n{}", &text[start..])
}

/// Lignes gardées dans la limite de `max` caractères au total : chacune est bornée, et les
/// suivantes sont comptées plutôt qu'envoyées.
pub fn bounded_lines<S: AsRef<str>>(lines: &[S], max: usize) -> String {
    let per_line = (max / 8).max(200);
    let mut out = String::new();
    for (i, line) in lines.iter().enumerate() {
        let line = bounded(line.as_ref().trim_end(), per_line).replace('\n', "\n  ");
        if out.len() + line.len() + 1 > max {
            out.push_str(&format!("[… {} more lines not sent]\n", lines.len() - i));
            break;
        }
        out.push_str(&line);
        out.push('\n');
    }
    out
}

/// Système de la machine, pour la consigne (`Windows`, `macOS`, `Linux`).
pub fn os_name() -> &'static str {
    match std::env::consts::OS {
        "macos" => "macOS",
        "windows" => "Windows",
        _ => "Linux",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Provider;

    #[test]
    fn langues() {
        assert_eq!(prompt_language("fr"), "French");
        assert_eq!(prompt_language("sr-Latn"), "Serbian (Latin script)");
        assert_eq!(prompt_language("xx"), "English");
        let options: AiOptions = serde_json::from_str(
            r#"{"provider":"local","model":"qwen3","endpoint":"http://x/v1","language":"French"}"#,
        )
        .unwrap();
        assert_eq!(options.target.provider, Provider::Local);
        assert_eq!(options.language(), "French");
        assert_eq!(AiOptions::default().language(), "English");
    }

    #[test]
    fn textes_bornes() {
        assert_eq!(bounded("abc", 5), "abc");
        assert_eq!(bounded("éèàù", 2), "éè\n[… truncated]");
        assert_eq!(tail("éèàù", 2), "[… beginning truncated]\nàù");
        assert_eq!(tail("ab", 2), "ab");
        let lines: Vec<String> = (0..100).map(|i| format!("ligne {i}")).collect();
        let text = bounded_lines(&lines, 300);
        assert!(text.len() < 340);
        assert!(text.ends_with("more lines not sent]\n"));
        assert_eq!(tagged("event", "x\n"), "<event>\nx\n</event>");
        assert_eq!(
            system_prompt("You help.", &["Be brief.", MASK_RULE]),
            format!("You help.\nRules:\n- Be brief.\n- {MASK_RULE}")
        );
    }
}
