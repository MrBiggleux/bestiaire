/**
 * Préchargement du lot de textes de la langue du visiteur (src/i18n/lots/<langue>.ts).
 *
 * Le site ne charge qu'une langue, dans un fichier à part. Sans aide, le navigateur ne le
 * découvre qu'une fois le script du site téléchargé et exécuté : deux téléchargements l'un
 * derrière l'autre. Le petit script en ligne d'index.html choisit donc la langue tout de suite
 * et demande son lot en même temps que le script du site ; il lui faut pour cela l'adresse de
 * chaque lot, que Vite ne connaît qu'à la construction (le nom du fichier porte une empreinte).
 * Module sans entrée-sortie, appelé par le plugin `lotsDeLangue` de vite.config.ts et testé.
 */

import { scriptsEnLigne } from './csp.mjs';

/** Ce que le script d'index.html contient avant la construction : une liste vide. */
const REPERE = /\/\*LOTS_DE_LANGUE\*\/\s*\{\}/;

const LOT = /\/src\/i18n\/lots\/([a-z]+)\.ts$/;

/**
 * Les lots de langue parmi les fichiers produits par Vite : `{ fr: 'assets/fr-….js', … }`.
 * `fichiers` est le « bundle » de Rollup (chaque lot y est un « chunk » dont le module d'entrée,
 * `facadeModuleId`, est le fichier de la langue).
 *
 * @param {Record<string, { type: string, fileName: string, facadeModuleId?: string | null }>} fichiers
 * @returns {Record<string, string>}
 */
export function adressesDesLots(fichiers) {
  const lots = {};
  for (const fichier of Object.values(fichiers)) {
    if (fichier.type !== 'chunk' || !fichier.facadeModuleId) continue;
    const langue = LOT.exec(fichier.facadeModuleId.replaceAll('\\', '/'))?.[1];
    if (langue) lots[langue] = fichier.fileName;
  }
  return lots;
}

/**
 * La page avec l'adresse des lots écrite dans son script. `base` est le préfixe des adresses du
 * site (`./` : relatives à la page, comme les autres fichiers). Refuse une page sans repère, ou
 * une langue attendue sans lot : mieux vaut une construction qui échoue qu'un préchargement qui
 * ne fait plus rien sans que personne le voie.
 *
 * @param {string} html
 * @param {Record<string, string>} lots
 * @param {{ base?: string, langues?: string[] }} [options]
 */
export function avecLots(html, lots, { base = './', langues = [] } = {}) {
  if (!REPERE.test(html)) {
    throw new Error('index.html : repère /*LOTS_DE_LANGUE*/ {} introuvable.');
  }
  const manquantes = langues.filter((langue) => !lots[langue]);
  if (manquantes.length > 0) {
    throw new Error(`Lot de textes introuvable pour : ${manquantes.join(', ')}.`);
  }
  const adresses = Object.fromEntries(
    Object.entries(lots)
      .sort(([a], [b]) => a.localeCompare(b))
      .map(([langue, fichier]) => [langue, base + fichier]),
  );
  // `<` échappé : une adresse ne doit jamais pouvoir fermer la balise <script>.
  return html.replace(REPERE, () => JSON.stringify(adresses).replaceAll('<', '\\u003c'));
}

/**
 * Le script en ligne d'index.html (le seul sans `src`), pour les tests. Même lecture que celle
 * qui calcule son empreinte pour la Content-Security-Policy (csp.mjs) : une seule façon de
 * reconnaître une balise <script>, quelle que soit sa casse.
 */
export function scriptEnLigne(html) {
  return scriptsEnLigne(html)[0] ?? '';
}
