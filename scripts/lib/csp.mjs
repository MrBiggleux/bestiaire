/**
 * Politique de sécurité du contenu (Content-Security-Policy) du site construit, posée dans
 * `index.html` par une balise <meta> : le site ne charge aucune ressource extérieure, le
 * navigateur n'a donc rien d'autre à accepter que ses propres fichiers. Module sans
 * entrée-sortie, appelé par le plugin `politiqueDeContenu` de vite.config.ts et testé.
 *
 * Posée à la construction seulement : en développement, Vite injecte des scripts et des styles
 * en ligne et ouvre une WebSocket, que cette politique refuserait.
 *
 * Limite d'une balise <meta> : `frame-ancestors` (interdire l'affichage dans un cadre),
 * `report-uri` et `sandbox` y sont ignorés ; ils ne se règlent que par un en-tête HTTP de
 * l'hébergeur.
 */
import { createHash } from 'node:crypto';

/** Scripts en ligne (sans `src`) d'une page : leur texte exact, entre les balises. */
export function scriptsEnLigne(html) {
  return [...html.matchAll(/<script\b(?![^>]*\bsrc\s*=)[^>]*>([\s\S]*?)<\/script\s*>/gi)].map(
    ([, code]) => code,
  );
}

/**
 * Sources de script des scripts en ligne de la page (`'sha256-…'`) : le navigateur n'exécute
 * que ceux dont le texte a exactement cette empreinte (le script du thème d'index.html), sans
 * ouvrir la porte à tous les scripts en ligne (`'unsafe-inline'`).
 */
export function empreintesDesScripts(html) {
  return scriptsEnLigne(html).map(
    (code) => `'sha256-${createHash('sha256').update(code, 'utf8').digest('base64')}'`,
  );
}

/**
 * La politique d'une page, la plus stricte que le site permette :
 *
 * - `default-src 'none'` : rien n'est permis sans être nommé ci-dessous (ni cadre, ni objet, ni
 *   police, ni média, ni worker) ;
 * - `script-src` : les fichiers du site et les scripts en ligne de la page, par leur empreinte ;
 * - `style-src 'self'` : les feuilles du site seulement (React pose les styles des éléments par
 *   le DOM, ce que la politique ne concerne pas) ;
 * - `img-src 'self' data:` : les images du site, et le motif du héros, écrit en `data:` dans
 *   la feuille de style ;
 * - `connect-src 'self'` : la lecture du manifeste des téléchargements ;
 * - `base-uri 'none'`, `form-action 'none'` : ni balise <base>, ni formulaire.
 */
export function politiqueDeContenu(html) {
  return [
    "default-src 'none'",
    ["script-src 'self'", ...new Set(empreintesDesScripts(html))].join(' '),
    "style-src 'self'",
    "img-src 'self' data:",
    "connect-src 'self'",
    "base-uri 'none'",
    "form-action 'none'",
  ].join('; ');
}

const ENCODAGE = /<meta\s+charset=[^>]*>/i;

/**
 * La page avec sa politique, dans une balise <meta> placée juste après celle de l'encodage :
 * avant tout script et toute feuille de style, qu'elle doit gouverner. Échoue plutôt que de
 * publier une page sans politique, ou avec une politique qui casserait la page (style en ligne).
 */
export function avecPolitique(html) {
  if (/http-equiv\s*=\s*["']?content-security-policy/i.test(html))
    throw new Error('index.html porte déjà une Content-Security-Policy.');
  if (/<style\b/i.test(html) || /<[^>]+\sstyle\s*=/i.test(html))
    throw new Error(
      'index.html contient un style en ligne, que la Content-Security-Policy refuserait : le mettre dans une feuille de style.',
    );
  if (!ENCODAGE.test(html))
    throw new Error('index.html : balise <meta charset> introuvable, où poser la politique ?');
  const balise = `<meta http-equiv="Content-Security-Policy" content="${politiqueDeContenu(html)}" />`;
  return html.replace(ENCODAGE, (encodage) => `${encodage}\n    ${balise}`);
}
