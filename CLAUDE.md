# Bestiaire — notes pour les agents

Site vitrine de la suite Bestiaire (Gitsune, Datanuki, Loginu, Makeneko, Snapitachi,
Galerisu) et page de téléchargement de ses applications : React 19 / TypeScript (Vite), site
statique, aucune ressource extérieure chargée à l'exécution. Voir README.md.

- Catalogue : `src/data/applications.ts` (textes, points forts, captures). Icônes :
  `public/apps/<id>.svg`, copies des `public/<id>.svg` des dépôts des applications (ne pas
  les redessiner ici). Captures : `public/captures/*.webp` (1440 × 900).
- Navigation par l'ancre (`#/gitsune`) : `src/lib/navigation.ts` (View Transitions +
  `flushSync`), lue par `useRoute` (`useSyncExternalStore`). Liens internes : `<Lien>`.
- Téléchargements : arborescence `public/telechargements/<app>/<version>/`, jamais suivie par
  Git (seul son README l'est) ; `scripts/manifeste.mjs` produit `manifeste.json`, lu au
  chargement par `src/lib/telechargements.ts` (`use()` + `<Suspense>`). Reconnaissance des
  fichiers : `scripts/lib/fichiers.mjs` (testé) ; convention dans
  `public/telechargements/README.md` (garder les deux alignés).
- Publication : `.github/workflows/publication.yml` (tag `v*`, manuel, `repository_dispatch`
  `release-publiee`) → `scripts/recuperer-releases.mjs` (releases des dépôts de
  `scripts/depots.json`, choix dans `scripts/lib/releases.mjs`, testé) → build → GitHub
  Pages (1 Go au plus : `MAX_VERSIONS`). Dépôt privé, minutes Actions comptées : pas
  d'autre déclencheur sans demande.
- Thèmes : `data-kind` (`dark` / `light`) sur <html>, comme les applications de la suite ;
  couleurs uniquement dans `src/styles/themes.css` (palette, `[data-app]` pour le dégradé de
  chaque application), jamais dans les composants ni dans `site.css`.
- Ne jamais affirmer une fonction qu'une application n'a pas : vérifier dans son README.
- Vérifications : `npm run format:check && npm run lint && npm run typecheck && npm test`.
- Textes, commentaires et docs en français. Quelques « astuce React : … » en commentaire sont
  bienvenus (l'auteur apprend React).
- Titres de PR / commits en Conventional Commits.
