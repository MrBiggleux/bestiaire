/**
 * Connexions de scripts/deployer.mjs : FTP (chiffré par défaut, basic-ftp) ou SFTP (SSH, ssh2),
 * derrière une même interface, avec des chemins distants absolus :
 *
 *   racine                         dossier du site chez l'hébergeur (créé au besoin)
 *   creerDossier(chemin)           crée le dossier et ses parents
 *   envoyer(local, distant)        envoie un fichier
 *   lire(distant)                  contenu texte, `null` si le fichier n'existe pas
 *   ecrire(texte, distant)
 *   supprimer(distant)             sans erreur si le fichier n'existe plus
 *   supprimerDossierVide(distant)  sans erreur s'il n'est pas vide
 *   fermer()
 */
import { createHash } from 'node:crypto';
import path from 'node:path';
import { Readable, Writable } from 'node:stream';

/**
 * Lit `FTP_SERVEUR` : `sftp://ssh.exemple.fr[:22]` pour SFTP ; `ftp.exemple.fr[:21]` (ou
 * `ftp://`, `ftps://`) pour FTP.
 */
export function lireServeur(texte) {
  const brut = texte.trim();
  if (!brut) return null;
  let adresse;
  try {
    adresse = new URL(/^[a-z]+:\/\//i.test(brut) ? brut : `ftp://${brut}`);
  } catch {
    return null;
  }
  const protocole = adresse.protocol.slice(0, -1).toLowerCase();
  if (!['ftp', 'ftps', 'sftp'].includes(protocole) || !adresse.hostname) return null;
  return {
    protocole: protocole === 'sftp' ? 'sftp' : 'ftp',
    hote: adresse.hostname,
    port: adresse.port ? Number(adresse.port) : undefined,
  };
}

/** Empreinte d'une clé d'hôte SSH, au format de `ssh-keygen -lf` (`SHA256:…`). */
export function empreinteCle(cle) {
  return `SHA256:${createHash('sha256').update(cle).digest('base64').replace(/=+$/, '')}`;
}

// --- FTP ------------------------------------------------------------------------------------

export async function connecterFtp({ hote, port, utilisateur, motDePasse, tls, dossier }) {
  const { Client } = await import('basic-ftp');
  const client = new Client(60_000);
  await client.access({
    host: hote,
    port,
    user: utilisateur,
    password: motDePasse,
    secure: tls === 'aucun' ? false : tls === 'implicite' ? 'implicit' : true,
  });
  if (dossier && dossier !== '.') await client.ensureDir(dossier);
  const racine = await client.pwd();
  return {
    racine,
    creerDossier: (chemin) => client.ensureDir(chemin),
    envoyer: (local, distant) => client.uploadFrom(local, distant),
    async lire(distant) {
      const morceaux = [];
      const collecte = new Writable({
        write(morceau, _encodage, suite) {
          morceaux.push(morceau);
          suite();
        },
      });
      try {
        await client.downloadTo(collecte, distant);
        return Buffer.concat(morceaux).toString('utf8');
      } catch (erreur) {
        if (erreur?.code === 550) return null;
        throw erreur;
      }
    },
    ecrire: (texte, distant) => client.uploadFrom(Readable.from([Buffer.from(texte)]), distant),
    supprimer: (distant) => client.remove(distant, true),
    supprimerDossierVide: (distant) => client.removeEmptyDir(distant).catch(() => {}),
    fermer: () => client.close(),
  };
}

// --- SFTP -----------------------------------------------------------------------------------

const PAS_DE_FICHIER = 2; // SSH_FX_NO_SUCH_FILE

/**
 * `verifierHote(empreinte)` décide si l'on fait confiance au serveur (renvoie un booléen ou une
 * promesse) : jamais de connexion à un serveur dont la clé n'a pas été vérifiée.
 */
export async function connecterSftp({
  hote,
  port,
  utilisateur,
  motDePasse,
  cle,
  phrase,
  dossier,
  verifierHote,
}) {
  const { Client } = await import('ssh2');
  const connexion = new Client();
  await new Promise((resolve, reject) => {
    connexion.once('ready', resolve).once('error', reject);
    connexion.connect({
      host: hote,
      port: port ?? 22,
      username: utilisateur,
      ...(cle ? { privateKey: cle, passphrase: phrase } : { password: motDePasse }),
      readyTimeout: 60_000,
      hostVerifier: (cleHote, verifier) => {
        Promise.resolve(verifierHote(empreinteCle(cleHote))).then(verifier, () => verifier(false));
      },
    });
  });
  const sftp = await new Promise((resolve, reject) =>
    connexion.sftp((erreur, session) => (erreur ? reject(erreur) : resolve(session))),
  );
  // Les méthodes de ssh2 prennent un rappel (erreur, résultat) : on les change en promesses.
  const appel = (methode, ...args) =>
    new Promise((resolve, reject) =>
      sftp[methode](...args, (erreur, resultat) => (erreur ? reject(erreur) : resolve(resultat))),
    );

  const existants = new Set();
  async function creerDossier(chemin) {
    let courant = chemin.startsWith('/') ? '/' : '';
    for (const partie of chemin.split('/').filter(Boolean)) {
      courant = path.posix.join(courant, partie);
      if (existants.has(courant)) continue;
      try {
        await appel('stat', courant);
      } catch (erreur) {
        if (erreur?.code !== PAS_DE_FICHIER) throw erreur;
        await appel('mkdir', courant);
      }
      existants.add(courant);
    }
  }

  const racine = path.posix.resolve(await appel('realpath', '.'), dossier);
  await creerDossier(racine);
  return {
    racine,
    creerDossier,
    envoyer: (local, distant) => appel('fastPut', local, distant),
    async lire(distant) {
      try {
        return (await appel('readFile', distant)).toString('utf8');
      } catch (erreur) {
        if (erreur?.code === PAS_DE_FICHIER) return null;
        throw erreur;
      }
    },
    ecrire: (texte, distant) => appel('writeFile', distant, Buffer.from(texte)),
    async supprimer(distant) {
      try {
        await appel('unlink', distant);
      } catch (erreur) {
        if (erreur?.code !== PAS_DE_FICHIER) throw erreur;
      }
    },
    supprimerDossierVide: (distant) => appel('rmdir', distant).catch(() => {}),
    fermer: () => connexion.end(),
  };
}
