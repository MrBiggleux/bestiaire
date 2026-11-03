# Kit : le code partagé de la suite

En plus du site, ce dépôt porte le code commun aux applications de la suite (Gitsune, Inkoi,
Loginu, Baku…), au lieu de copies « reprises de … : corriger ensemble ». Décision : ADR 0004 de
Baku (`MrBiggleux/baku`, `docs/adr/0004-shared-packages-in-bestiaire.md`) ; inventaire et ordre
de migration : `docs/shared-packages.md` du même dépôt.

## Arborescence

```text
Cargo.toml            espace de travail Cargo (membres : crates/*), profil de release
Cargo.lock            versions vérifiées par la CI du kit
rust-toolchain.toml   toolchain stable + rustfmt + clippy (comme Gitsune)
rustfmt.toml          max_width = 120 (comme Inkoi)
crates/
  bestiaire-secrets/  secrets au trousseau du système, cache mémoire, magasins de test
  bestiaire-net/      client HTTP : rustls, user agent, délais, SSRF, reprises, erreurs codées
  bestiaire-logparse/ moteur d'analyse des logs : formats, décodeur par octets, profils, ANSI
  bestiaire-connectors/ connecteurs : manifeste, registre, Jira, Confluence, GitHub, webhooks
  bestiaire-analysis/ analyses de code : SARIF, CLI CodeQL, scanners et API Web de SonarQube
packages/
  tsconfig.json       vérification des types des paquets (npm run kit:typecheck)
  vitest.config.ts    tests des paquets (npm run kit:test)
  log-render/         @bestiaire/log-render : syntaxe, couleurs ANSI, niveaux, <LogLines>
  connectors/         @bestiaire/connectors : types du contrat, clés et adresses, références
                      GitHub, liens
  analysis/           @bestiaire/analysis : types de bestiaire-analysis, sévérités, suites
                      CodeQL, regroupement des résultats
```

Le site reste à la racine et ne dépend ni de `crates/` ni de `packages/` : son build
(`tsc -b`, Vite) et ses tests (`npm test`) ne les lisent pas. ESLint et Prettier passent sur
tout le dépôt, paquets compris (mêmes règles).

## Crates Rust

Édition 2024, `rust-version` 1.85 (comme Gitsune), version commune
(`[workspace.package]`). Pas de Tauri, pas de texte traduit : les erreurs portent un code que
l'interface de chaque application traduit.

- **`bestiaire-secrets`** (repris d'Inkoi `d5ddf2a`) : `SecretStore`, `KeyringStore` (trousseau
  du système sous un nom de service, avec cache), `MemoryStore` et `UnavailableStore` pour les
  tests. Linux : Secret Service persistant (`linux-native-sync-persistent` + `crypto-rust`,
  comme Gitsune) ; la compilation exige `libdbus-1-dev`.
- **`bestiaire-net`** : `ClientConfig::new(AppIdentity::new("Gitsune", version))` →
  `HttpClient`. reqwest 0.13 avec rustls ; user agent `Nom/version` ; 30 s par requête, 10 s
  pour se connecter ; internet public seulement par défaut (adresses IP en clair, résolution
  DNS et redirections vérifiées, repris d'Inkoi `notylus-net`), levée explicite par
  `allow_local_network()` pour un serveur déclaré par l'utilisateur (Jira ou Confluence Data
  Center, GitHub Enterprise Server…) ; `send` reprend les requêtes idempotentes (3 tentatives,
  attente exponentielle, `Retry-After` respecté sur 429 / 503 jusqu'à 20 s), `send_retrying`
  pour un `POST` sans effet (lecture GraphQL), `send_unchecked` pour lire soi-même une réponse
  en erreur (mêmes reprises ; corps d'un 400 de Jira, statut d'un webhook),
  `send_unchecked_retrying` pour les deux à la fois (lecture GraphQL de GitHub, en-têtes de
  portées et de SSO lus par l'appelant). Erreurs `{ code, subject?, detail? }` :
  `invalidUrl`, `blocked`, `timeout`, `network`, `tokenRejected`, `forbidden`, `notFound`,
  `rateLimited`, `api` (sur le modèle de Gitsune, `check_status` / `net_error`).

- **`bestiaire-logparse`** (repris de Loginu `crates/loginu-core`, 0239938) : des octets aux
  évènements découpés en colonnes, sans fichier suivi ni état global (Loginu garde ses vues,
  ses flux réseau et sa barre de progression). `LineDecoder::new(&config)` puis `push(&octets)`
  / `flush()` (évènements terminés, pour la sortie d'un processus) ou `feed` / `entries`
  (fichier suivi, dernière ligne incomplète provisoire) ; UTF-8, Windows-1252 et UTF-16 (BOM).
  `.with_ansi(true)` retire les séquences ANSI avant l'analyse et garde les couleurs de chaque
  évènement (`Entry::ansi`, SGR 16 / 256 / 24 bits, gras, atténué, italique, souligné ;
  `ansi::utf16_spans` pour l'interface). Formats : regex ligne à ligne (multi-lignes, colonnes
  personnalisées, groupes `nom__2` qui remplissent la colonne `nom`), log4j XML, W3C, JSON
  (CLEF, pino et winston avec leur objet d'erreur, GELF, Docker, console JSON de .NET dont
  `State` et les portées `Scopes` deviennent des propriétés : `TraceId`, `RequestId`…),
  syslog RFC 5424, logfmt, CRI, export du journal systemd, profils CPU, HAR. Consoles de
  .NET : `aspnetcore` (simple), `aspnetcore-systemd` (priorité `<6>` en tête, noms de niveau
  `<0>` à `<7>`), `serilog-console` (`[HH:mm:ss INF]`). `detect_format_bytes` (début des données) et `detect_format` (fichier) ;
  `level` (TRACE à FATAL), `time`, `query` (recherche et filtres évalués évènement par
  évènement, `FieldAccess` implémenté par `Entry`). Profils : `builtin_profiles()` (journaux,
  ceux de Loginu) et `build_profiles()` (`dotnet-build` : MSBuild / `dotnet build`, journal
  en terminal de .NET 8 compris ; `tsc` ; `npm` : npm et Angular CLI, `ng build` et
  `ng serve`) : une ligne par évènement, colonnes `file`, `line`, `column`, `level`, `code`,
  `message`, `project`… Choisis selon la tâche (ils se ressemblent trop pour être détectés).
  Erreurs codées `{ code, subject?, detail? }` (mêmes codes que Loginu). Exemples fictifs dans
  `fixtures/` (jamais de vrais logs).

  Une seule source pour les motifs et la table des niveaux : le Rust. Leur copie pour les
  interfaces, `packages/log-render/src/builtin.json`, est régénérée par
  `BESTIAIRE_BLESS=1 cargo test -p bestiaire-logparse` (un test vérifie qu'elle est à jour ;
  hors Prettier).

- **`bestiaire-connectors`** (repris d'Inkoi `crates/notylus-connectors` d5ddf2a, et de Gitsune,
  branche `claude/jolly-turing-klsrc2` 2bfee43 `src-tauri/src/jira.rs`) : trait `Connector`
  (manifeste, actions décrites en JSON Schema, réglages `config` / `configure` aux secrets
  masqués, `Host`, `take_updates`), `ConnectorRegistry` (connecteurs activés par
  l'utilisateur ; `with_builtins(&ClientConfig)` : webhook, Jira, Confluence, GitHub),
  erreurs codées `{ code, subject?, detail? }` (`noSite`, `issueNotFound`, `accountRequired`… et les codes
  réseau de `bestiaire-net`). Un client `bestiaire-net` par connecteur, construit avec
  l'identité de l'application (user agent), reprises sur 429 / 503 selon `Retry-After`.
  - `atlassian` : site, identifiants (`none`, `basic`, `bearer`) et hébergement communs à Jira
    et Confluence. L'hébergement (`cloud` ou `server`) est **choisi par l'utilisateur** et
    enregistré dans le site, jamais deviné d'après l'hôte ; adresse normalisée. Internet public
    seulement, sauf un site déclaré `localNetwork: true` (Data Center interne).
  - `jira` : tickets par clé ou adresse, lots `key in (…)` (100 clés, clés inconnues retirées
    puis requête relancée une fois), recherche (`/rest/api/3/search/jql` + `nextPageToken`
    sur Cloud, `/rest/api/2/search` + `startAt` en auto-hébergé), filtres, tableaux Agile,
    mentions, « mes tickets ouverts » (`my_issues`), catégorie de statut pour la couleur.
    Détail et écritures (API v3 en ADF sur Cloud, v2 en balisage wiki en auto-hébergé,
    convertis par `markup`) :
    - `issue_detail` → `JiraIssueDetail` (`issue`, `description` entière en Markdown,
      `comments` : `CommentPage`, `transitions`) en deux requêtes parallèles (ticket avec
      `expand=transitions,transitions.fields`, commentaires) ; `comments` → une page de
      `JiraComment` (`startAt`, `limit` ≤ 100, `newestFirst`, `nextStartAt` pour la suite) ;
    - `transitions` → `JiraTransition` (statut d'arrivée, `hasScreen`, `requiredFields` :
      champs obligatoires sans valeur par défaut, signalés, jamais remplis ; celles que Cloud
      marque indisponibles sont retirées) ; `transition` (`POST`, jamais répété) : un refus est
      expliqué par une relecture des transitions, `invalidInput` de sujet `transitionId`
      (plus possible ; détail : son identifiant) ou `fields` (détail : les champs) ;
    - `comment` : Markdown → ADF (Cloud) ou balisage wiki (auto-hébergé), rend le
      `JiraComment` enregistré ;
    - `assignable_users` → `JiraUser` (`accountId` sur Cloud, identifiant de connexion en
      auto-hébergé ; comptes désactivés retirés) ; `assign` (`PUT`, `accountId: null` retire
      l'assignation, un `accountId` absent est refusé) ;
    - écritures : `accountRequired` en lecture anonyme, `X-Atlassian-Token: no-check`.
  - `confluence` : pages favorites et suivies par CQL, pages par identifiant ou adresse,
    modifications (`changes`), suivre / ne plus suivre ; manifeste `credentials_from: "jira"`.
    `search` : texte du titre ou du corps (`title ~ … or text ~ …`, par pertinence ; récents
    si vide), d'un espace (`space`), une requête CQL par page (`limit` ≤ 100), `next` à
    rendre en `after` pour la suite (`cursor` sur Cloud, `start` en auto-hébergé),
    `excerpt` des résultats de Cloud → `PageSearch`. `page_body` → `PageBody` (titre,
    adresse, version, clé d'espace, `markdown`), lecture seule : API v2 sur Cloud (`pages`,
    puis `blogposts`), `/rest/api/content/{id}?expand=body.storage,version,space` en
    auto-hébergé.
  - `webhook` : `post` (JSON libre vers l'internet public, statut rendu tel quel, jamais
    répété) et `send` (`WebhookService` : `teams`, `slack`, `discord`, `google-chat`,
    `mattermost`, `generic` ; `WebhookMessage` : niveau, titre, texte, détails `Fact`, lien,
    `source` et `context` de la charge générique) ; mises en forme reprises de Makeneko
    (`actions/notify.rs` : carte adaptative pour un webhook Workflows de Teams, pièces jointes
    colorées Slack / Mattermost, embed Discord, carte Google Chat, longueurs maximales) et de
    Baku (`content` Discord, charge générique enrichie) : `webhook::payload`,
    `parse_facts`, `retired_teams_connector` (connecteur Office 365 refusé :
    `invalidUrl`, détail `office365-connector`). Aucun texte : le libellé d'un lien sans
    texte est son hôte.
  - `markup` : conversions sans réseau, par un arbre commun rendu en Markdown (GFM :
    tableaux, cases à cocher, alertes `> [!NOTE]`) : `adf_to_markdown` / `adf_plain_text` /
    `markdown_to_adf` (Jira Cloud), `wiki_to_markdown` / `markdown_to_wiki` (Jira
    auto-hébergé : titres, listes imbriquées, tableaux, `{code}`, `{noformat}`, `{quote}`,
    `{panel}`, liens, mentions `[~nom]`), `storage_to_markdown` (Confluence, lecteur XHTML
    tolérant : entités HTML, CDATA, balises mal fermées ; macros de code avec leur langage,
    `info` / `tip` / `note` / `warning` / `panel` et panneaux ADF en alertes, tableaux,
    tâches, liens vers les pages, pièces jointes et espaces, `status`, `jira`, `expand`,
    conteneurs de mise en page ; toute autre macro devient le repère opaque `` `{nom}` ``).
    Le Markdown saisi est lu par `pulldown-cmark` (MIT, sans ses fonctions par défaut) ; un
    retour à la ligne simple y est gardé (commentaire tapé dans une zone de texte).
  - Aucun code d'erreur ajouté pour ces fonctions : Gitsune et Inkoi convertissent
    `ErrorCode` par un `match` exhaustif, qu'un nouveau code casserait ; les cas propres
    passent par un code existant et son sujet ou son détail.
  - `credentials` : secrets des réglages au trousseau (`connector:<id>:<chemin>`, chemin par
    identifiant d'élément) et `borrow_tokens` (jeton d'un site du connecteur
    `credentials_from`, seulement vers le même hôte).
  - `github` (repris de Gitsune ae9906a : `accounts.rs` et, dans `src-tauri/src/providers/`,
    `mod.rs`, `github.rs`, `github_issues.rs`, `github_review.rs`, `github_org.rs`,
    `my_prs.rs` ; découplé de `gitsune_core`) :
    - deux usages : `GitHubApi` (fonctions typées, compte passé à chaque appel :
      `GitHubAccount::with_token(hôte, jeton)`, pour Gitsune) ou `GitHubConnector` (comptes
      dans ses réglages, actions JSON, pour Baku et Inkoi) ;
    - comptes : `github.com` (API `api.github.com`) ou GitHub Enterprise Server
      (`<hôte>/api/v3`, `<hôte>/api/graphql`), réseau local sur déclaration
      (`localNetwork`) ; jeton personnel (`pat`) ou OAuth (`oauth`), lecture anonyme ;
    - connexion par code (OAuth device flow, `device`) : `login_start` → code et page à
      afficher, `login_wait` → interroge GitHub au rythme demandé (`slow_down` allonge
      l'intervalle ; `deviceCodeExpired`, `authorizationDenied`, `deviceFlowDisabled`,
      `cancelled` par `login_cancel`), vérifie le compte et l'enregistre (`take_updates`).
      Aucun secret client : l'identifiant client est celui de l'application
      (`with_oauth_client_id`), ou celui du compte GHES (`oauthClientId`) ;
    - droits (`scopes`) : portées manquantes (`X-OAuth-Scopes`, portées qui en incluent
      d'autres), nature du jeton (classique, granularité fine, OAuth), refus diagnostiqués :
      `missingScope` (404 / 403 avec `X-Accepted-OAuth-Scopes`, erreurs GraphQL
      `INSUFFICIENT_SCOPES`), `ssoRequired` (`X-GitHub-SSO`), `rateLimited` (429, 403 de
      limite secondaire repris selon `Retry-After`, limite primaire épuisée avec `reset`) ;
      dernière limite vue (`last_rate_limit`) et `rate_limits` ;
    - pagination : en-tête `Link` (pages lues par vagues parallèles quand `rel="last"` est
      connu, sinon liens `next` suivis, jamais vers un autre hôte), curseurs GraphQL ;
      GraphQL : lectures reprises, mutations jamais, données partielles par alias ;
    - fonctions : dépôts ; issues (recherche, détail avec PR liées et projets, titres de
      plusieurs numéros en une requête à alias, création, modification, commentaire) ; PR
      (liste avec revues et vérifications en une requête, PR ouvertes de plusieurs dépôts
      par lots à alias, « mes PR », PR d'un commit) ; revue (détail GraphQL + fichiers REST en
      parallèle, état « vu », revue d'un bloc, `ownPullRequest`, réponse et résolution d'un
      fil) ; Actions (exécutions filtrées, jobs, journal texte d'un job, fin gardée au-delà
      de 32 Mo) ; Projects v2 (projets, tableau, déplacement, ajout, création) ; références
      (`#42`, `owner/repo#42`, adresses d'issue, de PR, de commit, de job : `resolve`) ;
      GitHub Advanced Security (repris de Makeneko `actions/ghas.rs`) : alertes code scanning
      typées (`code_scanning_alerts`, `code_scanning_alert` avec l'aide de la règle,
      `code_scanning_instances`, `update_code_scanning_alert` : écarter avec une raison ou
      rouvrir), résumés des alertes code scanning, secret scanning et Dependabot à sévérité
      normalisée (`security_alerts`, `SecurityAlert::from_api`, jamais la valeur d'un
      secret), envoi d'un SARIF (`upload_sarif` : gzip puis base64, `encode_sarif`) et suivi
      de son traitement (`sarif_status`). Listes d'alertes par pages numérotées (`state`,
      `per_page`, `page`, puis `ref`, `tool_name`, `severity`), 50 pages au plus ; une fonction
      désactivée répond `notFound` (sujet : le dépôt) ;
    - adresse d'API saisie telle quelle (`GitHubAccount::from_api_url`) : `api.github.com`
      donne github.com, `https://<hôte>/api/v3` un GHES, toute autre adresse est gardée comme
      racine de l'API (`apiRoot`).
  - Essai sur un vrai site : `cargo run -p bestiaire-connectors --example jira -- <site> <clé>` ;
    sur un vrai compte GitHub (en-tête de `examples/github.rs`) :
    `GITHUB_TOKEN=… cargo run -p bestiaire-connectors --example github -- <dépôt> [n | runs]`,
    connexion par code : `GITHUB_CLIENT_ID=… cargo run … --example github -- login`.

- **`bestiaire-analysis`** (repris de Makeneko `crates/makeneko-core/src/actions/quality.rs`,
  08ae795 : `sarif_alerts`, `default_suite`, `sonar_arguments`, arguments de l'action CodeQL) :
  analyses de code sans outil fourni ni téléchargé (l'application pilote la CLI CodeQL et les
  scanners installés et licenciés par l'utilisateur, le serveur SonarQube passe par son API
  Web). Erreurs codées `{ code, subject?, detail? }` (`invalidSarif`, `unexpectedOutput`,
  `projectNotFound`, `issueNotFound`, `taskTimeout`, `unexpectedResponse` et les codes réseau
  de `bestiaire-net` ; `ErrorCode::ALL`) ; `Severity` commune (`note` à `critical` :
  `parse` pour GitHub et SARIF, `from_score` pour `security-severity` avec les seuils de
  GitHub, `from_sonar`).
  - `sarif` : modèle SARIF 2.1.0 (outil et extensions, règles avec aide texte et Markdown,
    niveau par défaut, `security-severity`, `precision`, tags ; résultats, emplacements et
    emplacements liés, `codeFlows` / `threadFlows`, `partialFingerprints`, `suppressions`,
    `automationDetails`, `invocations`), lecture tolérante (`SarifLog::parse` : un champ du
    mauvais type prend sa valeur par défaut, un résultat illisible est ignoré ; seule
    l'absence de `runs` est une erreur), `count_results` (comme Makeneko) et vue à plat
    `SarifLog::report()` → `SarifReport` : règles citées dédoublonnées (`Rule`), résultats
    (`Finding` : niveau et sévérité résolus, message en texte brut, chemin décodé, étapes des
    chemins de données, empreinte, suppression, clé stable `key`), `counts()`. Règles
    retrouvées par `rule.toolComponent.index` (packs de CodeQL), `ruleIndex` ou identifiant.
  - `codeql` : `DatabaseCreate` (`--language`, `--build-mode none|autobuild|manual`,
    `--source-root`, `--overwrite`, `--command`, `--threads`, `--ram`) et `DatabaseAnalyze`
    (suites, packs ou fichiers, `--format=sarif-latest`, `--output`, `--sarif-category`,
    `--download`) → `args()` ; `Suite` (`code-scanning`, `security-extended`,
    `security-and-quality`), `suite_reference`, `default_suite`, `pack_language` (alias
    `javascript-typescript`, `c#`…) ; `resolve_languages_args` / `parse_languages`,
    `version_args` / `parse_version` (`CodeqlVersion::at_least`) ; recherche de la CLI
    (`candidates` / `locate` : réglage, `codeql` du `PATH`, `gh codeql`, `CodeqlCli::args`).
    Rien n'est lancé : l'application exécute les arguments avec son moteur de processus.
  - `sonar` : `scanner_arguments(Scanner::Dotnet | Cli, &ScannerSettings)` et
    `end_arguments` (mêmes arguments que Makeneko), `parse_properties` ; fichiers de
    réglages : `read_properties` (`sonar-project.properties`, format Java), `read_analysis_xml`
    (`SonarQube.Analysis.xml`), `ProjectBinding`, `ReportTask` (`report-task.txt`,
    `REPORT_TASK_FILES`) ; client `SonarClient::new(ClientConfig)` sur un `SonarServer`
    (SonarQube ou SonarCloud et son organisation, jeton `bearer` ou `basic` pour SonarQube 9.9,
    jamais sérialisé, `localNetwork`) et une `Target` (branche ou PR) : `issues`
    (`api/issues/search`, `IssueQuery`), `hotspots`, `quality_gate` / `analysis_gate`,
    `task` / `wait_task` (`api/ce/task`), `transition` (`api/issues/do_transition`),
    `assign`, `review_hotspot`, `rule` / `rules` (`api/rules/show`, en cache), `version`,
    `validate`. Listes par pages de 500, total lu sur la première page, les suivantes par
    vagues parallèles, 10 000 au plus ; champs anciens et nouveaux lus (`severity` et
    `impacts`, `status` et `issueStatus`).
  - Exemples : SARIF au format de CodeQL 2.19 (C#, JavaScript / TypeScript) et fichier
    malmené dans `fixtures/sarif/`, réponses de SonarQube 10.x et 9.9 dans `fixtures/sonar/`
    (fictives, jamais de vrais résultats d'analyse : chemins et secrets d'un projet).

Vérifications (Linux : `sudo apt-get install libdbus-1-dev pkg-config`) :

```sh
cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace
```

Les tests réseau tournent contre un faux serveur HTTP local (`TcpListener`, comme les
connecteurs d'Inkoi) : aucun accès à internet. Réponses de Jira (Cloud, API v3 ; Data Center,
API v2) et de Confluence (Cloud, API v2 et recherche ; Data Center) enregistrées dans
`crates/bestiaire-connectors/fixtures/` (données fictives, `{base}` remplacé par l'adresse du
faux serveur ; hors Prettier).

## Paquets TypeScript

Un paquet par dossier, `packages/<nom>/`, sources seulement (aucune étape de build) :

```text
packages/connectors/
  package.json        { "name": "@bestiaire/connectors", "private": true, "type": "module",
                        "exports": "./src/index.ts", "peerDependencies": { … } }
  src/index.ts        point d'entrée
  src/*.test.ts       tests (Vitest)
```

- Dépendances en `peerDependencies` seulement (React…) : c'est l'application qui les installe.
  Ne jamais lancer `npm install` dans `vendor/bestiaire` (deux React dans le même bundle).
- Pas de couleur en dur (variables CSS des thèmes de l'application), pas de texte en dur
  (textes passés en props ou clés de traduction), aucune dépendance vers une application.
- Le code doit passer les réglages TypeScript les plus stricts de la suite : l'application
  vérifie les fichiers qu'elle importe avec ses propres options.

### `@bestiaire/connectors`

Sans dépendance. Types du contrat de `bestiaire-connectors` (manifeste, `ConnectorErrorCode`
et `CONNECTOR_ERROR_CODES` pour vérifier que l'application traduit chaque code, sites, tickets,
pages ; détail et écritures Jira : `JiraIssueDetail`, `JiraComment`, `JiraCommentPage`,
`JiraTransition`, `JiraTransitionField`, `JiraUser` ; Confluence : `ConfluencePageSearch`,
`ConfluencePageBody` ; webhooks : `WebhookService`, `WebhookLevel`, `WebhookMessage`) et
fonctions pures : `parseJiraKey`, `jiraKeyFromUrl`, `findJiraKeys`, `findJiraKeyRanges`
(clés et positions UTF-16 dans un texte), `branchJiraKey` (clé du ticket d'un nom de branche :
`feature/SHOP-142-titre` → `SHOP-142`), `compactIssue`, `MY_ISSUES_JQL` (repris d'Inkoi
`src/lib/jira.ts`) ; `confluencePageFromUrl`,
`isConfluenceShortLink`, `parseConfluenceId` (Inkoi `src/lib/confluence.ts`) ;
`normalizeBaseUrl`, `urlBelongsTo`, `suggestDeployment` (proposition d'un formulaire, jamais
une décision), `looksLocal` ; liens vers les tickets dans un texte, repris de Gitsune
`src/lib/links.ts` (ae9906a) : `hostedRules` (`#42`, `GH-3`, `AB#45`, `!7`), `trackerRules`,
`linkify`, `trackerMatches`, `TRACKER_PRESETS`. GitHub : types du contrat du module `github`
(comptes, PR, revue, Actions, projets ; dates en secondes Unix) et références, même lecture
que `github::refs` : `parseGitHubReference` (`#42`, `GH-42`, `owner/repo#42`,
`owner/repo@sha`), `gitHubReferenceFromUrl` (issue, PR, commit, exécution et job Actions,
hôtes des comptes), `findGitHubReferences`, `formatGitHubReference`, `gitHubReferenceUrl`,
`parseRepoRef`, `isCommitSha`, `parseGitRemote` (hôte, propriétaire et nom d'une adresse
distante Git : https, ssh, scp `git@hôte:o/r.git`, GitHub Enterprise ; `GitRemote`). GitHub Advanced Security : `SecurityAlert`,
`CodeScanningAlert`, `AlertInstance`, `AlertQuery`, `AlertUpdate`, `SarifReceipt`,
`SarifStatus`.

### `@bestiaire/analysis`

Sans dépendance. Types du contrat de `bestiaire-analysis` (`AnalysisErrorCode` et
`ANALYSIS_ERROR_CODES`, `SarifReport` / `Finding` / `SarifRule`, CodeQL, `SonarIssue`,
`Hotspot`, `QualityGate`, `CeTask`, `RuleDetail`…) et fonctions pures, mêmes lectures que le
Rust : `parseSeverity`, `severityFromScore`, `sonarSeverity`, `severityRank`,
`compareSeverity`, `SEVERITIES` ; `packLanguage`, `suiteReference`, `CODEQL_SUITES` ;
`groupFindings` (par règle, sévérité ou fichier, les plus graves d'abord), `compareFindings`,
`countBySeverity`.

### `@bestiaire/log-render`

Repris de Loginu (`src/lib/syntax.ts`, `spans.ts`, `text.ts`, niveaux de `rules.ts`,
`SyntaxText.tsx`, 0239938) ; dépendances `react` et `@tanstack/react-virtual` (pairs).

- Fonctions pures : `highlightSyntax` / `syntaxSegments` (JSON, piles d'appels, niveaux…),
  `findLocations` (`fichier:ligne[:colonne]`, `fichier(ligne,colonne)`, `:line N` de .NET,
  `File "x.py", line N`), `ansiToSpans` / `stripAnsi` (même lecture que le moteur),
  `normalizeLevel` / `levelTone`, `splitHighlights`, `formatBytes` / `formatDuration` /
  `formatOffset` (unités traduites et langue passées par l'application), durées des spans ;
  `BUILTIN_PROFILES`, `BUILD_PROFILES`, `LEVEL_NAMES` (copie du moteur).
- Composants sans état : `<SyntaxText text ranges enabled onPathClick>` (classes `syn-*`,
  `<mark>` pour les résultats ; sans `onPathClick`, rendu identique à celui de Loginu) et
  `<LogLines rows onPathClick rowHeight syntax follow label>` (lignes virtualisées, couleurs
  ANSI ou syntaxe, teinte par niveau, emplacements activables à la souris et au clavier).
- `log-render.css`, à importer par l'application (chemin du sous-module) : tout est sous
  `.bl-log`, uniquement des variables du thème (`--text`, `--text-muted`, `--error`, `--warn`,
  `--info`, `--debug`, `--syn-*` facultatives, `--ansi-black` … `--ansi-bright-white`).

Vérifications :

```sh
npx prettier --check packages && npx eslint packages && npm run kit:typecheck && npm run kit:test
```

## Utiliser le kit dans une application

### Sous-module

```sh
git submodule add https://github.com/MrBiggleux/bestiaire.git vendor/bestiaire
git -C vendor/bestiaire checkout kit-v0.1.0   # ou un commit précis
git add .gitmodules vendor/bestiaire
git commit -m "build(kit): sous-module vendor/bestiaire (kit-v0.1.0)"
```

Après un clone : `git submodule update --init` (ou `git clone --recurse-submodules`).

### Rust

Le sous-module a son propre espace de travail Cargo : l'exclure de celui de l'application,
sinon Cargo refuse (« member of the wrong workspace ») ou n'hérite pas des champs
`workspace = true`.

```toml
# Cargo.toml de l'application
[workspace]
members = ["crates/*", "src-tauri"]
exclude = ["vendor"]

[workspace.dependencies]
bestiaire-net = { path = "vendor/bestiaire/crates/bestiaire-net" }
bestiaire-secrets = { path = "vendor/bestiaire/crates/bestiaire-secrets" }
```

```toml
# src-tauri/Cargo.toml
[dependencies]
bestiaire-net.workspace = true
bestiaire-secrets.workspace = true
```

`cargo fmt --all --check` de l'application vérifie aussi ces crates, avec le `rustfmt.toml` du
kit : ne les reformater qu'ici. `cargo clippy --workspace` ne les analyse pas (ils ne sont pas
membres) : c'est le rôle de la CI du kit.

### TypeScript (Vite, Vitest)

```ts
// vite.config.ts de l'application
import { fileURLToPath } from 'node:url';

const kit = fileURLToPath(new URL('./vendor/bestiaire/packages', import.meta.url));

export default defineConfig({
  resolve: {
    alias: [{ find: /^@bestiaire\/([^/]+)$/, replacement: `${kit}/$1/src/index.ts` }],
    // Une seule copie de React, celle de l'application.
    dedupe: ['react', 'react-dom'],
  },
  // …
});
```

```jsonc
// tsconfig.app.json de l'application
{
  "compilerOptions": {
    "paths": { "@bestiaire/*": ["./vendor/bestiaire/packages/*/src/index.ts"] },
  },
}
```

ESLint, Prettier et les tests de l'application ignorent `vendor/` (le sous-module contient
aussi le site) : ajouter `vendor` aux `ignores` d'ESLint et à `.prettierignore`.

### CI

Les dépôts sont privés : la CI de l'application lit le sous-module avec un jeton à grain fin
limité au dépôt `bestiaire`, permission **Contents : Read-only**, enregistré dans l'application
sous le nom `BESTIAIRE_TOKEN`.

```yaml
- uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
  with:
    submodules: true
    token: ${{ secrets.BESTIAIRE_TOKEN }}
```

Ajouter `vendor/**` (ou `.gitmodules` et `vendor/bestiaire`) aux filtres de chemins des jobs
Rust et interface : une montée du sous-module doit relancer les vérifications.

## Versions

- Tags du kit : `kit-vX.Y.Z` (`git tag kit-v0.2.0 && git push origin kit-v0.2.0`). **Jamais
  `v*`** : ce préfixe publie le site (`publication.yml`).
- La version de `[workspace.package]` (`Cargo.toml`) suit le tag.
- Changement incompatible : version mineure tant qu'on est en 0.x, noté dans le message du tag.

## Règle : corriger ici, puis monter le sous-module

Un défaut dans le code partagé se corrige **dans ce dépôt** (une PR, CI `kit`), jamais dans
`vendor/bestiaire` d'une application. Ensuite, dans chaque application qui l'utilise :

```sh
git -C vendor/bestiaire fetch --tags
git -C vendor/bestiaire checkout kit-v0.2.0
git add vendor/bestiaire
git commit -m "build(kit): kit-v0.2.0"
```

Pour essayer une correction avant sa publication, travailler sur une branche du kit dans le
sous-module, puis ouvrir la PR ici ; l'application ne pointe que sur des commits de `main`.

## CI du kit

`.github/workflows/kit.yml`, Linux seulement : sur une PR prête pour revue (les brouillons sont
ignorés) ou à la demande, et seulement si les fichiers concernés ont changé :

- **Crates Rust** (`crates/**`, `Cargo.*`, `rust-toolchain.toml`, `rustfmt.toml`) : fmt,
  clippy `-D warnings`, tests ;
- **Paquets TypeScript** (`packages/**`, `package*.json`, ESLint, Prettier) : format, lint,
  types, tests.

Windows et macOS sont vérifiés par la CI des applications, qui compilent le kit avec le
sous-module.
