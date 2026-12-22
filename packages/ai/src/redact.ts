/**
 * Masquage des secrets avant tout envoi à un modèle d'IA, repris de Loginu `src/lib/redact.ts`
 * (mêmes motifs que `redact` du crate `bestiaire-ai`, cas communs dans `redact.cases.json`) :
 * mots de passe et jetons écrits `clé=valeur` (chaînes de connexion, JSON, en-têtes), jetons
 * `Bearer`, JWT, identifiants dans une adresse, clés d'API reconnaissables à leur préfixe, clés
 * privées PEM et adresses e-mail (le domaine est gardé). Valeurs connues de l'application
 * (macros secrètes de Makeneko) : `maskValues`, `createRedactor`. Le modèle voit `••••••`.
 */

export const MASK = '••••••';

/** Longueur minimale d'une valeur connue masquée (comme `MIN_LENGTH` du crate). */
export const MIN_LENGTH = 3;

/** Noms de champs dont la valeur est secrète (`Password=`, `"api_key":`, `token:`…). */
const SECRET_KEYS =
  '(?:password|passwd|pwd|pass|secret|client[_-]?secret|token|access[_-]?token|refresh[_-]?token|id[_-]?token|api[_-]?key|apikey|access[_-]?key|secret[_-]?key|private[_-]?key|authorization|credentials?|cookie|set-cookie|session[_-]?id|sas|sig|signature|auth[_-]?token|_auth|clear[_-]?text[_-]?password|account[_-]?key|shared[_-]?access[_-]?key|shared[_-]?access[_-]?signature)';

const RULES: [RegExp, string | ((...groups: string[]) => string)][] = [
  // Clés privées PEM, en entier.
  [
    /-----BEGIN [A-Z ]*PRIVATE KEY-----[\s\S]*?-----END [A-Z ]*PRIVATE KEY-----/g,
    `-----BEGIN PRIVATE KEY-----${MASK}-----END PRIVATE KEY-----`,
  ],
  // `Authorization: Bearer …`, `Basic …` (avant les clés : la valeur commence par le schéma).
  [/\b(Bearer|Basic|Digest|Negotiate)\s+[A-Za-z0-9._~+/=-]{8,}/g, `$1 ${MASK}`],
  // JWT (en-tête et charge utile en base64url commençant par `{"`).
  [/\beyJ[\w-]{5,}\.eyJ[\w-]{5,}\.[\w-]*/g, MASK],
  // Identifiants dans une adresse : `scheme://user:mot-de-passe@hôte`.
  [/\b([a-z][a-z0-9+.-]*:\/\/[^\s:/@]+):[^\s@/]+@/gi, `$1:${MASK}@`],
  // XML des fichiers .NET : `<add key="ClearTextPassword" value="…" />` (nuget.config, app.config).
  [
    new RegExp(
      `(\\b(?:key|name)\\s*=\\s*["'][^"'<>]*${SECRET_KEYS}["']\\s+value\\s*=\\s*)("[^"]*"|'[^']*')`,
      'gi',
    ),
    (_match, key: string) => `${key}"${MASK}"`,
  ],
  // JSON et YAML : `"password": "…"`, `password: …`.
  [
    new RegExp(`("${SECRET_KEYS}"\\s*:\\s*)"(?:[^"\\\\]|\\\\.)*"`, 'gi'),
    (_match, key: string) => `${key}"${MASK}"`,
  ],
  // `clé=valeur` (chaînes de connexion, paramètres d'URL, en-têtes, logfmt).
  [
    new RegExp(
      `((?:\\b|_)${SECRET_KEYS}\\b["']?\\s*[=:]\\s*)("[^"]*"|'[^']*'|[^\\s;,&"'}\\])]+)`,
      'gi',
    ),
    (_match, key: string, value: string) =>
      // Déjà masquée (JSON ci-dessus, jeton `Bearer`) : gardée telle quelle.
      value.replace(/^["']+|["']+$/g, '') === MASK ||
      /^(Bearer|Basic|Digest|Negotiate)$/i.test(value)
        ? `${key}${value}`
        : `${key}${MASK}`,
  ],
  // Adresse d'un webhook Slack : le chemin est le secret.
  [/(\bhooks\.slack\.com\/(?:services|workflows|triggers)\/)[A-Za-z0-9/_-]+/gi, `$1${MASK}`],
  // Clés reconnaissables à leur préfixe (Anthropic, OpenAI, GitHub, GitLab, Slack, AWS, Google,
  // npm, Stripe).
  [
    /\b(?:sk-(?:ant-)?[A-Za-z0-9_-]{16,}|gh[pousr]_[A-Za-z0-9]{20,}|github_pat_\w{20,}|xox[abprs]-[A-Za-z0-9-]{10,}|AKIA[0-9A-Z]{16}|AIza[0-9A-Za-z_-]{30,}|glpat-[A-Za-z0-9_-]{16,}|npm_[A-Za-z0-9]{30,}|xapp-[A-Za-z0-9-]{10,}|[sr]k_(?:live|test)_[A-Za-z0-9]{16,})\b/g,
    MASK,
  ],
  // Adresses e-mail : la personne est masquée, le domaine gardé (utile au diagnostic).
  [/\b[A-Za-z0-9._%+-]+@([A-Za-z0-9-]+(?:\.[A-Za-z0-9-]+)*\.[A-Za-z]{2,})\b/g, `${MASK}@$1`],
];

/** Texte sans ses secrets reconnaissables (voir l'en-tête du module). */
export function redact(text: string): string {
  let out = text;
  for (const [pattern, replacement] of RULES)
    out = out.replace(pattern, replacement as (substring: string, ...args: string[]) => string);
  return out;
}

/** Valeurs à masquer : nettoyées, assez longues, sans doublon, les plus longues d'abord. */
function secretValues(values: Iterable<string>): string[] {
  return [...new Set([...values].map((v) => v.trim()))]
    .filter((v) => [...v].length >= MIN_LENGTH)
    .sort((a, b) => b.length - a.length);
}

/** Texte débarrassé des valeurs connues (macros secrètes, jeton d'un compte…). */
export function maskValues(text: string, values: Iterable<string>): string {
  return secretValues(values).reduce((out, v) => out.split(v).join(MASK), text);
}

/** Masquage des valeurs connues, puis des secrets reconnaissables (`Redactor` du crate). */
export function createRedactor(values: Iterable<string>): (text: string) => string {
  const known = secretValues(values);
  return (text) => redact(maskValues(text, known));
}

/** Mot de passe ou jeton d'une adresse (`https://user:jeton@hôte/…`), à masquer. */
export function urlCredentials(url: string): string | undefined {
  const rest = url.split('://')[1];
  if (rest === undefined || !url.includes('://')) return undefined;
  const authority = rest.split('/')[0];
  const at = authority.lastIndexOf('@');
  if (at < 0) return undefined;
  const userinfo = authority.slice(0, at);
  const colon = userinfo.indexOf(':');
  const secret = colon < 0 ? userinfo : userinfo.slice(colon + 1);
  return secret === '' ? undefined : secret;
}
