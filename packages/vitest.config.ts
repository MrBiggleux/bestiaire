import { fileURLToPath } from 'node:url';
import { defineConfig } from 'vitest/config';

// Tests des paquets TypeScript partagés `@bestiaire/*` (docs/KIT.md), à part de ceux du site :
// `npm run kit:test`, depuis la racine du dépôt.
const packages = fileURLToPath(new URL('.', import.meta.url));

export default defineConfig({
  resolve: {
    // Un paquet en importe un autre par son nom (`@bestiaire/diagram`), comme dans les
    // applications (même alias que leur vite.config.ts).
    alias: [{ find: /^@bestiaire\/([^/]+)$/, replacement: `${packages}$1/src/index.ts` }],
  },
  test: {
    include: ['packages/*/{src,tests}/**/*.test.{ts,tsx}'],
    passWithNoTests: true,
  },
});
