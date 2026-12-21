/**
 * Notes de version traduites : langue des notes d'une application (scripts/notes-traduites.json)
 * et traductions lues dans son dépôt, un fichier Markdown par langue, une section
 * « ## <version> » par version (format des changelogs traduits de Baku :
 * src/help/changelog/<langue>.md). Module sans entrée-sortie (hors lecture du réglage), partagé
 * par scripts/recuperer-releases.mjs, scripts/manifeste.mjs et leurs tests.
 */
import { readFile } from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { nettoyerNotes } from './releases.mjs';

/** Langues du site (src/i18n/langues.ts). */
export const LANGUES_SITE = ['fr', 'en', 'sr'];

export const FICHIER_NOTES_TRADUITES = path.resolve(
  path.dirname(fileURLToPath(import.meta.url)),
  '../notes-traduites.json',
);

const REGLAGE_PAR_DEFAUT = {
  langueParDefaut: 'fr',
  fichiers: 'src/help/changelog/{langue}.md',
  applications: {},
};

/** Vérifie le réglage ; les valeurs absentes prennent celles par défaut. */
export function validerNotesTraduites(contenu) {
  const reglage = { ...REGLAGE_PAR_DEFAUT, ...(contenu ?? {}) };
  const langue = (valeur, ou) => {
    if (!LANGUES_SITE.includes(valeur))
      throw new Error(`notes-traduites.json : langue inconnue « ${valeur} » (${ou}).`);
  };
  langue(reglage.langueParDefaut, 'langueParDefaut');
  if (typeof reglage.fichiers !== 'string' || !reglage.fichiers.includes('{langue}'))
    throw new Error('notes-traduites.json : « fichiers » doit contenir {langue}.');
  for (const [app, valeur] of Object.entries(reglage.applications ?? {})) {
    if (valeur?.langue !== undefined) langue(valeur.langue, app);
    const fichiers = valeur?.fichiers;
    if (fichiers !== undefined && fichiers !== false && typeof fichiers !== 'string')
      throw new Error(`notes-traduites.json : « fichiers » de ${app} : un texte, ou false.`);
  }
  return reglage;
}

/** Le réglage (celui par défaut si le fichier manque). */
export async function lireNotesTraduites(fichier = FICHIER_NOTES_TRADUITES) {
  const texte = await readFile(fichier, 'utf8').catch(() => null);
  return validerNotesTraduites(texte ? JSON.parse(texte) : null);
}

/**
 * Ce qui vaut pour une application : la langue de ses notes et, pour chaque autre langue du
 * site, le chemin de sa traduction dans le dépôt (`false` dans le réglage : aucune).
 */
export function notesDeLApplication(reglage, app) {
  const propre = reglage.applications?.[app] ?? {};
  const langue = propre.langue ?? reglage.langueParDefaut;
  const modele = propre.fichiers === undefined ? reglage.fichiers : propre.fichiers;
  const fichiers = {};
  if (modele)
    for (const autre of LANGUES_SITE)
      if (autre !== langue) fichiers[autre] = modele.replaceAll('{langue}', autre);
  return { langue, fichiers };
}

/**
 * Texte sans commentaires HTML : retirés jusqu'à ce qu'il n'en reste plus (un commentaire
 * imbriqué en laisserait un en un seul passage), puis un commentaire non fermé ôte la fin.
 */
export function sansCommentaires(texte) {
  let avant;
  let resultat = texte;
  do {
    avant = resultat;
    resultat = resultat.replace(/<!--[\s\S]*?-->/g, '');
  } while (resultat !== avant);
  const ouvert = resultat.indexOf('<!--');
  return ouvert === -1 ? resultat : resultat.slice(0, ouvert);
}

const TITRE_VERSION = /^##\s+\[?v?(\d+\.\d+\.\d+[^\]\s)]*)\]?/;

/**
 * Notes traduites de chaque version d'un changelog traduit : `Map` version → Markdown nettoyé
 * comme celui des releases (`nettoyerNotes`). Les commentaires (consignes, squelettes à
 * traduire) sont ignorés ; une version sans aucun texte, rien que des titres, n'est pas
 * traduite.
 */
export function traductionsDuChangelog(markdown) {
  const sections = new Map();
  let version = null;
  let lignes = [];
  const fermer = () => {
    if (version && !sections.has(version)) sections.set(version, lignes.join('\n'));
  };
  for (const ligne of sansCommentaires(markdown ?? '').split(/\r?\n/)) {
    const titre = TITRE_VERSION.exec(ligne);
    if (titre) {
      fermer();
      version = titre[1];
      lignes = [];
    } else if (/^#\s/.test(ligne)) {
      fermer();
      version = null;
    } else if (version) lignes.push(ligne);
  }
  fermer();
  const traductions = new Map();
  for (const [v, texte] of sections) {
    const notes = nettoyerNotes(texte, v);
    const contenu = notes.split('\n').some((l) => l.trim() && !/^#{1,6}\s/.test(l.trim()));
    if (contenu) traductions.set(v, notes);
  }
  return traductions;
}

/**
 * L'historique avec ses traductions : `traductions: { en: '…', sr: '…' }` pour les versions
 * traduites (les autres n'en ont pas). `parLangue` : langue → `Map` de traductionsDuChangelog.
 */
export function avecTraductions(historique, parLangue) {
  return historique.map((entree) => {
    const reste = { ...entree };
    delete reste.traductions;
    const traductions = {};
    for (const [langue, versions] of Object.entries(parLangue)) {
      const texte = versions?.get(entree.version);
      if (texte) traductions[langue] = texte;
    }
    return Object.keys(traductions).length ? { ...reste, traductions } : reste;
  });
}
