import { open, readdir } from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { HAUTEUR_CAPTURE, LARGEUR_CAPTURE } from '../src/data/applications.ts';

const dossier = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../public/captures');

/** Taille d'une image WebP, lue dans son en-tête (formats VP8, VP8L et VP8X). */
function tailleWebp(entete) {
  if (entete.toString('latin1', 0, 4) !== 'RIFF' || entete.toString('latin1', 8, 12) !== 'WEBP')
    return null;
  const format = entete.toString('latin1', 12, 16);
  if (format === 'VP8 ')
    return {
      largeur: entete.readUInt16LE(26) & 0x3fff,
      hauteur: entete.readUInt16LE(28) & 0x3fff,
    };
  if (format === 'VP8L') {
    const bits = entete.readUInt32LE(21);
    return { largeur: (bits & 0x3fff) + 1, hauteur: ((bits >>> 14) & 0x3fff) + 1 };
  }
  if (format === 'VP8X')
    return { largeur: entete.readUIntLE(24, 3) + 1, hauteur: entete.readUIntLE(27, 3) + 1 };
  return null;
}

async function enteteDe(fichier) {
  const descripteur = await open(path.join(dossier, fichier));
  try {
    const { buffer } = await descripteur.read(Buffer.alloc(32), 0, 32, 0);
    return buffer;
  } finally {
    await descripteur.close();
  }
}

describe('captures de public/captures', () => {
  it('ont toutes la taille annoncée aux <img> (LARGEUR_CAPTURE × HAUTEUR_CAPTURE)', async () => {
    const fichiers = (await readdir(dossier)).filter((nom) => nom.endsWith('.webp')).sort();
    expect(fichiers.length).toBeGreaterThan(0);
    const autres = [];
    for (const fichier of fichiers) {
      const taille = tailleWebp(await enteteDe(fichier));
      if (taille?.largeur !== LARGEUR_CAPTURE || taille?.hauteur !== HAUTEUR_CAPTURE)
        autres.push(
          `${fichier} : ${taille ? `${taille.largeur} × ${taille.hauteur}` : 'illisible'}`,
        );
    }
    expect(autres).toEqual([]);
  });
});
