/**
 * Écriture d'une archive zip sans dépendance (zlib de Node), pour `npm run paquet`.
 *
 * Format classique (pas de ZIP64) : 4 Gio et 65 535 fichiers au plus, bien au-delà du site.
 * Les fichiers déjà compressés (installateurs, images) sont stockés tels quels ; les autres
 * sont compressés (deflate) quand cela les réduit.
 */
import { open, readFile } from 'node:fs/promises';
import { crc32, deflateRawSync } from 'node:zlib';

const DEJA_COMPRESSES =
  /\.(zip|gz|tgz|7z|exe|msi|dmg|appimage|deb|rpm|pkg|webp|png|jpe?g|gif|avif|woff2?|mp4|webm)$/i;
const LIMITE = 0xffffffff;

/** Date et heure au format MS-DOS (à 2 secondes près, heure locale). */
function dateDos(date) {
  const annee = Math.max(date.getFullYear(), 1980);
  return {
    heure: (date.getHours() << 11) | (date.getMinutes() << 5) | (date.getSeconds() >> 1),
    jour: ((annee - 1980) << 9) | ((date.getMonth() + 1) << 5) | date.getDate(),
  };
}

/**
 * Écrit `cible` avec les `entrees` ({ nom: chemin dans l'archive, avec `/` ; chemin : fichier
 * local }) ; renvoie la taille de l'archive. Un seul fichier en mémoire à la fois.
 */
export async function ecrireZip(cible, entrees, date = new Date()) {
  if (entrees.length > 0xffff) throw new Error('Plus de 65 535 fichiers : trop pour un zip.');
  const { heure, jour } = dateDos(date);
  const sortie = await open(cible, 'w');
  const central = [];
  let position = 0;
  const ecrire = async (tampon) => {
    await sortie.write(tampon);
    position += tampon.length;
  };
  try {
    for (const { nom, chemin } of entrees) {
      const contenu = await readFile(chemin);
      const crc = crc32(contenu);
      let methode = 0;
      let donnees = contenu;
      if (!DEJA_COMPRESSES.test(nom)) {
        const compresse = deflateRawSync(contenu, { level: 9 });
        if (compresse.length < contenu.length) {
          methode = 8;
          donnees = compresse;
        }
      }
      if (position + donnees.length > LIMITE || contenu.length > LIMITE) {
        throw new Error('Archive de plus de 4 Gio : réduire le nombre de versions gardées.');
      }
      const nomOctets = Buffer.from(nom, 'utf8');
      // En-tête local (30 octets), drapeau 0x0800 : noms en UTF-8.
      const local = Buffer.alloc(30);
      local.writeUInt32LE(0x04034b50, 0);
      local.writeUInt16LE(20, 4);
      local.writeUInt16LE(0x0800, 6);
      local.writeUInt16LE(methode, 8);
      local.writeUInt16LE(heure, 10);
      local.writeUInt16LE(jour, 12);
      local.writeUInt32LE(crc, 14);
      local.writeUInt32LE(donnees.length, 18);
      local.writeUInt32LE(contenu.length, 22);
      local.writeUInt16LE(nomOctets.length, 26);
      local.writeUInt16LE(0, 28);

      // Entrée du répertoire central (46 octets), écrite à la fin.
      const entree = Buffer.alloc(46);
      entree.writeUInt32LE(0x02014b50, 0);
      entree.writeUInt16LE(0x0314, 4); // créé sous Unix, version 2.0
      entree.writeUInt16LE(20, 6);
      entree.writeUInt16LE(0x0800, 8);
      entree.writeUInt16LE(methode, 10);
      entree.writeUInt16LE(heure, 12);
      entree.writeUInt16LE(jour, 14);
      entree.writeUInt32LE(crc, 16);
      entree.writeUInt32LE(donnees.length, 20);
      entree.writeUInt32LE(contenu.length, 24);
      entree.writeUInt16LE(nomOctets.length, 28);
      entree.writeUInt32LE((0o100644 << 16) >>> 0, 38); // droits rw-r--r--
      entree.writeUInt32LE(position, 42);
      central.push(entree, nomOctets);

      await ecrire(local);
      await ecrire(nomOctets);
      await ecrire(donnees);
    }

    const debutCentral = position;
    for (const morceau of central) await ecrire(morceau);
    const fin = Buffer.alloc(22);
    fin.writeUInt32LE(0x06054b50, 0);
    fin.writeUInt16LE(entrees.length, 8);
    fin.writeUInt16LE(entrees.length, 10);
    fin.writeUInt32LE(position - debutCentral, 12);
    fin.writeUInt32LE(debutCentral, 16);
    await ecrire(fin);
    return position;
  } finally {
    await sortie.close();
  }
}
