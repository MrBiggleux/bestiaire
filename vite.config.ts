import { rm } from 'node:fs/promises';
import path from 'node:path';
import type { Plugin } from 'vite';
import { defineConfig } from 'vitest/config';
import react from '@vitejs/plugin-react';
import publication from './publication.json' with { type: 'json' };
import { avecPolitique } from './scripts/lib/csp.mjs';
import { adressesDesLots, avecLots } from './scripts/lib/lots.mjs';

/**
 * Retire du site construit ce qui ne doit pas être publié : Vite copie tout public/, y compris
 * public/skipped/ (fichiers gardés en local) et public/telechargements/<app>/ des applications
 * non publiées (publication.json).
 */
function sansApplicationsMasquees(): Plugin {
  let sortie = 'dist';
  return {
    name: 'sans-applications-masquees',
    apply: 'build',
    configResolved(config) {
      sortie = path.resolve(config.root, config.build.outDir);
    },
    async closeBundle() {
      await rm(path.join(sortie, 'skipped'), { recursive: true, force: true });
      for (const [app, publiee] of Object.entries(publication.applications)) {
        if (!publiee) {
          await rm(path.join(sortie, 'telechargements', app), { recursive: true, force: true });
        }
      }
    },
  };
}

/**
 * Écrit dans la page construite l'adresse du lot de textes de chaque langue
 * (scripts/lib/lots.mjs) : le script en ligne d'index.html précharge ainsi celui de la langue du
 * visiteur en même temps que le script du site, au lieu d'attendre que celui-ci le demande.
 */
function lotsDeLangue(): Plugin {
  let base = './';
  return {
    name: 'lots-de-langue',
    apply: 'build',
    configResolved(config) {
      base = config.base;
    },
    transformIndexHtml: {
      // Après les transformations de Vite, une fois les fichiers nommés (`bundle`).
      order: 'post',
      handler: (html, contexte) =>
        avecLots(html, adressesDesLots(contexte.bundle ?? {}), {
          base,
          langues: ['fr', 'en', 'sr'],
        }),
    },
  };
}

/**
 * Pose la Content-Security-Policy du site dans la page construite (scripts/lib/csp.mjs) : une
 * balise <meta> qui n'accepte que les fichiers du site, et le script du thème par son empreinte.
 * À la construction seulement (`apply: 'build'`) : `npm run dev` a besoin des scripts et styles
 * en ligne de Vite et de sa WebSocket, que cette politique refuserait.
 */
function politiqueDeContenu(): Plugin {
  return {
    name: 'politique-de-contenu',
    apply: 'build',
    transformIndexHtml: {
      // Après les transformations de Vite : l'empreinte est celle du script tel qu'il est publié.
      order: 'post',
      handler: (html) => avecPolitique(html),
    },
  };
}

// `base: './'` : chemins relatifs, le site fonctionne à la racine d'un domaine comme dans un
// sous-dossier (GitHub Pages, NAS, simple dossier ouvert par un serveur statique).
export default defineConfig({
  base: './',
  // `politiqueDeContenu` en dernier : l'empreinte du script en ligne se calcule une fois les
  // adresses des lots écrites dedans.
  plugins: [react(), sansApplicationsMasquees(), lotsDeLangue(), politiqueDeContenu()],
  test: {
    include: ['src/**/*.test.ts', 'scripts/**/*.test.mjs'],
  },
});
