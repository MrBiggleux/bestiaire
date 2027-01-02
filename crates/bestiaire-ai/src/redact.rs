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

/// Noms de champs dont la valeur est secrète (`Password=`, `"api_key":`, `token:`…), reconnus
/// aussi à la fin d'un nom composé (`dbPassword`, `SmtpPassword`, `JwtSecret`, `githubToken`).
const SECRET_KEYS: &str = "(?:password|passwd|pwd|pass[_-]?phrase|secret|client[_-]?secret|token|access[_-]?token|refresh[_-]?token|id[_-]?token|api[_-]?key|apikey|access[_-]?key|secret[_-]?key|private[_-]?key|authorization|credentials?|cookie|set-cookie|session[_-]?id|signature|auth[_-]?token|clear[_-]?text[_-]?password|account[_-]?key|shared[_-]?access[_-]?key|shared[_-]?access[_-]?signature)";

/// Noms trop courts pour être reconnus à la fin d'un autre mot (`bypass`, `Texas`) : mot entier.
const WHOLE_KEYS: &str = "(?:pass|sas|sig|_auth)";

/// Limite de mot ASCII, comme `\b` en JavaScript.
const B: &str = r"(?-u:\b)";

/// Mots qui, devant `token`, désignent autre chose qu'un secret : jeton d'annulation d'une
/// tâche (`cancellationToken` de .NET), curseur de pagination (`nextPageToken`,
/// `continuationToken`).
const HARMLESS_BEFORE_TOKEN: [&str; 3] = ["cancellation", "continuation", "page"];

/// Caractères relus devant une correspondance pour retrouver le début du nom du champ.
const LOOK_BACK: usize = 64;

/// Valeurs qui ne sont jamais un secret (`withCredentials: true`, `cancellationToken = default`).
const HARMLESS_VALUES: [&str; 7] = ["true", "false", "null", "none", "nil", "undefined", "default"];

/// Le champ trouvé n'est-il qu'un homonyme sans secret ? `before` : le texte qui précède, `key` :
/// le début de la correspondance (fin du nom, séparateur), `value` : sa valeur. Sans cela, le
/// code envoyé à un modèle perdait ses `cancellationToken` et ses booléens.
fn harmless(before: &str, key: &str, value: &str) -> bool {
    let bare = value
        .trim()
        .trim_start_matches(['"', '\''])
        .trim_end_matches(['"', '\'', ';'])
        .to_lowercase();
    if HARMLESS_VALUES.contains(&bare.as_str()) {
        return true;
    }
    let word = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '-';
    let start = before.len() - before.chars().rev().take_while(|c| word(*c)).count();
    let end = key.trim_start_matches(['"', '\'']);
    let end = &end[..end
        .find(|c: char| !(word(c) || c == '.' || c == ':'))
        .unwrap_or(end.len())];
    let name: String = before[start..]
        .chars()
        .chain(end.chars())
        .filter(char::is_ascii_alphanumeric)
        .collect::<String>()
        .to_lowercase();
    name.strip_suffix("token")
        .is_some_and(|prefix| HARMLESS_BEFORE_TOKEN.iter().any(|word| prefix.ends_with(word)))
}

struct Rules {
    pem: Regex,
    scheme: Regex,
    jwt: Regex,
    userinfo: Regex,
    header: Regex,
    xml: Regex,
    json: Regex,
    connection: Regex,
    pair: Regex,
    slack_hook: Regex,
    discord_hook: Regex,
    prefixed: Regex,
    email: Regex,
    bare_scheme: Regex,
    masked_scheme: Regex,
}

static RULES: LazyLock<Rules> = LazyLock::new(|| {
    let re = |pattern: &str| Regex::new(pattern).expect("motif de masquage");
    // Nom d'un champ secret écrit `clé=valeur` : nom composé, ou mot entier (après `_` compris).
    let pair_key = format!("(?:{SECRET_KEYS}|(?:{B}|_){WHOLE_KEYS}){B}");
    Rules {
        pem: re(
            r"(?s)-----BEGIN [A-Z ]*PRIVATE KEY(?: BLOCK)?-----.*?(?:-----END [A-Z ]*PRIVATE KEY(?: BLOCK)?-----|\z)",
        ),
        scheme: re(&format!(
            r"{B}(Bearer|Basic|Digest|Negotiate)\s+[A-Za-z0-9._~+/=-]{{8,}}"
        )),
        jwt: re(&format!(
            r"{B}eyJ[A-Za-z0-9_-]{{5,}}\.eyJ[A-Za-z0-9_-]{{5,}}\.[A-Za-z0-9_-]*"
        )),
        userinfo: re(&format!(r"(?i){B}([a-z][a-z0-9+.-]*://[^\s:/@]+):[^\s@/]+@")),
        header: re(&format!(
            r#"(?i)({B}(?:(?:proxy-)?authorization|(?:set-)?cookie)[ \t]*:[ \t]*)([^\s"'][^\r\n]*)"#
        )),
        xml: re(&format!(
            r#"(?i)({B}(?:key|name)\s*=\s*["'][^"'<>]*(?:{SECRET_KEYS}|{WHOLE_KEYS})["']\s+value\s*=\s*)("[^"]*"|'[^']*')"#
        )),
        json: re(&format!(
            r#"(?i)("(?:[A-Za-z0-9_.:-]*{SECRET_KEYS}|{WHOLE_KEYS})"\s*:\s*)("(?:[^"\\]|\\.)*")"#
        )),
        connection: re(&format!(r#"(?i)({pair_key}[ \t]*=[ \t]*)([^\s;"'=][^;\r\n"'=]*);"#)),
        pair: re(&format!(
            r#"(?i)({pair_key}["']?\s*[=:]\s*)("[^"]*"|'[^']*'|[^\s;,&"'}}\])]+)"#
        )),
        slack_hook: re(&format!(
            r"(?i)({B}hooks\.slack\.com/(?:services|workflows|triggers)/)[A-Za-z0-9/_-]+"
        )),
        discord_hook: re(&format!(
            r"(?i)({B}discord(?:app)?\.com/api/(?:v\d+/)?webhooks/)[A-Za-z0-9/_-]+"
        )),
        prefixed: re(&format!(
            r"{B}(?:sk-(?:ant-)?[A-Za-z0-9_-]{{16,}}|gh[pousr]_[A-Za-z0-9]{{20,}}|github_pat_[A-Za-z0-9_]{{20,}}|xox[abprs]-[A-Za-z0-9-]{{10,}}|AKIA[0-9A-Z]{{16}}|AIza[0-9A-Za-z_-]{{30,}}|glpat-[A-Za-z0-9_-]{{16,}}|npm_[A-Za-z0-9]{{30,}}|xapp-[A-Za-z0-9-]{{10,}}|[sr]k_(?:live|test)_[A-Za-z0-9]{{16,}}|hf_[A-Za-z0-9]{{30,}}|SG\.[A-Za-z0-9_-]{{16,}}\.[A-Za-z0-9_-]{{16,}}){B}"
        )),
        // Sans regard en arrière ici : le caractère qui précède la partie locale est capturé.
        email: re(&format!(
            r"(^|[^A-Za-z0-9._%+-])[A-Za-z0-9._%+-]+@([A-Za-z0-9-]+(?:\.[A-Za-z0-9-]+)*\.[A-Za-z]{{2,}}){B}"
        )),
        bare_scheme: re("(?i)^(Bearer|Basic|Digest|Negotiate)$"),
        masked_scheme: re(&format!("(?i)^(?:Bearer|Basic|Digest|Negotiate) {MASK}")),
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
    // En-têtes `Authorization`, `Proxy-Authorization`, `Cookie` et `Set-Cookie` : toute la valeur,
    // jusqu'à la fin de la ligne (schémas `token`, `ApiKey`, `SSWS`…, plusieurs cookies). Un
    // schéma connu déjà masqué ci-dessus est gardé tel quel.
    let out = r.header.replace_all(&out, |c: &Captures| {
        if r.masked_scheme.is_match(&c[2]) {
            c[0].to_string()
        } else {
            format!("{}{MASK}", &c[1])
        }
    });
    // XML des fichiers .NET : `<add key="ClearTextPassword" value="…" />`.
    let out = r.xml.replace_all(&out, |c: &Captures| format!("{}\"{MASK}\"", &c[1]));
    let out = r.json.replace_all(&out, |c: &Captures| {
        if harmless("", &c[1], &c[2]) {
            c[0].to_string()
        } else {
            format!("{}\"{MASK}\"", &c[1])
        }
    });
    // Texte qui précède une correspondance (début du nom du champ), pour `harmless`.
    let before = |text: &'_ str, c: &Captures| -> String {
        let end = c.get(0).map_or(0, |m| m.start());
        let mut start = end.saturating_sub(LOOK_BACK);
        while !text.is_char_boundary(start) {
            start += 1;
        }
        text[start..end].to_string()
    };
    // Chaîne de connexion `clé=valeur;` : la valeur peut contenir des espaces, jusqu'au `;`.
    let out = {
        let text: &str = &out;
        r.connection
            .replace_all(text, |c: &Captures| {
                if harmless(&before(text, c), &c[1], &c[2]) {
                    c[0].to_string()
                } else {
                    format!("{}{MASK};", &c[1])
                }
            })
            .into_owned()
    };
    let text: &str = &out;
    let out = r.pair.replace_all(text, |c: &Captures| {
        let (key, value) = (&c[1], &c[2]);
        let bare = value.trim_matches(|ch| ch == '"' || ch == '\'');
        // Déjà masquée (JSON ci-dessus, jeton `Bearer`), ou homonyme sans secret : gardée.
        if bare == MASK || r.bare_scheme.is_match(value) || harmless(&before(text, c), key, value) {
            format!("{key}{value}")
        } else {
            format!("{key}{MASK}")
        }
    });
    // Adresse d'un webhook Slack : le chemin est le secret.
    let out = r.slack_hook.replace_all(&out, format!("${{1}}{MASK}"));
    // Adresse d'un webhook Discord : identifiant et jeton.
    let out = r.discord_hook.replace_all(&out, format!("${{1}}{MASK}"));
    let out = r.prefixed.replace_all(&out, MASK);
    // Adresses e-mail : la personne est masquée, le domaine gardé (utile au diagnostic).
    let out = r.email.replace_all(&out, format!("${{1}}{MASK}@$2"));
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

    /// Assemblés ici pour la même raison : jetons Hugging Face et SendGrid, webhook Discord.
    #[test]
    fn jetons_hugging_face_et_sendgrid() {
        let hf = format!("hf_{}", "a1B2".repeat(9));
        assert_eq!(redact(&format!("login {hf} ok")), format!("login {MASK} ok"));
        let sendgrid = [
            "SG",
            "a1B2-c3D4_e5F6g7H8i9J0k",
            "L1m2N3o4P5q6R7s8T9u0-V1w2X3y4Z5_a6B7c8D9e0F",
        ]
        .join(".");
        assert_eq!(redact(&format!("key {sendgrid} sent")), format!("key {MASK} sent"));
        // Trop court pour un jeton : gardé.
        assert_eq!(redact("hf_hub and SG.1 stay"), "hf_hub and SG.1 stay");
    }

    #[test]
    fn webhook_discord() {
        for base in [
            "discord.com/api",
            "discordapp.com/api",
            "canary.discord.com/api",
            "discord.com/api/v10",
        ] {
            let address = format!(
                "https://{base}/{}/123456789012345678/aB-cD_{}",
                "webhooks",
                "x".repeat(20)
            );
            assert_eq!(
                redact(&format!("POST {address} ok")),
                format!("POST https://{base}/webhooks/{MASK} ok")
            );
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
