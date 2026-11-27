/**
 * Écrit public/bestiaire.svg (icône de l'onglet, logo du README) : un pétale par application
 * publiée (publication.json), aux couleurs de src/styles/themes.css. Lancé par `npm run dev` et
 * `npm run build`, ou seul : `npm run embleme`. Voir scripts/lib/embleme.mjs.
 */
import { readFile, writeFile } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';
import { couleursEmbleme, emblemeSvg } from './lib/embleme.mjs';
import { lirePublication } from './lib/publication.mjs';

const racine = new URL('../', import.meta.url);
const publication = await lirePublication();
const publiees = Object.keys(publication).filter((id) => publication[id]);
const css = await readFile(new URL('src/styles/themes.css', racine), 'utf8');
const cible = fileURLToPath(new URL('public/bestiaire.svg', racine));
const svg = emblemeSvg(couleursEmbleme(css, publiees));
const avant = await readFile(cible, 'utf8').catch(() => '');
if (avant !== svg) {
  await writeFile(cible, svg);
  console.log(`bestiaire.svg : ${publiees.length} pétales (${publiees.join(', ')}).`);
}
