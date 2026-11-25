#!/usr/bin/env node
/**
 * Paquet à déposer chez un hébergeur : le site construit (`dist/`) dans une archive zip,
 * à décompresser à la racine du site (gestionnaire de fichiers de l'hébergeur, FTP…).
 *
 *   npm run paquet                    construit le site, puis l'archive
 *   node scripts/paquet.mjs [--dist dist] [--sortie paquets/bestiaire-site-2026-10-27.zip]
 *
 * Les installateurs sont ceux de public/telechargements/ au moment du build (`npm run
 * releases` les récupère). Pour envoyer directement par FTP, voir scripts/deployer.mjs.
 */
import { mkdir, stat } from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { parseArgs } from 'node:util';
import { listerFichiers } from './lib/deploiement.mjs';
import { ecrireZip } from './lib/zip.mjs';

const racineProjet = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const jour = new Date().toISOString().slice(0, 10);

const { values: options } = parseArgs({
  options: {
    dist: { type: 'string', default: path.join(racineProjet, 'dist') },
    sortie: {
      type: 'string',
      default: path.join(racineProjet, 'paquets', `bestiaire-site-${jour}.zip`),
    },
  },
});

const dist = path.resolve(options.dist);
const sortie = path.resolve(options.sortie);

const fichiers = await listerFichiers(dist).catch(() => []);
if (!fichiers.includes('index.html')) {
  console.error(`Pas de site construit dans ${dist} : lancer d'abord \`npm run build\`.`);
  process.exit(1);
}
if (!fichiers.some((nom) => /^telechargements\/[^/]+\/[^/]+\//.test(nom))) {
  console.warn(
    'Attention : aucun installateur dans le site (`npm run releases` avant `npm run paquet`).',
  );
}

await mkdir(path.dirname(sortie), { recursive: true });
const taille = await ecrireZip(
  sortie,
  fichiers.map((nom) => ({ nom, chemin: path.join(dist, nom) })),
);
const site = (await Promise.all(fichiers.map((nom) => stat(path.join(dist, nom))))).reduce(
  (total, info) => total + info.size,
  0,
);
const mo = (octets) => `${(octets / 1e6).toFixed(1)} Mo`;
console.log(
  `${path.relative(process.cwd(), sortie)} : ${fichiers.length} fichiers, ${mo(site)} → ${mo(taille)}.`,
);
console.log('À décompresser à la racine du site chez l’hébergeur (public_html, www…).');
