import { defineConfig } from 'vitest/config';
import react from '@vitejs/plugin-react';

// `base: './'` : chemins relatifs, le site fonctionne à la racine d'un domaine comme dans un
// sous-dossier (GitHub Pages, NAS, simple dossier ouvert par un serveur statique).
export default defineConfig({
  base: './',
  plugins: [react()],
  test: {
    include: ['src/**/*.test.ts', 'scripts/**/*.test.mjs'],
  },
});
