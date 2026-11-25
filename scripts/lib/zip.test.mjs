import { mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { crc32, inflateRawSync } from 'node:zlib';
import { afterAll, describe, expect, it } from 'vitest';
import { ecrireZip } from './zip.mjs';

/** Relit une archive par son répertoire central : { nom: contenu }. */
function lireZip(archive) {
  const fin = archive.lastIndexOf(Buffer.from([0x50, 0x4b, 0x05, 0x06]));
  const nombre = archive.readUInt16LE(fin + 10);
  let position = archive.readUInt32LE(fin + 16);
  const fichiers = {};
  for (let i = 0; i < nombre; i++) {
    expect(archive.readUInt32LE(position)).toBe(0x02014b50);
    const methode = archive.readUInt16LE(position + 10);
    const crc = archive.readUInt32LE(position + 16);
    const taille = archive.readUInt32LE(position + 20);
    const longueurNom = archive.readUInt16LE(position + 28);
    const local = archive.readUInt32LE(position + 42);
    const nom = archive.toString('utf8', position + 46, position + 46 + longueurNom);
    const debut = local + 30 + archive.readUInt16LE(local + 26);
    const donnees = archive.subarray(debut, debut + taille);
    const contenu = methode === 8 ? inflateRawSync(donnees) : donnees;
    expect(crc32(contenu)).toBe(crc);
    fichiers[nom] = { methode, contenu: contenu.toString('utf8') };
    position += 46 + longueurNom;
  }
  return fichiers;
}

describe('ecrireZip', () => {
  const dossiers = [];
  afterAll(() => Promise.all(dossiers.map((d) => rm(d, { recursive: true, force: true }))));

  it('écrit une archive relisible, compressée sauf pour les fichiers déjà compressés', async () => {
    const dossier = await mkdtemp(path.join(tmpdir(), 'bestiaire-zip-'));
    dossiers.push(dossier);
    const page = '<!doctype html>'.repeat(50);
    await writeFile(path.join(dossier, 'index.html'), page);
    await writeFile(path.join(dossier, 'capture.webp'), 'déjà compressé'.repeat(20));
    const cible = path.join(dossier, 'site.zip');

    const taille = await ecrireZip(cible, [
      { nom: 'index.html', chemin: path.join(dossier, 'index.html') },
      { nom: 'captures/écran.webp', chemin: path.join(dossier, 'capture.webp') },
    ]);

    const archive = await readFile(cible);
    expect(archive.length).toBe(taille);
    expect(lireZip(archive)).toEqual({
      'index.html': { methode: 8, contenu: page },
      'captures/écran.webp': { methode: 0, contenu: 'déjà compressé'.repeat(20) },
    });
  });
});
