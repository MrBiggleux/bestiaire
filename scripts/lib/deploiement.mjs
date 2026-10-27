/**
 * Déploiement incrémental du site construit (`dist/`) chez un hébergeur : ce qui ne dépend
 * pas du protocole, testé (deploiement.test.mjs). Le transfert FTP est dans scripts/deployer.mjs.
 *
 * L'état du dernier déploiement (empreinte SHA-256 de chaque fichier envoyé) est gardé chez
 * l'hébergeur, dans `ETAT`. On n'envoie que les fichiers nouveaux ou modifiés, et on ne
 * supprime que des fichiers qu'un déploiement précédent a envoyés : rien d'autre du dossier
 * distant (`.htaccess`, autres sites…) n'est touché.
 */
import { createHash } from 'node:crypto';
import { createReadStream } from 'node:fs';
import { readdir } from 'node:fs/promises';
import path from 'node:path';
import { pipeline } from 'node:stream/promises';

/** Fichier d'état, à la racine du dossier distant. */
export const ETAT = '.deploiement-bestiaire.json';

/** Tous les fichiers d'un dossier, chemins relatifs avec `/`, triés. */
export async function listerFichiers(dossier) {
  const entrees = await readdir(dossier, { recursive: true, withFileTypes: true });
  return entrees
    .filter((entree) => entree.isFile())
    .map((entree) =>
      path.relative(dossier, path.join(entree.parentPath, entree.name)).split(path.sep).join('/'),
    )
    .sort();
}

async function empreinte(chemin) {
  const hachage = createHash('sha256');
  await pipeline(createReadStream(chemin), hachage);
  return hachage.digest('hex');
}

/** Empreinte de chaque fichier du dossier : { 'assets/index-abc.js': 'e3b0…' }. */
export async function inventaire(dossier) {
  const fichiers = {};
  for (const nom of await listerFichiers(dossier)) {
    fichiers[nom] = await empreinte(path.join(dossier, nom));
  }
  return fichiers;
}

/** Lit un fichier d'état ; `null` s'il est absent ou illisible (tout sera envoyé). */
export function lireEtat(texte) {
  try {
    const etat = JSON.parse(texte);
    return etat?.version === 1 && etat.fichiers && typeof etat.fichiers === 'object'
      ? etat.fichiers
      : null;
  } catch {
    return null;
  }
}

export function ecrireEtat(fichiers, date = new Date()) {
  return `${JSON.stringify({ version: 1, date: date.toISOString(), fichiers }, null, 2)}\n`;
}

/**
 * Ce qu'il faut envoyer et supprimer pour passer de `distant` (état du dernier déploiement,
 * `null` : inconnu) à `local`.
 *
 * Ordre des envois : les pages HTML en dernier, pour qu'elles ne désignent jamais un script ou
 * une feuille de style pas encore arrivés ; les suppressions viennent après tous les envois.
 */
export function planifier(local, distant) {
  const precedent = distant ?? {};
  const envois = Object.keys(local)
    .filter((nom) => precedent[nom] !== local[nom])
    .sort(
      (a, b) => Number(a.endsWith('.html')) - Number(b.endsWith('.html')) || a.localeCompare(b),
    );
  const suppressions = Object.keys(precedent)
    .filter((nom) => !(nom in local))
    .sort();
  return { envois, suppressions };
}

/**
 * Dossiers vidés par les suppressions (une ancienne version d'une application…), les plus
 * profonds d'abord, pour les retirer à leur tour.
 */
export function dossiersVides(suppressions, local) {
  const occupes = new Set();
  for (const nom of Object.keys(local)) {
    for (let i = nom.indexOf('/'); i !== -1; i = nom.indexOf('/', i + 1)) {
      occupes.add(nom.slice(0, i));
    }
  }
  const vides = new Set();
  for (const nom of suppressions) {
    for (let i = nom.indexOf('/'); i !== -1; i = nom.indexOf('/', i + 1)) {
      const dossier = nom.slice(0, i);
      if (!occupes.has(dossier)) vides.add(dossier);
    }
  }
  return [...vides].sort((a, b) => b.split('/').length - a.split('/').length || a.localeCompare(b));
}
