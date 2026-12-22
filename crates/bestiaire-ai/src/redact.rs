//! Masquage des secrets avant tout envoi à un modèle : aucune valeur secrète ne part.
//!
//! - [`redact`] : secrets reconnus à leur forme (repris de Loginu `src/lib/redact.ts`, mêmes
//!   motifs que `redact` de `@bestiaire/ai`, cas communs dans
//!   `packages/ai/src/redact.cases.json`) : mots de passe et jetons écrits `clé=valeur`
//!   (chaînes de connexion, JSON, en-têtes), jetons `Bearer`, JWT, identifiants dans une
//!   adresse, clés d'API reconnaissables à leur préfixe, clés privées PEM et adresses e-mail
//!   (le domaine est gardé).
//! - [`Redactor`] : en plus, des valeurs connues de l'application (macros secrètes de
//!   Makeneko, jeton d'un compte…), repris de Makeneko `secrets.rs` (`Secrets::mask`, longueur
//!   minimale, les plus longues d'abord) ; [`url_credentials`] en extrait d'une adresse.
//!
//! Le modèle voit [`MASK`] à leur place (règle [`crate::prompt::MASK_RULE`]).

use std::sync::LazyLock;

use regex::{Captures, Regex};

/// Remplacement d'une valeur secrète.
pub const MASK: &str = "••••••";

/// Longueur minimale d'une valeur connue masquée : masquer « 1 » ou « a » rendrait le texte
/// illisible sans rien protéger.
pub const MIN_LENGTH: usize = 3;

/// Noms de champs dont la valeur est secrète (`Password=`, `"api_key":`, `token:`…).
const SECRET_KEYS: &str = "(?:password|passwd|pwd|pass|secret|client[_-]?secret|token|access[_-]?token|refresh[_-]?token|id[_-]?token|api[_-]?key|apikey|access[_-]?key|secret[_-]?key|private[_-]?key|authorization|credentials?|cookie|set-cookie|session[_-]?id|sas|sig|signature|auth[_-]?token|_auth|clear[_-]?text[_-]?password|account[_-]?key|shared[_-]?access[_-]?key|shared[_-]?access[_-]?signature)";

/// Limite de mot ASCII, comme `\b` en JavaScript.
const B: &str = r"(?-u:\b)";

struct Rules {
    pem: Regex,
    scheme: Regex,
    jwt: Regex,
    userinfo: Regex,
    xml: Regex,
    json: Regex,
    pair: Regex,
    slack_hook: Regex,
    prefixed: Regex,
    email: Regex,
    bare_scheme: Regex,
}

static RULES: LazyLock<Rules> = LazyLock::new(|| {
    let re = |pattern: &str| Regex::new(pattern).expect("motif de masquage");
    Rules {
        pem: re(r"(?s)-----BEGIN [A-Z ]*PRIVATE KEY-----.*?-----END [A-Z ]*PRIVATE KEY-----"),
        scheme: re(&format!(
            r"{B}(Bearer|Basic|Digest|Negotiate)\s+[A-Za-z0-9._~+/=-]{{8,}}"
        )),
        jwt: re(&format!(
            r"{B}eyJ[A-Za-z0-9_-]{{5,}}\.eyJ[A-Za-z0-9_-]{{5,}}\.[A-Za-z0-9_-]*"
        )),
        userinfo: re(&format!(r"(?i){B}([a-z][a-z0-9+.-]*://[^\s:/@]+):[^\s@/]+@")),
        xml: re(&format!(
            r#"(?i)({B}(?:key|name)\s*=\s*["'][^"'<>]*{SECRET_KEYS}["']\s+value\s*=\s*)("[^"]*"|'[^']*')"#
        )),
        json: re(&format!(r#"(?i)("{SECRET_KEYS}"\s*:\s*)"(?:[^"\\]|\\.)*""#)),
        pair: re(&format!(
            r#"(?i)((?:{B}|_){SECRET_KEYS}{B}["']?\s*[=:]\s*)("[^"]*"|'[^']*'|[^\s;,&"'}}\])]+)"#
        )),
        slack_hook: re(&format!(
            r"(?i)({B}hooks\.slack\.com/(?:services|workflows|triggers)/)[A-Za-z0-9/_-]+"
        )),
        prefixed: re(&format!(
            r"{B}(?:sk-(?:ant-)?[A-Za-z0-9_-]{{16,}}|gh[pousr]_[A-Za-z0-9]{{20,}}|github_pat_[A-Za-z0-9_]{{20,}}|xox[abprs]-[A-Za-z0-9-]{{10,}}|AKIA[0-9A-Z]{{16}}|AIza[0-9A-Za-z_-]{{30,}}|glpat-[A-Za-z0-9_-]{{16,}}|npm_[A-Za-z0-9]{{30,}}|xapp-[A-Za-z0-9-]{{10,}}|[sr]k_(?:live|test)_[A-Za-z0-9]{{16,}}){B}"
        )),
        email: re(&format!(
            r"{B}[A-Za-z0-9._%+-]+@([A-Za-z0-9-]+(?:\.[A-Za-z0-9-]+)*\.[A-Za-z]{{2,}}){B}"
        )),
        bare_scheme: re("(?i)^(Bearer|Basic|Digest|Negotiate)$"),
    }
});

/// Texte sans ses secrets reconnaissables (voir l'en-tête du module).
pub fn redact(text: &str) -> String {
    let r = &*RULES;
    let out = r.pem.replace_all(
        text,
        format!("-----BEGIN PRIVATE KEY-----{MASK}-----END PRIVATE KEY-----"),
    );
    // `Authorization: Bearer …` (avant les clés : la valeur commence par le schéma).
    let out = r.scheme.replace_all(&out, format!("$1 {MASK}"));
    let out = r.jwt.replace_all(&out, MASK);
    let out = r.userinfo.replace_all(&out, format!("$1:{MASK}@"));
    // XML des fichiers .NET : `<add key="ClearTextPassword" value="…" />`.
    let out = r.xml.replace_all(&out, |c: &Captures| format!("{}\"{MASK}\"", &c[1]));
    let out = r.json.replace_all(&out, |c: &Captures| format!("{}\"{MASK}\"", &c[1]));
    let out = r.pair.replace_all(&out, |c: &Captures| {
        let (key, value) = (&c[1], &c[2]);
        let bare = value.trim_matches(|ch| ch == '"' || ch == '\'');
        // Déjà masquée (JSON ci-dessus, jeton `Bearer`) : gardée telle quelle.
        if bare == MASK || r.bare_scheme.is_match(value) {
            format!("{key}{value}")
        } else {
            format!("{key}{MASK}")
        }
    });
    // Adresse d'un webhook Slack : le chemin est le secret.
    let out = r.slack_hook.replace_all(&out, format!("${{1}}{MASK}"));
    let out = r.prefixed.replace_all(&out, MASK);
    // Adresses e-mail : la personne est masquée, le domaine gardé (utile au diagnostic).
    let out = r.email.replace_all(&out, format!("{MASK}@$1"));
    out.into_owned()
}

/// Mot de passe ou jeton d'une adresse (`https://user:jeton@hôte/…`), à masquer.
pub fn url_credentials(url: &str) -> Option<String> {
    let rest = url.split_once("://")?.1;
    let userinfo = rest.split('/').next()?.rsplit_once('@')?.0;
    let secret = userinfo.split_once(':').map(|(_, p)| p).unwrap_or(userinfo);
    (!secret.is_empty()).then(|| secret.to_string())
}

/// Masquage des valeurs connues de l'application, puis des secrets reconnaissables.
#[derive(Debug, Clone, Default)]
pub struct Redactor {
    /// Valeurs à masquer, les plus longues d'abord (une valeur peut en contenir une autre).
    values: Vec<String>,
}

impl Redactor {
    pub fn new() -> Self {
        Self::default()
    }

    /// Ajoute une valeur secrète (ignorée si elle a moins de [`MIN_LENGTH`] caractères).
    pub fn add(&mut self, value: &str) {
        let value = value.trim();
        if value.chars().count() < MIN_LENGTH || self.values.iter().any(|v| v == value) {
            return;
        }
        self.values.push(value.to_string());
        self.values.sort_by_key(|v| std::cmp::Reverse(v.len()));
    }

    pub fn with_values<S: AsRef<str>>(mut self, values: impl IntoIterator<Item = S>) -> Self {
        for value in values {
            self.add(value.as_ref());
        }
        self
    }

    /// Valeurs connues seulement.
    pub fn mask(&self, text: &str) -> String {
        let mut out = text.to_string();
        for value in &self.values {
            if out.contains(value.as_str()) {
                out = out.replace(value.as_str(), MASK);
            }
        }
        out
    }

    /// Valeurs connues, puis secrets reconnaissables ([`redact`]).
    pub fn redact(&self, text: &str) -> String {
        redact(&self.mask(text))
    }
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;

    use super::*;

    #[derive(Deserialize)]
    struct Case {
        name: String,
        input: String,
        expected: String,
    }

    /// Mêmes cas que les tests de `@bestiaire/ai` : les deux masquages restent identiques.
    #[test]
    fn cas_communs_avec_l_interface() {
        let cases: Vec<Case> =
            serde_json::from_str(include_str!("../../../packages/ai/src/redact.cases.json")).unwrap();
        assert!(cases.len() > 10);
        for case in cases {
            assert_eq!(redact(&case.input), case.expected, "{}", case.name);
        }
    }

    /// Assemblée ici, pas dans les cas communs : la protection de GitHub prend une clé factice
    /// écrite d'un trait pour une vraie.
    #[test]
    fn cle_stripe() {
        for prefix in ["sk_live_", "rk_live_", "sk_test_"] {
            let key = format!("{prefix}{}", "A".repeat(24));
            assert_eq!(redact(&format!("charge {key} done")), format!("charge {MASK} done"));
        }
    }

    #[test]
    fn valeurs_connues() {
        let redactor = Redactor::new().with_values(["ab", "s3cr3t", "s3cr3t-long"]);
        assert_eq!(redactor.mask("ab s3cr3t-long et s3cr3t"), "ab •••••• et ••••••");
        let redactor = Redactor::new().with_values(["hunter22"]);
        assert_eq!(
            redactor.redact("mdp hunter22, Password=autre"),
            format!("mdp {MASK}, Password={MASK}")
        );
    }

    #[test]
    fn identifiants_dans_une_url() {
        assert_eq!(
            url_credentials("https://bot:ghp_123@github.com/a/b.git").as_deref(),
            Some("ghp_123")
        );
        assert_eq!(
            url_credentials("https://ghp_456@github.com/a/b").as_deref(),
            Some("ghp_456")
        );
        assert_eq!(url_credentials("https://github.com/a/b"), None);
        assert_eq!(url_credentials("git@github.com:a/b.git"), None);
    }
}
