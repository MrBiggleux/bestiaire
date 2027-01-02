/**
 * Déploiement incrémental du site construit (`dist/`) chez un hébergeur : ce qui ne dépend
 * pas du protocole, testé (deploiement.test.mjs). Le transfert FTP est dans scripts/deployer.mjs.
 *
 * L'état du dernier déploiement (empreinte SHA-256 de chaque fichier envoyé) est gardé chez
 * l'hébergeur, dans `ETAT`. On n'envoie que les fichiers nouveaux ou modifiés, et on ne
 * supprime que des fichiers qu'un déploiement précédent a envoyés : rien d'autre du dossier
 * distant (`.htaccess`, autres sites…) n'est touché. Les fichiers à garder en ligne — les
 * installateurs (`telechargements/…`) et les fichiers de mise à jour (manifestes `updates/`,
 * signatures, archives .app, fichiers de fraîcheur, voir mises-a-jour.mjs) — ne sont supprimés
 * que sur demande (`elaguer`) : un déploiement fait depuis un poste qui ne les a pas tous ne doit
 * pas effacer ceux d'un autre déploiement.
 */
import { createHash } from 'node:crypto';
import { createReadStream } from 'node:fs';
import { readdir } from 'node:fs/promises';
import path from 'node:path';
import { pipeline } from 'node:stream/promises';
import { decrireFichier } from './fichiers.mjs';
import { estFichierMiseAJour } from './mises-a-jour.mjs';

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

/**
 * Chemin relatif sûr, de la forme que produit `listerFichiers` : segments séparés par `/`, sans
 * chemin absolu (`/etc/…`, `C:…`), sans segment `..`, `.` ou vide, sans barre oblique inverse
 * ni caractère de contrôle. Les noms du fichier d'état viennent du serveur : joints au dossier
 * distant pour envoyer ou supprimer, ils ne doivent jamais pouvoir en sortir.
 */
export function estCheminSur(nom) {
  if (typeof nom !== 'string' || nom === '') return false;
  if (nom.startsWith('/') || /^[A-Za-z]:/.test(nom)) return false;
  // eslint-disable-next-line no-control-regex -- les caractères de contrôle sont justement refusés
  if (/[\\\u0000-\u001f\u007f]/.test(nom)) return false;
  return nom.split('/').every((segment) => segment !== '' && segment !== '.' && segment !== '..');
}

/**
 * Sépare un inventaire (`{ chemin: empreinte }`) en chemins sûrs (`surs`, même forme) et noms
 * refusés (`refuses`, triés), que l'appelant signale.
 */
export function cheminsSurs(fichiers) {
  const surs = {};
  const refuses = [];
  for (const [nom, empreinte] of Object.entries(fichiers ?? {})) {
    if (estCheminSur(nom)) surs[nom] = empreinte;
    else refuses.push(nom);
  }
  return { surs, refuses: refuses.sort() };
}

/**
 * Lit un fichier d'état ; `null` s'il est absent ou illisible (tout sera envoyé). Une entrée
 * dont le nom n'est pas un chemin sûr (`estCheminSur`) ou dont l'empreinte n'est pas un texte
 * est ignorée, et passée à `signaler` : un état modifié sur le serveur ne fait ni envoyer ni
 * supprimer hors du dossier du site.
 */
export function lireEtat(texte, signaler = () => {}) {
  let etat;
  try {
    etat = JSON.parse(texte);
  } catch {
    return null;
  }
  const fichiers = etat?.version === 1 ? etat.fichiers : null;
  if (!fichiers || typeof fichiers !== 'object' || Array.isArray(fichiers)) return null;
  const valides = Object.fromEntries(
    Object.entries(fichiers).filter(([, empreinte]) => typeof empreinte === 'string'),
  );
  const { surs, refuses } = cheminsSurs(valides);
  for (const nom of Object.keys(fichiers)) {
    if (!(nom in valides) || refuses.includes(nom)) signaler(nom);
  }
  return surs;
}

export function ecrireEtat(fichiers, date = new Date()) {
  return `${JSON.stringify({ version: 1, date: date.toISOString(), fichiers }, null, 2)}\n`;
}

/** Installateur du site : `telechargements/<application>/<version>/…`, reconnu par fichiers.mjs. */
export function estInstallateur(nom) {
  const m = /^telechargements\/[^/]+\/[^/]+\/(.+)$/.exec(nom);
  return Boolean(m && decrireFichier(m[1]));
}

/** Fichier gardé en ligne sans `elaguer` : installateur ou fichier de mise à jour. */
export const estAGarder = (nom) => estInstallateur(nom) || estFichierMiseAJour(nom);

/**
 * Ce qu'il faut envoyer et supprimer pour passer de `distant` (état du dernier déploiement,
 * `null` : inconnu) à `local`. Sans `elaguer`, les installateurs et fichiers de mise à jour
 * absents de `local` sont gardés sur le serveur (`gardes`) au lieu d'être supprimés. Un nom de
 * `distant` qui n'est pas un chemin sûr (`estCheminSur`) n'est jamais supprimé ni gardé.
 *
 * Ordre des envois : les pages HTML en dernier, pour qu'elles ne désignent jamais un script ou
 * une feuille de style pas encore arrivés ; les suppressions viennent après tous les envois.
 */
export function planifier(local, distant, { elaguer = false } = {}) {
  // Par précaution : `lireEtat` a déjà écarté les noms douteux de l'état du serveur.
  const precedent = cheminsSurs(distant).surs;
  const envois = Object.keys(local)
    .filter((nom) => precedent[nom] !== local[nom])
    .sort(
      (a, b) => Number(a.endsWith('.html')) - Number(b.endsWith('.html')) || a.localeCompare(b),
    );
  const disparus = Object.keys(precedent)
    .filter((nom) => !(nom in local))
    .sort();
  const gardes = elaguer ? [] : disparus.filter(estAGarder);
  const suppressions = disparus.filter((nom) => !gardes.includes(nom));
  return { envois, suppressions, gardes };
}

/** État à enregistrer après le déploiement : le site envoyé, plus les fichiers gardés. */
export function etatApres(local, distant, gardes) {
  const etat = { ...local };
  for (const nom of gardes) etat[nom] = distant[nom];
  return etat;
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
