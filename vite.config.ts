import { rm } from 'node:fs/promises';
import path from 'node:path';
import type { Plugin } from 'vite';
import { defineConfig } from 'vitest/config';
import react from '@vitejs/plugin-react';
import publication from './publication.json';

/**
 * Retire du site construit les installateurs des applications non publiées
 * (publication.json) : Vite copie tout public/, y compris public/telechargements/<app>/.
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
      for (const [app, publiee] of Object.entries(publication.applications)) {
        if (!publiee) {
          await rm(path.join(sortie, 'telechargements', app), { recursive: true, force: true });
        }
      }
    },
  };
}

// `base: './'` : chemins relatifs, le site fonctionne à la racine d'un domaine comme dans un
// sous-dossier (GitHub Pages, NAS, simple dossier ouvert par un serveur statique).
export default defineConfig({
  base: './',
  plugins: [react(), sansApplicationsMasquees()],
  test: {
    include: ['src/**/*.test.ts', 'scripts/**/*.test.mjs'],
  },
});
