#!/usr/bin/env node
/**
 * Déploie le site construit (`dist/`) chez un hébergeur, par SFTP (SSH) ou par FTP (chiffré,
 * FTPS, par défaut). Utilisé par le workflow de publication, et utilisable en local :
 *
 *   npm run build
 *   FTP_SERVEUR=sftp://ssh.exemple.fr FTP_UTILISATEUR=… FTP_DOSSIER=www npm run deployer [-- --essai]
 *
 * Réglages (variables d'environnement) :
 * - FTP_SERVEUR : `sftp://ssh.exemple.fr[:22]` pour SFTP, `ftp.exemple.fr[:21]` pour FTP ;
 * - FTP_UTILISATEUR ; FTP_MOT_DE_PASSE (demandé au clavier s'il manque, jamais écrit nulle
 *   part) ;
 * - FTP_DOSSIER : dossier du site chez l'hébergeur (`www`, `public_html`…), relatif au dossier
 *   de connexion ; ce dossier par défaut ;
 * - SFTP seulement : FTP_EMPREINTE, empreinte de la clé du serveur (`SHA256:…`, plusieurs
 *   séparées par des virgules), obligatoire en CI ; FTP_CLE, clé privée (contenu) à la place
 *   du mot de passe, ou `--cle <fichier>` en local ; FTP_CLE_PHRASE si elle est protégée ;
 * - FTP seulement : FTP_TLS, `explicite` (défaut, FTPS sur le port 21), `implicite` (port
 *   990) ou `aucun` (FTP en clair : mot de passe lisible sur le réseau, à éviter).
 *
 * Le script envoie `dist/` tel quel : `npm run deployer` construit d'abord le site.
 *
 * Options : `--essai` (affiche ce qui serait envoyé et supprimé, sans rien changer), `--tout`
 * (renvoie tous les fichiers, utile si le dossier distant a été modifié à la main),
 * `--elaguer` (supprime aussi les installateurs et fichiers de mise à jour absents du site
 * construit : sans elle, ils restent sur le serveur, pour ne jamais effacer ceux d'un autre poste
 * ou de la CI),
 * `--cle <fichier>`, `--dist <dossier>`.
 *
 * Envoi incrémental (voir scripts/lib/deploiement.mjs) : seuls les fichiers nouveaux ou
 * modifiés partent, les pages en dernier ; ne sont supprimés que les fichiers d'un
 * déploiement précédent qui n'existent plus.
 */
import { readFile, stat } from 'node:fs/promises';
import path from 'node:path';
import { createInterface } from 'node:readline/promises';
import { fileURLToPath } from 'node:url';
import { parseArgs } from 'node:util';
import {
  ETAT,
  cheminsSurs,
  dossiersVides,
  estInstallateur,
  ecrireEtat,
  etatApres,
  inventaire,
  lireEtat,
  planifier,
} from './lib/deploiement.mjs';
import { connecterFtp, connecterSftp, lireServeur } from './lib/transports.mjs';

const racineProjet = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const enCI = process.env.GITHUB_ACTIONS === 'true';
const interactif = Boolean(process.stdin.isTTY) && !enCI;

const { values: options } = parseArgs({
  options: {
    dist: { type: 'string', default: path.join(racineProjet, 'dist') },
    cle: { type: 'string' },
    essai: { type: 'boolean', default: false },
    elaguer: { type: 'boolean', default: false },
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

async function demanderOui(question) {
  const lecture = createInterface({ input: process.stdin, output: process.stdout });
  try {
    return /^o(ui)?$/i.test((await lecture.question(question)).trim());
  } finally {
    lecture.close();
  }
}

const mo = (octets) => `${(octets / 1e6).toFixed(1)} Mo`;

// --- Réglages -------------------------------------------------------------------------------

const env = (nom) => process.env[nom]?.trim() || undefined;
const serveur = lireServeur(env('FTP_SERVEUR') ?? '');
const utilisateur = env('FTP_UTILISATEUR');
if (!serveur || !utilisateur) {
  echouer(
    'FTP_SERVEUR (`sftp://ssh.exemple.fr` ou `ftp.exemple.fr`) et FTP_UTILISATEUR sont nécessaires.',
  );
}
const sftp = serveur.protocole === 'sftp';
const tls = (env('FTP_TLS') ?? 'explicite').toLowerCase();
if (!sftp && !['explicite', 'implicite', 'aucun'].includes(tls)) {
  echouer(`FTP_TLS : « ${tls} » inconnu (explicite, implicite ou aucun).`);
}
const cle = options.cle ? await readFile(options.cle, 'utf8') : process.env.FTP_CLE;
let motDePasse = process.env.FTP_MOT_DE_PASSE;
if (!motDePasse && !(sftp && cle)) {
  if (!interactif) echouer(`FTP_MOT_DE_PASSE${sftp ? ' (ou FTP_CLE)' : ''} est nécessaire.`);
  motDePasse = await demanderMotDePasse(`Mot de passe de ${utilisateur}@${serveur.hote} : `);
}
const empreintes = (env('FTP_EMPREINTE') ?? '')
  .split(',')
  .map((e) => e.trim().replace(/=+$/, ''))
  .filter(Boolean);

/** Clé du serveur SFTP : connue (FTP_EMPREINTE), ou acceptée au clavier en local. */
async function verifierHote(empreinte) {
  if (empreintes.includes(empreinte)) return true;
  const message = empreintes.length
    ? `La clé du serveur ne correspond pas à FTP_EMPREINTE : ${empreinte}. Connexion refusée.`
    : `Empreinte de la clé du serveur : ${empreinte}. Vérifiez-la auprès de l'hébergeur, puis ` +
      'renseignez-la dans FTP_EMPREINTE.';
  if (empreintes.length || !interactif) {
    console.error(enCI ? `::error::${message}` : message);
    return false;
  }
  console.log(message);
  return demanderOui('Faire confiance à ce serveur pour cette fois ? (o/N) ');
}

/** Nom venu d'ailleurs (fichier d'état du serveur) affiché sans ses caractères de contrôle. */
const montrer = (nom) => JSON.stringify(String(nom).slice(0, 200));

const dist = path.resolve(options.dist);
// Un fichier de `dist/` au nom inhabituel (barre oblique inverse, caractère de contrôle) n'est
// pas envoyé : son nom ne ferait pas un chemin distant fiable.
const { surs: local, refuses: nomsRefuses } = cheminsSurs(await inventaire(dist).catch(() => ({})));
for (const nom of nomsRefuses) {
  console.warn(`Attention : fichier ignoré, nom inattendu : ${montrer(nom)}.`);
}
if (!local['index.html']) echouer(`Pas de site construit dans ${dist} : lancer \`npm run build\`.`);

// --- Envoi ----------------------------------------------------------------------------------

let distant;
try {
  const reglages = { ...serveur, utilisateur, motDePasse, dossier: env('FTP_DOSSIER') ?? '.' };
  distant = sftp
    ? await connecterSftp({ ...reglages, cle, phrase: process.env.FTP_CLE_PHRASE, verifierHote })
    : await connecterFtp({ ...reglages, tls });
  if (!sftp && tls === 'aucun') {
    console.warn('Attention : FTP sans chiffrement, le mot de passe circule en clair.');
  }
  const { racine } = distant;
  const chemin = (nom) => path.posix.join(racine, nom);
  const etat = options.tout
    ? null
    : lireEtat((await distant.lire(chemin(ETAT))) ?? '', (nom) =>
        console.warn(
          `Attention : entrée ignorée dans ${ETAT} (chemin refusé, ni envoyé ni supprimé) : ${montrer(nom)}.`,
        ),
      );
  const { envois, suppressions, gardes } = planifier(local, etat, { elaguer: options.elaguer });

  const tailles = new Map(
    await Promise.all(envois.map(async (nom) => [nom, (await stat(path.join(dist, nom))).size])),
  );
  const total = [...tailles.values()].reduce((somme, taille) => somme + taille, 0);
  console.log(
    `${serveur.protocole}://${serveur.hote}${racine} — ${etat ? 'déploiement précédent trouvé' : 'aucun déploiement précédent connu, envoi complet'} : ` +
      `${envois.length} fichier(s) à envoyer (${mo(total)}), ${suppressions.length} à supprimer.`,
  );
  if (!local['telechargements/manifeste.json'] || !Object.keys(local).some(estInstallateur)) {
    console.warn(
      'Attention : aucun installateur dans le site construit (`npm run releases` avant le build).',
    );
  }
  if (gardes.length > 0) {
    console.log(
      `${gardes.length} installateur(s) ou fichier(s) de mise à jour absent(s) du site construit, ` +
        'gardé(s) sur le serveur ' +
        '(non proposés par le site ; `--elaguer` pour les supprimer) :',
    );
    for (const nom of gardes) console.log(`  = ${nom}`);
  }

  if (options.essai) {
    for (const nom of envois) console.log(`  + ${nom}`);
    for (const nom of suppressions) console.log(`  - ${nom}`);
    console.log('Essai : rien n’a été modifié.');
  } else {
    let dossierCourant = null;
    for (const [i, nom] of envois.entries()) {
      const dossier = path.posix.dirname(nom);
      if (dossier !== dossierCourant) {
        await distant.creerDossier(chemin(dossier));
        dossierCourant = dossier;
      }
      console.log(`  [${i + 1}/${envois.length}] ${nom} (${mo(tailles.get(nom))})`);
      await distant.envoyer(path.join(dist, nom), chemin(nom));
    }
    for (const nom of suppressions) {
      console.log(`  - ${nom}`);
      await distant.supprimer(chemin(nom));
    }
    const nouvelEtat = etatApres(local, etat, gardes);
    for (const dossier of dossiersVides(suppressions, nouvelEtat)) {
      await distant.supprimerDossierVide(chemin(dossier));
    }
    // L'état en dernier : si l'envoi échoue en route, le suivant reprend depuis l'ancien.
    await distant.ecrire(ecrireEtat(nouvelEtat), chemin(ETAT));
    console.log('Site déployé.');
  }
} catch (erreur) {
  echouer(`Déploiement interrompu : ${erreur?.message ?? erreur}`);
} finally {
  distant?.fermer();
}
