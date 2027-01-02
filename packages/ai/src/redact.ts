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

/**
 * Noms de champs dont la valeur est secrète (`Password=`, `"api_key":`, `token:`…), reconnus aussi
 * à la fin d'un nom composé (`dbPassword`, `SmtpPassword`, `JwtSecret`, `githubToken`).
 */
const SECRET_KEYS =
  '(?:password|passwd|pwd|pass[_-]?phrase|secret|client[_-]?secret|token|access[_-]?token|refresh[_-]?token|id[_-]?token|api[_-]?key|apikey|access[_-]?key|secret[_-]?key|private[_-]?key|authorization|credentials?|cookie|set-cookie|session[_-]?id|signature|auth[_-]?token|clear[_-]?text[_-]?password|account[_-]?key|shared[_-]?access[_-]?key|shared[_-]?access[_-]?signature)';

/** Noms trop courts pour être reconnus à la fin d'un autre mot (`bypass`, `Texas`) : mot entier. */
const WHOLE_KEYS = '(?:pass|sas|sig|_auth)';

/** Nom d'un champ secret écrit `clé=valeur` : nom composé, ou mot entier (après `_` compris). */
const PAIR_KEY = `(?:${SECRET_KEYS}|(?:\\b|_)${WHOLE_KEYS})\\b`;

/** Schéma d'authentification dont le jeton est déjà masqué (`Bearer ••••••`). */
const MASKED_SCHEME = new RegExp(`^(?:Bearer|Basic|Digest|Negotiate) ${MASK}`, 'i');

const RULES: [RegExp, string | ((...groups: string[]) => string)][] = [
  // Clés privées PEM ou PGP, en entier ; sans ligne de fin (texte tronqué), jusqu'au bout du texte.
  [
    /-----BEGIN [A-Z ]*PRIVATE KEY(?: BLOCK)?-----[\s\S]*?(?:-----END [A-Z ]*PRIVATE KEY(?: BLOCK)?-----|$)/g,
    `-----BEGIN PRIVATE KEY-----${MASK}-----END PRIVATE KEY-----`,
  ],
  // `Authorization: Bearer …`, `Basic …` (avant les clés : la valeur commence par le schéma).
  [/\b(Bearer|Basic|Digest|Negotiate)\s+[A-Za-z0-9._~+/=-]{8,}/g, `$1 ${MASK}`],
  // JWT (en-tête et charge utile en base64url commençant par `{"`). Seul le premier `eyJ` d'une
  // suite de caractères est essayé (les suivants échoueraient au même endroit) : sans cela, une
  // longue suite `eyJ-eyJ-…` coûte un temps quadratique.
  [/\beyJ(?<!\beyJ[\w-]*?eyJ)[\w-]{5,}\.eyJ[\w-]{5,}\.[\w-]*/g, MASK],
  // Identifiants dans une adresse : `scheme://user:mot-de-passe@hôte`. Même précaution : un seul
  // essai par suite de caractères d'un schéma (`a.a.a.…`).
  [
    /\b([a-z](?<!\b[a-z][a-z0-9+.-]*?[a-z0-9+.-])[a-z0-9+.-]*:\/\/[^\s:/@]+):[^\s@/]+@/gi,
    `$1:${MASK}@`,
  ],
  // En-têtes `Authorization`, `Proxy-Authorization`, `Cookie` et `Set-Cookie` : toute la valeur,
  // jusqu'à la fin de la ligne (schémas `token`, `ApiKey`, `SSWS`…, plusieurs cookies). Un schéma
  // connu déjà masqué ci-dessus est gardé tel quel.
  [
    /(\b(?:(?:proxy-)?authorization|(?:set-)?cookie)[ \t]*:[ \t]*)([^\s"'][^\r\n]*)/gi,
    (match, key: string, value: string) => (MASKED_SCHEME.test(value) ? match : `${key}${MASK}`),
  ],
  // XML des fichiers .NET : `<add key="ClearTextPassword" value="…" />` (nuget.config, app.config).
  [
    new RegExp(
      `(\\b(?:key|name)\\s*=\\s*["'][^"'<>]*(?:${SECRET_KEYS}|${WHOLE_KEYS})["']\\s+value\\s*=\\s*)("[^"]*"|'[^']*')`,
      'gi',
    ),
    (_match, key: string) => `${key}"${MASK}"`,
  ],
  // JSON et YAML : `"password": "…"`, `password: …`.
  [
    new RegExp(
      `("(?:[A-Za-z0-9_.:-]*${SECRET_KEYS}|${WHOLE_KEYS})"\\s*:\\s*)"(?:[^"\\\\]|\\\\.)*"`,
      'gi',
    ),
    (_match, key: string) => `${key}"${MASK}"`,
  ],
  // Chaîne de connexion `clé=valeur;` : la valeur peut contenir des espaces, jusqu'au `;`.
  [new RegExp(`(${PAIR_KEY}[ \\t]*=[ \\t]*)[^\\s;"'=][^;\\r\\n"'=]*;`, 'gi'), `$1${MASK};`],
  // `clé=valeur` (chaînes de connexion, paramètres d'URL, en-têtes, logfmt).
  [
    new RegExp(`(${PAIR_KEY}["']?\\s*[=:]\\s*)("[^"]*"|'[^']*'|[^\\s;,&"'}\\])]+)`, 'gi'),
    (_match, key: string, value: string) =>
      // Déjà masquée (JSON ci-dessus, jeton `Bearer`) : gardée telle quelle.
      value.replace(/^["']+|["']+$/g, '') === MASK ||
      /^(Bearer|Basic|Digest|Negotiate)$/i.test(value)
        ? `${key}${value}`
        : `${key}${MASK}`,
  ],
  // Adresse d'un webhook Slack : le chemin est le secret.
  [/(\bhooks\.slack\.com\/(?:services|workflows|triggers)\/)[A-Za-z0-9/_-]+/gi, `$1${MASK}`],
  // Adresse d'un webhook Discord : identifiant et jeton.
  [/(\bdiscord(?:app)?\.com\/api\/(?:v\d+\/)?webhooks\/)[A-Za-z0-9/_-]+/gi, `$1${MASK}`],
  // Clés reconnaissables à leur préfixe (Anthropic, OpenAI, GitHub, GitLab, Slack, AWS, Google,
  // npm, Stripe, Hugging Face, SendGrid).
  [
    /\b(?:sk-(?:ant-)?[A-Za-z0-9_-]{16,}|gh[pousr]_[A-Za-z0-9]{20,}|github_pat_\w{20,}|xox[abprs]-[A-Za-z0-9-]{10,}|AKIA[0-9A-Z]{16}|AIza[0-9A-Za-z_-]{30,}|glpat-[A-Za-z0-9_-]{16,}|npm_[A-Za-z0-9]{30,}|xapp-[A-Za-z0-9-]{10,}|[sr]k_(?:live|test)_[A-Za-z0-9]{16,}|hf_[A-Za-z0-9]{30,}|SG\.[A-Za-z0-9_-]{16,}\.[A-Za-z0-9_-]{16,})\b/g,
    MASK,
  ],
  // Adresses e-mail : la personne est masquée, le domaine gardé (utile au diagnostic). La partie
  // locale commence là où commence la suite de ses caractères (comme `EMAIL_RE` de
  // `@bestiaire/connectors`) : avec `\b`, chaque mot d'une longue suite `a.a.a.…` sans `@` relançait
  // la lecture de toute la suite (temps quadratique).
  [
    /(?<![A-Za-z0-9._%+-])[A-Za-z0-9._%+-]+@([A-Za-z0-9-]+(?:\.[A-Za-z0-9-]+)*\.[A-Za-z]{2,})\b/g,
    `${MASK}@$1`,
  ],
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
