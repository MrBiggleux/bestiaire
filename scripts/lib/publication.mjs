/**
 * Applications publiées : publication.json, à la racine du dépôt. Lu par le site
 * (src/data/applications.ts), le build (vite.config.ts), le manifeste des téléchargements et la
 * récupération des releases.
 */
import { readFile } from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

export const FICHIER_PUBLICATION = path.resolve(
  path.dirname(fileURLToPath(import.meta.url)),
  '../../publication.json',
);

/** Vérifie le contenu du fichier : `{ applications: { <id>: true | false } }`. */
export function validerPublication(contenu) {
  const applications = contenu?.applications;
  if (!applications || typeof applications !== 'object' || Array.isArray(applications)) {
    throw new Error('publication.json : objet « applications » attendu.');
  }
  for (const [app, publiee] of Object.entries(applications)) {
    if (typeof publiee !== 'boolean') {
      throw new Error(`publication.json : « ${app} » doit valoir true ou false.`);
    }
  }
  return applications;
}

/** `{ gitsune: true, galerisu: false, … }`. */
export async function lirePublication(fichier = FICHIER_PUBLICATION) {
  return validerPublication(JSON.parse(await readFile(fichier, 'utf8')));
}

/** Une application absente du fichier n'est pas publiée. */
export const estPubliee = (publication, app) => publication[app] === true;
