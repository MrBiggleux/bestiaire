#!/usr/bin/env node
/**
 * Produit le manifeste des téléchargements, lu par le site au chargement.
 *
 *   node scripts/manifeste.mjs [dossier]
 *
 * `dossier` vaut par défaut `public/telechargements` ; sur un serveur, on peut le lancer sur
 * le dossier déployé (`node scripts/manifeste.mjs /srv/bestiaire/telechargements`) après y
 * avoir copié de nouveaux installateurs : le site n'a pas besoin d'être reconstruit.
 *
 * Arborescence attendue (voir public/telechargements/README.md) :
 *
 *   telechargements/
 *     <application>/          gitsune, datanuki, loginu, makeneko, snapitachi, galerisu, kodama
 *       <version>/            0.3.0, 1.0.0-beta.1…
 *         notes.md            notes de version (facultatif)
 *       historique.json       notes de toutes les versions (recuperer-releases.mjs, ou
 *                             `npm run publication` d'une application ; facultatif)
 *         <installateurs>     noms produits par Tauri, ou rangés dans windows/, macos/, linux/
 *         <installateur>.sig  signature minisign (facultatif) : entrée `nature: "signature"`
 *     manifeste.json          produit par ce script
 *
 * Les empreintes SHA-256 d'un fichier inchangé (même taille, même date) sont reprises du
 * manifeste précédent : seuls les nouveaux fichiers sont relus.
 */
import { createHash } from 'node:crypto';
import { createReadStream } from 'node:fs';
import { readdir, readFile, stat, writeFile } from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import {
  MOTIF_VERSION,
  comparerFichiers,
  comparerVersions,
  decrireFichiers,
} from './lib/fichiers.mjs';
import { estPubliee, lirePublication } from './lib/publication.mjs';
import { completerHistorique } from './lib/releases.mjs';

const racineProjet = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const dossier = path.resolve(process.argv[2] ?? path.join(racineProjet, 'public/telechargements'));
const sortie = path.join(dossier, 'manifeste.json');

async function existe(chemin) {
  try {
    await stat(chemin);
    return true;
  } catch {
    return false;
  }
}

async function sousDossiers(chemin) {
  const entrees = await readdir(chemin, { withFileTypes: true });
  return entrees.filter((e) => e.isDirectory() && !e.name.startsWith('.')).map((e) => e.name);
}

/** Tous les fichiers d'un dossier, sous-dossiers compris, en chemins relatifs. */
async function fichiersDe(chemin, prefixe = '') {
  const resultat = [];
  for (const entree of await readdir(chemin, { withFileTypes: true })) {
    const relatif = prefixe ? `${prefixe}/${entree.name}` : entree.name;
    if (entree.isDirectory())
      resultat.push(...(await fichiersDe(path.join(chemin, entree.name), relatif)));
    else if (entree.isFile()) resultat.push(relatif);
  }
  return resultat;
}

function sha256(chemin) {
  return new Promise((resolve, reject) => {
    const hash = createHash('sha256');
    createReadStream(chemin)
      .on('data', (morceau) => hash.update(morceau))
      .on('error', reject)
      .on('end', () => resolve(hash.digest('hex')));
  });
}

/** Empreintes déjà calculées, par chemin : `{ taille, modifie, sha256 }`. */
async function empreintesConnues() {
  const connues = new Map();
  try {
    const ancien = JSON.parse(await readFile(sortie, 'utf8'));
    for (const app of Object.values(ancien.applications ?? {}))
      for (const version of app.versions ?? [])
        for (const f of version.fichiers ?? []) connues.set(f.chemin, f);
  } catch {
    // Pas encore de manifeste, ou illisible : tout est recalculé.
  }
  return connues;
}

/** `<application>/historique.json`, écrit par recuperer-releases.mjs ; `null` s'il n'existe pas. */
async function historiqueDe(app) {
  try {
    const lu = JSON.parse(await readFile(path.join(dossier, app, 'historique.json'), 'utf8'));
    return Array.isArray(lu) ? lu : null;
  } catch {
    return null;
  }
}

/** Historique tiré des versions présentes (installateurs déposés à la main avec un notes.md). */
function historiqueDesVersions(versions) {
  return versions.map(({ version, date, notes }) => ({
    version,
    date,
    prerelease: version.includes('-'),
    notes: notes ?? '',
  }));
}

async function main() {
  const manifeste = { genere: new Date().toISOString(), applications: {} };
  if (!(await existe(dossier))) {
    console.warn(`Aucun dossier de téléchargements (${dossier}) : manifeste vide.`);
    return;
  }

  const connues = await empreintesConnues();
  const publication = await lirePublication();
  let total = 0;
  let signatures = 0;
  let relus = 0;

  for (const app of (await sousDossiers(dossier)).sort()) {
    // Application masquée (publication.json) : ni listée, ni copiée dans le site construit
    // (vite.config.ts retire son dossier de dist/).
    if (!estPubliee(publication, app)) {
      console.log(`Non publiée (publication.json), ignorée : ${app}.`);
      continue;
    }
    const versions = [];
    for (const version of await sousDossiers(path.join(dossier, app))) {
      if (!MOTIF_VERSION.test(version)) {
        console.warn(
          `Ignoré : ${app}/${version} (nom de version attendu : 1.2.3 ou 1.2.3-beta.1).`,
        );
        continue;
      }
      const dossierVersion = path.join(dossier, app, version);
      const fichiers = [];
      let derniere = 0;
      for (const { chemin: relatif, description } of decrireFichiers(
        await fichiersDe(dossierVersion),
      )) {
        const absolu = path.join(dossierVersion, relatif);
        const infos = await stat(absolu);
        const chemin = `${app}/${version}/${relatif}`;
        const ancien = connues.get(chemin);
        const modifie = Math.floor(infos.mtimeMs);
        let empreinte = ancien?.sha256;
        if (!empreinte || ancien.taille !== infos.size || ancien.modifie !== modifie) {
          empreinte = await sha256(absolu);
          relus++;
        }
        derniere = Math.max(derniere, modifie);
        fichiers.push({
          nom: path.basename(relatif),
          chemin,
          ...description,
          taille: infos.size,
          modifie,
          sha256: empreinte,
        });
      }
      if (fichiers.length === 0) continue;
      fichiers.sort(comparerFichiers);
      const nbSignatures = fichiers.filter((f) => f.nature === 'signature').length;
      total += fichiers.length - nbSignatures;
      signatures += nbSignatures;

      const cheminNotes = path.join(dossierVersion, 'notes.md');
      const notes = (await existe(cheminNotes))
        ? (await readFile(cheminNotes, 'utf8')).trim()
        : undefined;
      versions.push({
        version,
        date: new Date(derniere).toISOString().slice(0, 10),
        notes,
        fichiers,
      });
    }
    versions.sort((a, b) => comparerVersions(b.version, a.version));

    // Notes de version : l'historique (recuperer-releases.mjs, ou `npm run publication` d'une
    // application), complété des notes.md des versions présentes qui n'y sont pas. La date
    // d'une release est plus juste que celle des fichiers, qui est celle de leur téléchargement.
    const historique = completerHistorique(
      (await historiqueDe(app)) ?? [],
      historiqueDesVersions(versions),
    );
    const dates = new Map(historique.map((h) => [h.version, h.date]));
    for (const v of versions) v.date = dates.get(v.version) || v.date;

    if (versions.length === 0 && historique.length === 0) continue;
    manifeste.applications[app] = { versions, historique };
  }

  await writeFile(sortie, `${JSON.stringify(manifeste, null, 2)}\n`);
  const apps = Object.keys(manifeste.applications);
  console.log(
    `Manifeste : ${total} fichier(s), ${signatures} signature(s), ${apps.length} application(s)${apps.length ? ` (${apps.join(', ')})` : ''}` +
      `, ${relus} empreinte(s) calculée(s) → ${path.relative(process.cwd(), sortie) || sortie}`,
  );
}

main().catch((erreur) => {
  console.error(erreur);
  process.exit(1);
});
