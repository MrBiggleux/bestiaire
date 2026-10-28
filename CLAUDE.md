# Bestiaire — notes pour les agents

Site vitrine de la suite Bestiaire (Gitsune, Datanuki, Loginu, Makeneko, Snapitachi,
Galerisu, Kodama, Kagiryu) et page de téléchargement de ses applications : React 19 /
TypeScript (Vite), site statique, aucune ressource extérieure chargée à l'exécution. Voir
README.md.

- Catalogue : `src/data/applications.ts` (données sans texte : icônes des points forts,
  systèmes, captures ; les textes sont traduits, voir Langues). Publication :
  `publication.json` à la racine (`false` masque une application de tout le site — accueil,
  pages, téléchargements, pied de page, logo — et ses installateurs ne sont ni récupérés, ni
  listés, ni copiés dans `dist/` : `scripts/lib/publication.mjs`, plugin de vite.config.ts ;
  `VITE_APPS_MASQUEES=1` les montre sous `npm run dev`) ; le site ne lit que
  `APPLICATIONS_VISIBLES` / `useCatalogue()`,
  et aucun texte ne compte les applications (« six… »). Icônes :
  `public/apps/<id>.svg`, copies des `public/<id>.svg` des dépôts des applications (ne pas
  les redessiner ici). Captures : `public/captures/*.webp` (1440 × 900).
- Navigation par l'ancre (`#/gitsune`) : `src/lib/navigation.ts` (View Transitions +
  `flushSync`), lue par `useRoute` (`useSyncExternalStore`). Liens internes : `<Lien>`.
- Téléchargements : arborescence `public/telechargements/<app>/<version>/`, jamais suivie par
  Git (seul son README l'est) ; `scripts/manifeste.mjs` produit `manifeste.json`, lu au
  chargement par `src/lib/telechargements.ts` (`use()` + `<Suspense>`). Reconnaissance des
  fichiers : `scripts/lib/fichiers.mjs` (testé) ; convention dans
  `public/telechargements/README.md` (garder les deux alignés). Mises à jour
  (`tauri-plugin-updater`, applications de `scripts/mises-a-jour.json`) : manifestes
  `<app>/updates/{stable,beta}.json` écrits par `manifeste.mjs`, logique testée dans
  `scripts/lib/mises-a-jour.mjs` ; `.sig`, `.app.tar.gz` et `freshness.json(.sig)` recopiés par
  `recuperer-releases.mjs`, gardés en ligne par le déploiement ; fichiers de fraîcheur jamais
  modifiés par le site.
- Publication : `.github/workflows/publication.yml` (tag `v*`, manuel, `repository_dispatch`
  `release-publiee`) → `scripts/recuperer-releases.mjs` (releases des dépôts de
  `scripts/depots.json`, choix dans `scripts/lib/releases.mjs`, testé) → build → GitHub
  Pages (1 Go au plus : `MAX_VERSIONS`). Notes de version : texte des releases nettoyé
  (`nettoyerNotes`), historique de toutes les releases (`<app>/historique.json` → manifeste
  `historique`), rendu par `src/lib/markdown.ts` (testé) + `NotesVersion` ; page
  `#/<app>/notes` (`PageNotes`). Dépôt privé, minutes Actions comptées : pas
  d'autre déclencheur sans demande. Hébergeur : déploiement SFTP ou FTPS incrémental
  (`scripts/deployer.mjs`, connexions dans `scripts/lib/transports.mjs`, plan testé dans
  `scripts/lib/deploiement.mjs` ; SFTP : clé du serveur vérifiée par `FTP_EMPREINTE`) si la variable
  `FTP_SERVEUR` existe, GitHub Pages coupé par `GITHUB_PAGES=non` ; `npm run paquet` produit
  un zip de `dist/` (`scripts/lib/zip.mjs`, sans dépendance). Mot de passe ou clé : secret
  Actions ou saisie au clavier, jamais dans un fichier.
- Thèmes : `data-kind` (`dark` / `light`) sur <html>, comme les applications de la suite ;
  couleurs uniquement dans `src/styles/themes.css` (palette, `[data-app]` pour le dégradé de
  chaque application), jamais dans les composants ni dans `site.css`.
- Ne jamais affirmer une fonction qu'une application n'a pas : vérifier dans son README.
- Vérifications : `npm run format:check && npm run lint && npm run typecheck && npm test`.
- Langues : français (référence typée), anglais et serbe en alphabet latin, comme les
  applications : `src/i18n/locales/` (interface) et `src/i18n/applications/` (textes des
  applications) ; une clé ou un texte manquant ne compile pas, `i18n.test.ts` vérifie le
  reste. Tout nouveau texte visible : les trois langues. Lecture : `useT()`, `useCatalogue()`,
  `useLocale()` (nombres et dates).
- Textes, commentaires et docs en français. Quelques « astuce React : … » en commentaire sont
  bienvenus (l'auteur apprend React).
- Titres de PR / commits en Conventional Commits.
