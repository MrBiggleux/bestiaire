import { defineConfig } from 'vitest/config';

// Tests des paquets TypeScript partagés `@bestiaire/*` (docs/KIT.md), à part de ceux du site :
// `npm run kit:test`, depuis la racine du dépôt. Aucun paquet n'est encore là : la commande
// réussit sans test.
export default defineConfig({
  test: {
    include: ['packages/*/{src,tests}/**/*.test.{ts,tsx}'],
    passWithNoTests: true,
  },
});
