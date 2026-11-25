/**
 * Mises à jour automatiques des applications qui les demandent (scripts/mises-a-jour.json) :
 * le site sert les manifestes statiques de tauri-plugin-updater, produits à partir des dossiers
 * de version de l'arborescence des téléchargements.
 *
 *   telechargements/<application>/
 *     updates/stable.json      dernière version finale avec au moins un artefact signé
 *     updates/beta.json        dernière version, finale ou préversion, avec un artefact signé
 *     freshness.json(.sig)     produits et signés par l'application, recopiés tels quels
 *     <version>/<artefact>     artefact signé : `<artefact>.sig` est à côté
 *
 * Ce module ne lit et n'écrit rien d'autre que scripts/mises-a-jour.json (`lireMisesAJour`) :
 * le reste est pur, partagé par scripts/manifeste.mjs, scripts/recuperer-releases.mjs,
 * scripts/lib/deploiement.mjs et leurs tests.
 */
import { readFile } from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { MOTIF_VERSION, comparerVersions } from './fichiers.mjs';

export const FICHIER_MISES_A_JOUR = path.resolve(
  path.dirname(fileURLToPath(import.meta.url)),
  '../mises-a-jour.json',
);

/** Sous-dossier des manifestes, dans le dossier de l'application. */
export const DOSSIER_MISES_A_JOUR = 'updates';

/** Canaux servis : `updates/<canal>.json`. */
export const CANAUX = ['stable', 'beta'];

/** Fichiers de fraîcheur, à la racine du dossier de l'application : jamais modifiés ici. */
export const FICHIERS_FRAICHEUR = ['freshness.json', 'freshness.json.sig'];

/**
 * Vérifie le contenu de scripts/mises-a-jour.json et applique `BESTIAIRE_URL`. Renvoie
 * `{ site, applications }`, `site` sans barre oblique finale.
 */
export function validerMisesAJour(contenu, env = {}) {
  const applications = contenu?.applications;
  if (!Array.isArray(applications) || applications.some((app) => typeof app !== 'string')) {
    throw new Error('mises-a-jour.json : tableau « applications » d’identifiants attendu.');
  }
  const site = (env.BESTIAIRE_URL?.trim() || contenu.site || '').replace(/\/+$/, '');
  if (!/^https?:\/\/[^/]+/.test(site)) {
    throw new Error(
      `mises-a-jour.json : « site » (ou BESTIAIRE_URL) doit être une adresse http(s), pas « ${site} ».`,
    );
  }
  return { site, applications };
}

export async function lireMisesAJour(fichier = FICHIER_MISES_A_JOUR, env = process.env) {
  return validerMisesAJour(JSON.parse(await readFile(fichier, 'utf8')), env);
}

/**
 * Artefacts de mise à jour reconnus (noms produits par Tauri), et les plateformes de
 * tauri-plugin-updater qu'ils servent. La plateforme simple `<os>-<arch>` désigne
 * l'installateur NSIS, l'archive .app ou l'AppImage : le programme de mise à jour s'y rabat
 * quand la variante propre à son installation manque. À priorité égale, le premier nom dans
 * l'ordre alphabétique l'emporte ; une archive universelle ne sert un Mac que si son
 * architecture n'a pas d'archive propre.
 */
const ARTEFACTS = [
  { motif: /_x64-setup\.exe$/i, plateformes: ['windows-x86_64-nsis', 'windows-x86_64'] },
  { motif: /_x64_[^/]*\.msi$/i, plateformes: ['windows-x86_64-msi'] },
  { motif: /_aarch64\.app\.tar\.gz$/i, plateformes: ['darwin-aarch64-app', 'darwin-aarch64'] },
  { motif: /_x64\.app\.tar\.gz$/i, plateformes: ['darwin-x86_64-app', 'darwin-x86_64'] },
  {
    motif: /_universal\.app\.tar\.gz$/i,
    plateformes: ['darwin-aarch64-app', 'darwin-aarch64', 'darwin-x86_64-app', 'darwin-x86_64'],
    priorite: 1,
  },
  { motif: /_amd64\.appimage$/i, plateformes: ['linux-x86_64-appimage', 'linux-x86_64'] },
  { motif: /_amd64\.deb$/i, plateformes: ['linux-x86_64-deb'] },
  { motif: /\.x86_64\.rpm$/i, plateformes: ['linux-x86_64-rpm'] },
];

/** Plateformes servies par un artefact (`Kagiryu_0.2.0_x64-setup.exe`) ; `null` sinon. */
export function plateformesDe(chemin) {
  const nom = chemin.split(/[\\/]/).pop();
  const artefact = ARTEFACTS.find(({ motif }) => motif.test(nom));
  return artefact ? { plateformes: artefact.plateformes, priorite: artefact.priorite ?? 0 } : null;
}

/** Artefacts d'une version (chemins relatifs à son dossier) qui ont leur `.sig` à côté. */
export function artefactsSignes(fichiers) {
  const presents = new Set(fichiers);
  return fichiers.filter((f) => plateformesDe(f) && presents.has(`${f}.sig`)).sort();
}

/** URL absolue d'un fichier d'une version, chaque segment encodé. */
export function urlArtefact(site, app, version, chemin) {
  const segments = ['telechargements', app, version, ...chemin.split(/[\\/]/)];
  return `${site}/${segments.map(encodeURIComponent).join('/')}`;
}

/**
 * Date de publication au format RFC 3339 : la date de la release (`AAAA-MM-JJ`, historique),
 * sinon la date de modification du dossier de la version (millisecondes).
 */
export function datePublication(date, modifie) {
  if (/^\d{4}-\d{2}-\d{2}$/.test(date ?? '')) return `${date}T00:00:00Z`;
  return new Date(modifie).toISOString().replace(/\.\d{3}Z$/, 'Z');
}

/**
 * Manifeste statique de tauri-plugin-updater pour une version, `null` si aucun artefact signé
 * ne sert de plateforme. `version` : `{ version, date, modifie, notes, artefacts }`, où
 * `artefacts` est la liste `{ chemin, signature }` des artefacts signés.
 */
export function manifesteDeVersion(site, app, version) {
  const choix = new Map();
  const tries = [...version.artefacts].sort((a, b) => a.chemin.localeCompare(b.chemin));
  for (const artefact of tries) {
    const reconnu = plateformesDe(artefact.chemin);
    if (!reconnu) continue;
    for (const plateforme of reconnu.plateformes) {
      const actuel = choix.get(plateforme);
      if (!actuel || reconnu.priorite < actuel.priorite)
        choix.set(plateforme, { priorite: reconnu.priorite, artefact });
    }
  }
  if (choix.size === 0) return null;
  const platforms = {};
  for (const plateforme of [...choix.keys()].sort()) {
    const { artefact } = choix.get(plateforme);
    platforms[plateforme] = {
      signature: artefact.signature.trim(),
      url: urlArtefact(site, app, version.version, artefact.chemin),
    };
  }
  return {
    version: version.version,
    notes: version.notes ?? '',
    pub_date: datePublication(version.date, version.modifie),
    platforms,
  };
}

/** Préversion : un suffixe dans le numéro (`1.0.0-beta.1`), ou marquée comme telle (release). */
export const estPreversion = (version) =>
  version.prerelease === true || version.version.includes('-');

/**
 * Manifestes des canaux : `beta`, la version la plus récente (finale ou préversion) qui a un
 * artefact signé ; `stable`, la version finale la plus récente qui en a un ; `null` sinon.
 */
export function manifestesDesCanaux(site, app, versions) {
  const triees = versions
    .filter((v) => MOTIF_VERSION.test(v.version))
    .sort((a, b) => comparerVersions(b.version, a.version));
  let stable = null;
  let beta = null;
  for (const version of triees) {
    if (beta && stable) break;
    const manifeste = manifesteDeVersion(site, app, version);
    if (!manifeste) continue;
    beta ??= manifeste;
    if (!stable && !estPreversion(version)) stable = manifeste;
  }
  return { stable, beta };
}

/**
 * Fichier du site construit (`telechargements/…`) lié aux mises à jour : manifeste d'un canal,
 * fichier de fraîcheur, signature ou archive .app d'une version. Le déploiement les garde en
 * ligne comme les installateurs.
 */
export function estFichierMiseAJour(nom) {
  const m = /^telechargements\/[^/]+\/(.+)$/.exec(nom);
  if (!m) return false;
  const reste = m[1];
  if (FICHIERS_FRAICHEUR.includes(reste)) return true;
  if (new RegExp(`^${DOSSIER_MISES_A_JOUR}/[^/]+\\.json$`).test(reste)) return true;
  const version = /^([^/]+)\/(.+)$/.exec(reste);
  return Boolean(
    version && MOTIF_VERSION.test(version[1]) && /\.(sig|app\.tar\.gz)$/i.test(version[2]),
  );
}
