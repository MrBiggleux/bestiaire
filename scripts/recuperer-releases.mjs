#!/usr/bin/env node
/**
 * Recopie les installateurs des releases GitHub des applications dans l'arborescence des
 * téléchargements, puis le site les propose (après `npm run manifeste`).
 *
 *   GH_TOKEN=… node scripts/recuperer-releases.mjs [--apps gitsune,loginu] [--versions 3]
 *                                                  [--dossier public/telechargements]
 *                                                  [--depots scripts/depots.json]
 *
 * - Dépôts : scripts/depots.json (identifiant de l'application → `propriétaire/dépôt`).
 * - Jeton : `GH_TOKEN` (ou `GITHUB_TOKEN`), avec la lecture du contenu de ces dépôts (ils
 *   sont privés : sans jeton, leurs releases sont introuvables).
 * - Versions : les `--versions` plus récentes (3 par défaut, variable `MAX_VERSIONS`), dont
 *   toujours la dernière version finale ; les plus anciennes sont retirées du dossier.
 * - Fichiers : les installateurs et leurs signatures `<installateur>.sig` (voir
 *   scripts/lib/fichiers.mjs). Chaque fichier reçu est vérifié par l'empreinte SHA-256
 *   qu'annonce la release (`digest`, absent des releases anciennes) : un fichier qui ne lui
 *   correspond pas est refusé, et le script échoue. Un fichier déjà présent n'est gardé que
 *   s'il a cette empreinte ; sans empreinte annoncée, un gros fichier est gardé s'il a la même
 *   taille et si la release ne l'a pas remplacé depuis, un petit est toujours repris
 *   (scripts/lib/releases.mjs, `estAJour`). Le texte de la release, nettoyé (`nettoyerNotes`),
 *   devient `notes.md`.
 * - Mises à jour (applications de scripts/mises-a-jour.json) : aussi les archives macOS
 *   `.app.tar.gz` et les signatures `.sig` ; `freshness.json` et `freshness.json.sig`, s'ils
 *   sont joints à une release (la plus récente qui en a), vont dans `<application>/`, tels
 *   quels et toujours retéléchargés (petits, et signés de nouveau sans changer de taille).
 * - Notes de version : celles de toutes les releases publiées, dans `<application>/historique.json`,
 *   avec leurs traductions (`traductions` de chaque version), lues dans le dépôt de l'application
 *   à l'emplacement que donne scripts/notes-traduites.json (branche par défaut : une traduction
 *   ajoutée après la release est reprise à la publication suivante du site).
 *
 * Seules les applications publiées (publication.json) sont récupérées.
 *
 * Une application dont le dépôt est inaccessible est signalée et laissée telle quelle ; le
 * script n'échoue que si aucun dépôt n'a pu être lu.
 */
import { createHash } from 'node:crypto';
import { createReadStream, createWriteStream } from 'node:fs';
import { mkdir, readdir, readFile, rename, rm, stat, writeFile } from 'node:fs/promises';
import path from 'node:path';
import { Readable } from 'node:stream';
import { pipeline } from 'node:stream/promises';
import { fileURLToPath } from 'node:url';
import { parseArgs } from 'node:util';
import { MOTIF_VERSION } from './lib/fichiers.mjs';
import { FICHIERS_FRAICHEUR, lireMisesAJour } from './lib/mises-a-jour.mjs';
import {
  avecTraductions,
  lireNotesTraduites,
  notesDeLApplication,
  traductionsDuChangelog,
} from './lib/notes-traduites.mjs';
import { estPubliee, lirePublication } from './lib/publication.mjs';
import {
  choisirReleases,
  completerHistorique,
  defautDuFichierRecu,
  empreinteAnnoncee,
  estAJour,
  fichiersUtiles,
  fraicheurDepuisReleases,
  historiqueDepuisReleases,
  nettoyerNotes,
  versionDepuisTag,
} from './lib/releases.mjs';

const racineProjet = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const API = 'https://api.github.com';
const enCI = process.env.GITHUB_ACTIONS === 'true';

const { values: options } = parseArgs({
  options: {
    apps: { type: 'string' },
    versions: { type: 'string', default: process.env.MAX_VERSIONS || '3' },
    dossier: { type: 'string', default: path.join(racineProjet, 'public/telechargements') },
    depots: { type: 'string', default: path.join(racineProjet, 'scripts/depots.json') },
  },
});

const jeton = process.env.GH_TOKEN || process.env.GITHUB_TOKEN;
const maxVersions = Number.parseInt(options.versions, 10);
const dossier = path.resolve(options.dossier);

function avertir(message) {
  console.warn(enCI ? `::warning::${message}` : `Attention : ${message}`);
}

function entetes(accept = 'application/vnd.github+json') {
  return {
    Accept: accept,
    'X-GitHub-Api-Version': '2022-11-28',
    'User-Agent': 'bestiaire-telechargements',
    ...(jeton ? { Authorization: `Bearer ${jeton}` } : {}),
  };
}

/** Toutes les releases d'un dépôt (les 300 plus récentes suffisent largement). */
async function releasesDe(depot) {
  const toutes = [];
  for (let page = 1; page <= 3; page++) {
    const reponse = await fetch(`${API}/repos/${depot}/releases?per_page=100&page=${page}`, {
      headers: entetes(),
    });
    if (!reponse.ok) {
      const raison =
        reponse.status === 404
          ? 'dépôt introuvable ou jeton sans accès'
          : `${reponse.status} ${reponse.statusText}`;
      throw new Error(`${depot} : ${raison}`);
    }
    const lot = await reponse.json();
    toutes.push(...lot);
    if (lot.length < 100) break;
  }
  return toutes;
}

/**
 * Texte d'un fichier du dépôt (branche par défaut) ; `null` s'il n'existe pas.
 */
async function fichierDuDepot(depot, chemin) {
  const adresse = `${API}/repos/${depot}/contents/${chemin.split('/').map(encodeURIComponent).join('/')}`;
  const reponse = await fetch(adresse, { headers: entetes('application/vnd.github.raw+json') });
  if (reponse.status === 404) return null;
  if (!reponse.ok) throw new Error(`${chemin} : ${reponse.status} ${reponse.statusText}`);
  return reponse.text();
}

/**
 * Traductions des notes d'une application, par langue (`Map` version → notes). Une traduction
 * illisible (réseau, droits) garde celles de l'historique précédent : rien ne disparaît du site
 * sur une erreur passagère.
 */
async function traductionsDe(app, depot, reglage, precedent) {
  const parLangue = {};
  const resume = [];
  for (const [langue, chemin] of Object.entries(notesDeLApplication(reglage, app).fichiers)) {
    try {
      const texte = await fichierDuDepot(depot, chemin);
      if (texte === null) continue;
      parLangue[langue] = traductionsDuChangelog(texte);
      resume.push(`${langue} ${parLangue[langue].size}`);
    } catch (erreur) {
      avertir(`${app} : traduction ${langue} illisible, gardée telle quelle — ${erreur.message}`);
      parLangue[langue] = new Map(
        precedent
          .filter((entree) => entree?.traductions?.[langue])
          .map((entree) => [entree.version, entree.traductions[langue]]),
      );
    }
  }
  if (resume.length) console.log(`  notes traduites : ${resume.join(', ')} version(s)`);
  return parLangue;
}

/**
 * Télécharge un fichier de release. L'API répond par une redirection vers un stockage
 * signé : on la suit à la main pour ne pas lui envoyer le jeton.
 */
async function telecharger(depot, asset, destination) {
  const reponse = await fetch(`${API}/repos/${depot}/releases/assets/${asset.id}`, {
    headers: entetes('application/octet-stream'),
    redirect: 'manual',
  });
  const adresse = reponse.headers.get('location');
  const contenu = adresse ? await fetch(adresse) : reponse;
  if (!contenu.ok || !contenu.body)
    throw new Error(`${asset.name} : ${contenu.status} ${contenu.statusText}`);

  // L'empreinte est calculée au fil de l'écriture : le fichier n'est pas relu ensuite.
  const partiel = `${destination}.partiel`;
  const hachage = createHash('sha256');
  try {
    await pipeline(
      Readable.fromWeb(contenu.body),
      async function* (morceaux) {
        for await (const morceau of morceaux) {
          hachage.update(morceau);
          yield morceau;
        }
      },
      createWriteStream(partiel),
    );
    const { size } = await stat(partiel);
    const defaut = defautDuFichierRecu(asset, { taille: size, sha256: hachage.digest('hex') });
    if (defaut) throw new Error(defaut);
    await rename(partiel, destination);
  } catch (erreur) {
    // Jamais de fichier incomplet ou refusé à la place d'un installateur.
    await rm(partiel, { force: true });
    throw erreur;
  }
}

async function sha256De(chemin) {
  const hachage = createHash('sha256');
  await pipeline(createReadStream(chemin), hachage);
  return hachage.digest('hex');
}

/**
 * Ce que `estAJour` a besoin de savoir du fichier déjà présent ; `null` s'il manque. L'empreinte
 * n'est calculée que si elle sert : même taille, et la release en annonce une.
 */
async function etatLocal(chemin, asset) {
  const infos = await stat(chemin).catch(() => null);
  if (!infos?.isFile()) return null;
  const etat = { taille: infos.size, modifie: infos.mtimeMs };
  if (infos.size === asset.size && empreinteAnnoncee(asset)) etat.sha256 = await sha256De(chemin);
  return etat;
}

async function contenuDe(dossierParent) {
  try {
    return await readdir(dossierParent, { withFileTypes: true });
  } catch {
    return [];
  }
}

/** Met le dossier d'une version à l'image de sa release. Renvoie le nombre de téléchargements. */
async function synchroniserVersion(depot, dossierVersion, release, version, miseAJour) {
  await mkdir(dossierVersion, { recursive: true });
  const assets = fichiersUtiles(release, { miseAJour });
  const attendus = new Set(assets.map((a) => a.name));
  let telecharges = 0;

  for (const asset of assets) {
    const destination = path.join(dossierVersion, asset.name);
    if (estAJour(asset, await etatLocal(destination, asset))) continue;
    const taille =
      asset.size < 1e5
        ? `${(asset.size / 1e3).toFixed(1)} ko`
        : `${(asset.size / 1e6).toFixed(1)} Mo`;
    console.log(`  ↓ ${asset.name} (${taille})`);
    await telecharger(depot, asset, destination);
    telecharges++;
  }

  // Fichiers qui ne sont plus dans la release (remplacés, renommés, téléchargements interrompus).
  for (const entree of await contenuDe(dossierVersion)) {
    if (entree.name === 'notes.md' || attendus.has(entree.name)) continue;
    await rm(path.join(dossierVersion, entree.name), { recursive: true, force: true });
  }

  const cheminNotes = path.join(dossierVersion, 'notes.md');
  const notes = nettoyerNotes(release.body, version);
  if (notes) {
    const actuelles = await readFile(cheminNotes, 'utf8').catch(() => null);
    if (actuelles?.trim() !== notes) await writeFile(cheminNotes, `${notes}\n`);
  } else {
    await rm(cheminNotes, { force: true });
  }
  return telecharges;
}

/**
 * Fichiers de fraîcheur de la release la plus récente qui en a, recopiés tels quels dans le
 * dossier de l'application ; laissés en place si aucune release n'en a.
 */
async function synchroniserFraicheur(depot, dossierApp, releases) {
  const fraicheur = fraicheurDepuisReleases(releases);
  if (!fraicheur) return 0;
  await mkdir(dossierApp, { recursive: true });
  for (const asset of fraicheur.assets) {
    console.log(`  ↓ ${asset.name} (release ${fraicheur.version})`);
    await telecharger(depot, asset, path.join(dossierApp, asset.name));
  }
  // Une signature d'une autre release ne correspondrait pas : mieux vaut aucune.
  for (const nom of FICHIERS_FRAICHEUR) {
    if (!fraicheur.assets.some((asset) => asset.name === nom)) {
      avertir(`${depot} : release ${fraicheur.version} sans ${nom}.`);
      await rm(path.join(dossierApp, nom), { force: true });
    }
  }
  return fraicheur.assets.length;
}

async function main() {
  if (!Number.isInteger(maxVersions) || maxVersions < 1)
    throw new Error(`--versions invalide : ${options.versions}`);
  if (!jeton) avertir('aucun jeton (GH_TOKEN) : seuls des dépôts publics peuvent être lus.');

  const depots = JSON.parse(await readFile(path.resolve(options.depots), 'utf8'));
  const demandees = options.apps
    ? options.apps.split(',').map((a) => a.trim())
    : Object.keys(depots);
  const inconnues = demandees.filter((app) => !depots[app]);
  if (inconnues.length) throw new Error(`application(s) inconnue(s) : ${inconnues.join(', ')}`);
  const publication = await lirePublication();
  const masquees = demandees.filter((app) => !estPubliee(publication, app));
  if (masquees.length) {
    console.log(`Non publiée(s) (publication.json), ignorée(s) : ${masquees.join(', ')}.`);
  }
  const aRecuperer = demandees.filter((app) => estPubliee(publication, app));
  const misesAJour = await lireMisesAJour();
  const notesTraduites = await lireNotesTraduites();

  let lues = 0;
  let telecharges = 0;
  for (const app of aRecuperer) {
    const depot = depots[app];
    let releases;
    try {
      releases = await releasesDe(depot);
      lues++;
    } catch (erreur) {
      avertir(`${app} ignorée — ${erreur.message}`);
      continue;
    }
    const choisies = choisirReleases(releases, maxVersions);
    console.log(
      `${app} (${depot}) : ${choisies.length ? choisies.map((c) => c.version).join(', ') : 'aucune release publiée'}`,
    );

    const dossierApp = path.join(dossier, app);
    const miseAJour = misesAJour.applications.includes(app);
    for (const { version, release } of choisies)
      telecharges += await synchroniserVersion(
        depot,
        path.join(dossierApp, version),
        release,
        version,
        miseAJour,
      );
    if (miseAJour) telecharges += await synchroniserFraicheur(depot, dossierApp, releases);

    // Notes de toutes les releases, y compris celles dont les installateurs ne sont plus
    // gardés : la page « Notes de version » de l'application (lues par manifeste.mjs). Les
    // versions publiées depuis un poste sans release (`npm run publication` des applications,
    // déjà dans historique.json) sont gardées.
    const cheminHistorique = path.join(dossierApp, 'historique.json');
    const locales = await readFile(cheminHistorique, 'utf8')
      .then((texte) => JSON.parse(texte))
      .catch(() => []);
    const precedent = Array.isArray(locales) ? locales : [];
    const historique = avecTraductions(
      completerHistorique(historiqueDepuisReleases(releases), precedent),
      await traductionsDe(app, depot, notesTraduites, precedent),
    );
    if (historique.length) {
      await mkdir(dossierApp, { recursive: true });
      await writeFile(cheminHistorique, `${JSON.stringify(historique, null, 2)}\n`);
    } else {
      await rm(cheminHistorique, { force: true });
    }

    // Versions de releases qui ne sont plus retenues (trop anciennes). Une version sans release
    // (déposée depuis un poste) reste : seule la personne qui l'a déposée la retire.
    const gardees = new Set(choisies.map((c) => c.version));
    const desReleases = new Set(releases.map((r) => versionDepuisTag(r.tag_name)));
    for (const entree of await contenuDe(dossierApp)) {
      if (
        entree.isDirectory() &&
        MOTIF_VERSION.test(entree.name) &&
        desReleases.has(entree.name) &&
        !gardees.has(entree.name)
      ) {
        console.log(`  ✕ ${app}/${entree.name} retirée`);
        await rm(path.join(dossierApp, entree.name), { recursive: true, force: true });
      }
    }
  }

  console.log(
    `${telecharges} fichier(s) téléchargé(s), ${lues}/${aRecuperer.length} dépôt(s) lu(s).`,
  );
  if (aRecuperer.length > 0 && lues === 0) process.exit(1);
}

main().catch((erreur) => {
  console.error(erreur.message ?? erreur);
  process.exit(1);
});
