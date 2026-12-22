# Bestiaire — notes pour les agents

Site vitrine de la suite Bestiaire (Gitsune, Datanuki, Loginu, Makeneko, Snapitachi,
Galerisu, Kodama, Kagiryu, Inkoi, Baku) et page de téléchargement de ses applications : React 19 /
TypeScript (Vite), site statique, aucune ressource extérieure chargée à l'exécution. Voir
README.md. Le dépôt porte aussi le code partagé des applications (le « kit », voir la
dernière section).

- Catalogue : `src/data/applications.ts` (données sans texte : icônes des points forts,
  systèmes, captures ; les textes sont traduits, voir Langues). Publication :
  `publication.json` à la racine (`false` masque une application de tout le site — accueil,
  pages, téléchargements, pied de page, logo — et ses installateurs ne sont ni récupérés, ni
  listés, ni copiés dans `dist/` : `scripts/lib/publication.mjs`, plugin de vite.config.ts ;
  `VITE_APPS_MASQUEES=1` les montre sous `npm run dev`) ; le site ne lit que
  `APPLICATIONS_VISIBLES` / `useCatalogue()`,
  et aucun texte ne compte les applications (« six… ») ; l'emblème `public/bestiaire.svg` est
  produit par `scripts/embleme.mjs` (`npm run dev` / `build`). Icônes :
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
  `#/<app>/notes` (`PageNotes`). Notes traduites : changelogs traduits du dépôt de chaque
  application (`scripts/notes-traduites.json`, `scripts/lib/notes-traduites.mjs`, testé) →
  `traductions` de l'historique, choisies par `notesDans` (repli sur la langue d'origine,
  `langueNotes`). Pas d'autre déclencheur sans demande. Publication depuis une application (`npm run publication`
  de chacune, `--release` ou `--sortie`) : versions sans release jamais retirées par
  `recuperer-releases.mjs`, historiques fusionnés (`completerHistorique`, testé).
  Hébergeur : déploiement SFTP ou FTPS incrémental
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
- Docs (`*.md` : README, `docs/`, README des dossiers) en anglais par défaut ; ce fichier et les
  commentaires du code en français ; textes du site dans les trois langues (voir Langues). Quelques
  « astuce React : … » en commentaire sont bienvenus (l'auteur apprend React).
- Titres de PR / commits en Conventional Commits.

## Kit : code partagé de la suite (docs/KIT.md)

- Crates Rust `crates/bestiaire-*` (espace de travail Cargo à la racine, édition 2024,
  `rustfmt.toml` à 120 colonnes) : `bestiaire-secrets` (trousseau), `bestiaire-net` (client
  HTTP, SSRF, reprises, erreurs codées sans texte traduit), `bestiaire-logparse` (moteur
  d'analyse des logs repris de Loginu, profils de build, ANSI), `bestiaire-logingest`
  (réception des logs reprise de Loginu : sources suivies, dossiers, flux en mémoire, écoute
  HTTP / UDP / syslog / OTLP, désactivée par défaut, boucle locale sauf demande),
  `bestiaire-connectors`
  (Jira, Confluence, webhooks repris d'Inkoi ; hébergement Cloud / Server choisi par
  l'utilisateur, réseau local sur déclaration du site, erreurs codées ; GitHub repris de
  Gitsune : jeton personnel ou connexion par code, PR, revue, Actions, projets ; alertes
  code scanning et envoi SARIF repris de Makeneko), `bestiaire-analysis` (SARIF, lignes de
  commande CodeQL, scanners et API Web de SonarQube / SonarCloud, repris de Makeneko ;
  réponses enregistrées dans `fixtures/`), `bestiaire-coverage` (rapports de couverture
  Cobertura, OpenCover, LCOV et Istanbul, modèle commun par fichier et ligne avec les branches,
  fusion, couverture d'un diff, export Cobertura ; rapports réels dans `fixtures/`), `bestiaire-ai` (couche IA reprise de Gitsune, Loginu,
  Makeneko et Inkoi : fournisseurs, flux, outils, Copilot par sa CLI, politique du poste, masquage ;
  comparaison dans `docs/ai-comparaison.md`), `bestiaire-agents` (agents de code locaux pilotés par
  une application : Copilot CLI par ACP, Claude Code par son flux JSON, événements communs, autorisations
  remontées à l'application), `bestiaire-terminal` (pseudo-terminal ConPTY / pty par
  `portable-pty`, terminaux par identifiant, secret écrit à l'invite une fois l'écho coupé,
  interpréteurs du système, programme cherché dans le `PATH`). `bestiaire-slint` (kit d'interface Slint repris de Vigil natif : composants, thème `Theme` avec
  accent et dégradé réglables par application, icônes `Icons`, tracés des graphiques ; bibliothèque
  `@bestiaire/kit.slint` déclarée dans le `build.rs` de l'application ; pièges du rendu logiciel dans
  docs/KIT.md). Paquets TypeScript `packages/*` (`@bestiaire/*`,
  sources seulement, `packages/tsconfig.json`, `packages/vitest.config.ts`) :
  `@bestiaire/log-render` (rendu des logs),
  `@bestiaire/connectors` (types du contrat, clés et adresses, références GitHub, liens vers
  les tickets), `@bestiaire/analysis` (types de `bestiaire-analysis`, sévérités, suites
  CodeQL, regroupement des résultats), `@bestiaire/coverage` (types de `bestiaire-coverage`,
  état des lignes, totaux, fusion, tri), `@bestiaire/ai` (contrat de `bestiaire-ai`, catalogue des
  modèles, masquage, conversation), `@bestiaire/ef` (repris de Datanuki : modèle neutre du
  schéma `DbTable` / `DbColumn` / `DbRelation` / `DbRoutine` / `DbProvider`, EDMX d'EF 6, code
  EF Core ; `@xmldom/xmldom` en dépendance paire), `@bestiaire/diagram` (diagrammes
  entité-relation repris de Datanuki : disposition, alignement, SVG, écarts, tables d'un EDMX,
  pile annuler / rétablir ; le canevas sans store viendra ensuite), `@bestiaire/terminal` (xterm.js gardé hors de React,
  `<TerminalHost>`, couleurs `--terminal-*` du thème, copier-coller des terminaux usuels),
  `@bestiaire/seasons` (thème des fêtes repris de Datanuki, rendu dynamique : occasion du jour —
  Noël, Nouvel An, Pâques occidentale ou orthodoxe, saisons astronomiques, hémisphère sud —,
  ciel animé `<SeasonalSky>`, accessoire du logo `<SeasonalAccessory>`, couleurs `--season-*`). Un paquet en importe un
  autre par son nom (`paths` et `alias` des configurations de `packages/`). Dépendances des
  paquets en `peerDependencies`, installées par l'application (et en `devDependencies` ici pour
  les tests). Après un changement de `@bestiaire/ef`, le faire valider par EF lui-même :
  `tools/edmx-check` et `tools/efcore-check` (.NET 8, section `@bestiaire/ef` de docs/KIT.md). Motifs et niveaux écrits une fois en Rust ;
  `packages/log-render/src/builtin.json` en est la copie générée (`BESTIAIRE_BLESS=1 cargo test -p bestiaire-logparse`).
  Le site n'en dépend pas : son build et ses tests ne les lisent pas. Graphe de flammes :
  `bestiaire_logparse::flame` (Rust) et `flame.ts` / `<FlameGraph>` / `<CallTree>` de
  `@bestiaire/log-render` (même règle, couleurs `--flame-*`, `flame.css`).
- Bibliothèque .NET `dotnet/` (`Bestiaire.Diagnostics`, net8.0, ADR 0011 de Baku, reprise de
  `loginu-dotnet`) : sessions EventPipe, profilage CPU (`CpuProfiler`, `StackAggregator`),
  processus, compteurs, `.gcdump` (code MIT de `dotnet-gcdump` dans `GcDump/ThirdParty`, à ne
  pas réécrire) ; codes d'erreur, jamais de texte traduit ; TraceEvent sans ses binaires natifs
  (`ExcludeAssets`, vérifié par un test). Vérification : `dotnet test dotnet/Bestiaire.Diagnostics.sln`
  (job `dotnet` de `kit.yml`) ; supprimer `bin/` et `obj/` après usage si la place manque.
- Consommés par les applications en sous-module `vendor/bestiaire` (dépendances Cargo `path`,
  alias Vite / TypeScript `@bestiaire/*`, CI par `submodules: true` sans jeton : le dépôt est
  public). Règle :
  **corriger ici, puis monter le sous-module dans chaque application**.
- Tags `kit-vX.Y.Z`, jamais `v*` (publie le site).
- Vérifications : `cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace`
  (Linux : `libdbus-1-dev`, `libfontconfig-dev`), `npm run kit:typecheck && npm run kit:test` et
  `dotnet test dotnet/Bestiaire.Diagnostics.sln`. CI :
  `.github/workflows/kit.yml` (pour le moment : tags `kit-v*` et à la demande seulement, plus sur les PR ; Linux seulement).
- Dépôt public, l'auteur seul y contribue : tout vérifier en local, un seul push, jamais de
  commit vide. Rien de privé dans un fichier, un message de commit ni un journal Actions
  (secret, adresse interne, donnée personnelle) : les journaux sont publics et les variables
  Actions n'y sont pas masquées (une valeur sensible va dans un secret). Les actions des
  workflows sont épinglées par SHA (`@<sha> # vX.Y.Z`).
