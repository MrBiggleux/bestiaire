#!/usr/bin/env node
/**
 * Déploie le site construit (`dist/`) chez un hébergeur par FTP, chiffré (FTPS) par défaut.
 * Utilisé par le workflow de publication, et utilisable en local :
 *
 *   npm run build
 *   FTP_SERVEUR=ftp.exemple.fr FTP_UTILISATEUR=… FTP_DOSSIER=www npm run deployer [-- --essai]
 *
 * Réglages (variables d'environnement) :
 * - FTP_SERVEUR : `ftp.exemple.fr` ou `ftp.exemple.fr:2121` ;
 * - FTP_UTILISATEUR, FTP_MOT_DE_PASSE (demandé au clavier s'il manque, jamais écrit nulle
 *   part) ;
 * - FTP_DOSSIER : dossier du site chez l'hébergeur (`www`, `public_html`…), sa racine par
 *   défaut ;
 * - FTP_TLS : `explicite` (défaut, FTPS sur le port 21), `implicite` (port 990) ou `aucun`
 *   (FTP en clair : mot de passe lisible sur le réseau, à éviter).
 *
 * Options : `--essai` (affiche ce qui serait envoyé et supprimé, sans rien changer), `--tout`
 * (renvoie tous les fichiers, utile si le dossier distant a été modifié à la main),
 * `--dist <dossier>`.
 *
 * Envoi incrémental (voir scripts/lib/deploiement.mjs) : seuls les fichiers nouveaux ou
 * modifiés partent, les pages en dernier ; ne sont supprimés que les fichiers d'un
 * déploiement précédent qui n'existent plus.
 */
import { stat } from 'node:fs/promises';
import path from 'node:path';
import { Readable, Writable } from 'node:stream';
import { fileURLToPath } from 'node:url';
import { parseArgs } from 'node:util';
import { Client } from 'basic-ftp';
import {
  ETAT,
  dossiersVides,
  ecrireEtat,
  inventaire,
  lireEtat,
  planifier,
} from './lib/deploiement.mjs';

const racineProjet = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const enCI = process.env.GITHUB_ACTIONS === 'true';

const { values: options } = parseArgs({
  options: {
    dist: { type: 'string', default: path.join(racineProjet, 'dist') },
    essai: { type: 'boolean', default: false },
    tout: { type: 'boolean', default: false },
  },
});

function echouer(message) {
  console.error(enCI ? `::error::${message}` : message);
  process.exit(1);
}

/** Saisie masquée au clavier. */
function demanderMotDePasse(question) {
  return new Promise((resolve, reject) => {
    const { stdin, stdout } = process;
    stdout.write(question);
    stdin.setRawMode(true);
    stdin.setEncoding('utf8');
    stdin.resume();
    let saisie = '';
    const terminer = () => {
      stdin.off('data', lire);
      stdin.setRawMode(false);
      stdin.pause();
      stdout.write('\n');
    };
    function lire(morceau) {
      for (const touche of morceau) {
        if (touche === '\r' || touche === '\n') {
          terminer();
          resolve(saisie);
          return;
        }
        if (touche === '\u0003') {
          terminer();
          reject(new Error('Annulé.'));
          return;
        }
        saisie = touche === '\u007f' || touche === '\b' ? saisie.slice(0, -1) : saisie + touche;
      }
    }
    stdin.on('data', lire);
  });
}

/** Contenu d'un fichier distant ; `null` s'il n'existe pas. */
async function lireDistant(client, chemin) {
  const morceaux = [];
  const collecte = new Writable({
    write(morceau, _encodage, suite) {
      morceaux.push(morceau);
      suite();
    },
  });
  try {
    await client.downloadTo(collecte, chemin);
    return Buffer.concat(morceaux).toString('utf8');
  } catch (erreur) {
    if (erreur?.code === 550) return null;
    throw erreur;
  }
}

const mo = (octets) => `${(octets / 1e6).toFixed(1)} Mo`;

// --- Réglages -------------------------------------------------------------------------------

const [hote, port] = (process.env.FTP_SERVEUR ?? '').trim().split(':');
const utilisateur = process.env.FTP_UTILISATEUR?.trim();
const dossierDistant = process.env.FTP_DOSSIER?.trim() || '/';
const tls = (process.env.FTP_TLS?.trim() || 'explicite').toLowerCase();
if (!hote || !utilisateur) {
  echouer('FTP_SERVEUR et FTP_UTILISATEUR sont nécessaires (voir l’en-tête de ce script).');
}
if (!['explicite', 'implicite', 'aucun'].includes(tls)) {
  echouer(`FTP_TLS : « ${tls} » inconnu (explicite, implicite ou aucun).`);
}
let motDePasse = process.env.FTP_MOT_DE_PASSE;
if (!motDePasse) {
  if (!process.stdin.isTTY) echouer('FTP_MOT_DE_PASSE est nécessaire.');
  motDePasse = await demanderMotDePasse(`Mot de passe de ${utilisateur}@${hote} : `);
}

const dist = path.resolve(options.dist);
const local = await inventaire(dist).catch(() => ({}));
if (!local['index.html']) echouer(`Pas de site construit dans ${dist} : lancer \`npm run build\`.`);

// --- Envoi ----------------------------------------------------------------------------------

const client = new Client(60_000);
try {
  await client.access({
    host: hote,
    port: port ? Number(port) : undefined,
    user: utilisateur,
    password: motDePasse,
    secure: tls === 'aucun' ? false : tls === 'implicite' ? 'implicit' : true,
  });
  if (tls === 'aucun') {
    console.warn('Attention : FTP sans chiffrement, le mot de passe circule en clair.');
  }
  await client.ensureDir(dossierDistant);
  const racine = await client.pwd();
  const distant = options.tout ? null : lireEtat((await lireDistant(client, ETAT)) ?? '');
  const { envois, suppressions } = planifier(local, distant);

  const tailles = new Map(
    await Promise.all(envois.map(async (nom) => [nom, (await stat(path.join(dist, nom))).size])),
  );
  const total = [...tailles.values()].reduce((somme, taille) => somme + taille, 0);
  console.log(
    `${hote}:${racine} — ${distant ? 'déploiement précédent trouvé' : 'aucun déploiement précédent connu, envoi complet'} : ` +
      `${envois.length} fichier(s) à envoyer (${mo(total)}), ${suppressions.length} à supprimer.`,
  );

  if (options.essai) {
    for (const nom of envois) console.log(`  + ${nom}`);
    for (const nom of suppressions) console.log(`  - ${nom}`);
    console.log('Essai : rien n’a été modifié.');
  } else {
    let dossierCourant = null;
    for (const [i, nom] of envois.entries()) {
      const dossier = path.posix.dirname(nom);
      if (dossier !== dossierCourant) {
        await client.ensureDir(dossier === '.' ? racine : path.posix.join(racine, dossier));
        dossierCourant = dossier;
      }
      console.log(`  [${i + 1}/${envois.length}] ${nom} (${mo(tailles.get(nom))})`);
      await client.uploadFrom(path.join(dist, nom), path.posix.basename(nom));
    }
    await client.cd(racine);
    for (const nom of suppressions) {
      console.log(`  - ${nom}`);
      await client.remove(nom, true);
    }
    for (const dossier of dossiersVides(suppressions, local)) {
      await client.removeEmptyDir(dossier).catch(() => {});
    }
    // L'état en dernier : si l'envoi échoue en route, le suivant reprend depuis l'ancien.
    await client.uploadFrom(Readable.from([Buffer.from(ecrireEtat(local))]), ETAT);
    console.log('Site déployé.');
  }
} catch (erreur) {
  echouer(`Déploiement interrompu : ${erreur?.message ?? erreur}`);
} finally {
  client.close();
}
