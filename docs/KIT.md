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
  bestiaire-logingest/ réception des logs : fichiers et flux suivis, dossiers, flux en mémoire,
                      écoute HTTP (Seq), UDP log4j, syslog, OTLP
  bestiaire-connectors/ connecteurs : manifeste, registre, Jira, Confluence, GitHub, webhooks
  bestiaire-analysis/ analyses de code : SARIF, CLI CodeQL, scanners et API Web de SonarQube
  bestiaire-coverage/ couverture de code : Cobertura, OpenCover, LCOV, Istanbul, fusion, diff
  bestiaire-ai/       couche IA : fournisseurs et modèles, flux SSE, outils, Copilot CLI, masquage
  bestiaire-agents/   agents de code locaux : Copilot CLI (ACP), Claude Code (flux JSON),
                      événements communs, autorisations
  bestiaire-slint/    kit Slint : composants, thème, icônes (.slint) et tracés des graphiques
  bestiaire-terminal/ terminaux : pseudo-terminal (ConPTY, pty), sessions, redimensionnement,
                      réponse à une invite, interpréteurs du système
packages/
  tsconfig.json       vérification des types des paquets (npm run kit:typecheck)
  vitest.config.ts    tests des paquets (npm run kit:test)
  log-render/         @bestiaire/log-render : syntaxe, couleurs ANSI, niveaux, <LogLines>
  connectors/         @bestiaire/connectors : types du contrat, clés et adresses, références
                      GitHub, liens
  analysis/           @bestiaire/analysis : types de bestiaire-analysis, sévérités, suites
                      CodeQL, regroupement des résultats
  coverage/           @bestiaire/coverage : types de bestiaire-coverage, état des lignes,
                      totaux, fusion, tri
  ai/                 @bestiaire/ai : types de bestiaire-ai, catalogue des modèles, masquage,
                      lecture des réponses, conversation ; types de bestiaire-agents et fil
                      de discussion d'un agent (`threadItems`)
  ef/                 @bestiaire/ef : modèle neutre du schéma, EDMX d'EF 6, code EF Core
  diagram/            @bestiaire/diagram : diagrammes entité-relation (disposition,
                      alignement, SVG, écarts, tables d'un EDMX, annuler / rétablir)
  terminal/           @bestiaire/terminal : émulateur xterm.js hors de React, couleurs du
                      thème, copier-coller, <TerminalHost>
  seasons/            @bestiaire/seasons : saisons et fêtes (Noël, Nouvel An, Pâques, saisons
                      astronomiques), ciel animé, accessoires du logo, surprises
dotnet/
  Bestiaire.Diagnostics.sln
  src/Bestiaire.Diagnostics/  .NET 8 : sessions EventPipe, profilage CPU, compteurs, processus,
                      .gcdump (repris de loginu-dotnet ; code de dotnet-gcdump dans GcDump/ThirdParty)
  tests/              tests xUnit (le processus de test se profile lui-même)
tools/
  edmx-check/         .NET 8 : EDMX de @bestiaire/ef validés par Entity Framework 6
  efcore-check/       .NET 8 : code de @bestiaire/ef compilé et exécuté par EF Core 8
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

  **Adresse refusée (`blocked`).** Le refus dit ce qui a été obtenu, sans affaiblir la
  protection : sujet = l'hôte refusé (nom demandé, ou adresse IP écrite en clair ; un
  connecteur peut le remplacer par le nom du site), détail = chaque adresse refusée suivie
  d'une espace et du code de sa catégorie, séparées par `; ` :

  ```text
  198.18.0.12 benchmark; 10.1.2.3 private
  ```

  Même forme pour une adresse IP en clair refusée par `ssrf::check_url` (`127.0.0.1 loopback`),
  une redirection et un nom dont la résolution ne rend que des adresses non publiques
  (`ssrf::keep_public`, chaque adresse une seule fois, dans l'ordre de la résolution). Une
  résolution sans aucune adresse garde la chaîne des causes en détail. Les codes de catégorie
  (`ssrf::AddressCategory::code`, stables, en kebab-case) sont à traduire par l'application :

  | Code           | Plages                                       | Cas fréquent                                 |
  | -------------- | -------------------------------------------- | -------------------------------------------- |
  | `loopback`     | `127.0.0.0/8`, `::1`                         | l'ordinateur lui-même (`localhost`)          |
  | `private`      | `10/8`, `172.16/12`, `192.168/16` (RFC 1918) | serveur du réseau local                      |
  | `link-local`   | `169.254.0.0/16`, `fe80::/10`                | métadonnées d'un hébergeur cloud             |
  | `shared`       | `100.64.0.0/10` (CGNAT, RFC 6598)            | VPN ou proxy d'entreprise (Tailscale…)       |
  | `benchmark`    | `198.18.0.0/15` (RFC 2544)                   | « faux DNS » d'un proxy (Zscaler, Netskope…) |
  | `unique-local` | `fc00::/7`                                   | réseau local IPv6                            |
  | `reserved`     | nulle, diffusion, documentation, `240/4`…    | adresse non routable                         |

  Côté interface, `parseBlockedAddresses` de `@bestiaire/connectors` lit ce détail ; pour toutes
  ces catégories, l'application peut proposer l'option « réseau local » du site
  (`localNetwork` d'un site, `allow_local_network()` d'un client), seule levée de la
  protection, toujours choisie par l'utilisateur.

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
  `ng serve` ; `gcc` : gcc / g++ tels que les lance arduino-cli, make ou CMake, avec la fin de
  compilation et les erreurs de téléversement d'arduino-cli) : une ligne par évènement, colonnes `file`, `line`, `column`, `level`, `code`,
  `message`, `project`… Choisis selon la tâche (ils se ressemblent trop pour être détectés).
  Erreurs codées `{ code, subject?, detail? }` (mêmes codes que Loginu). Exemples fictifs dans
  `fixtures/` (jamais de vrais logs).

  **Graphe de flammes** (`flame`, repris de Loginu `crates/loginu-core/src/flame.rs`, 5b783b6) :
  `from_samples(&[SampleInput { frames, weight, count }])` (piles échantillonnées, de la racine
  à la feuille ; `split_stack("main;Load;Query")`) et `from_spans(&[SpanInput])` (spans des
  traces cumulés par chemin d'appel, statistiques par endpoint `EndpointStats` avec les
  requêtes les plus lentes `SpanRef`, `MAX_ENDPOINTS`) → `FlameNode { name, service,
operation, total, self_time, count, errors, p50, p95, children }` (camelCase en JSON) :
  enfants triés par temps total, `MAX_CHILDREN` (60) au plus par nœud, petits nœuds réunis sous
  `OTHERS` (« … », moins de `MIN_SHARE` du total), profondeur bornée (`MAX_DEPTH`). `FlameProfile`
  et `FlameMode` portent le profil complet d'une vue (Loginu). Ici plutôt qu'un crate
  `bestiaire-flame` : mêmes consommateurs (Loginu, Baku), il lit les colonnes `frames` /
  `weight` / `samples` que produisent `cpu_profile` et `Bestiaire.Diagnostics`, et ses
  dépendances y sont déjà (rayon, serde ; seul `rustc-hash` s'ajoute). Copie TypeScript (démo,
  mise en page) : `flame.ts` de `@bestiaire/log-render`, même règle (modifier les deux ensemble).

  Une seule source pour les motifs et la table des niveaux : le Rust. Leur copie pour les
  interfaces, `packages/log-render/src/builtin.json`, est régénérée par
  `BESTIAIRE_BLESS=1 cargo test -p bestiaire-logparse` (un test vérifie qu'elle est à jour ;
  hors Prettier).

- **`bestiaire-logingest`** (repris de Loginu 6e6cf01 : `crates/loginu-ingest`,
  `loginu-core/src/stream.rs`, `folder.rs`, `source.rs` et la détection d'un flux de
  `detect.rs`) : ce qui amène les octets jusqu'au décodeur. Crate à part plutôt que des modules
  de `bestiaire-logparse`, qui reste sans état global, sans fichier suivi et sans réseau :
  la réception tient un registre global des flux et tire axum et tokio.
  - `Source<P: ReadProgress = NoProgress>` : un fichier ou un flux (`stream://nom`) lu de
    façon incrémentale (`poll` → `SourceChange { first_changed, old_len, reset,
columns_changed }`), dernière ligne provisoire, troncature et rotation relues depuis le
    début, profils CPU et HAR relus en entier. `ReadProgress` (fonctions sans `self` :
    `cancelled`, `advance`) branche la barre de progression de l'application (Loginu) ;
    `detect_format(chemin, candidats)` lit le début d'un fichier ou d'un flux.
  - `folder` : `NamePattern` (`*.log;app-??.txt`, sans casse), `scan` (les 200 plus récents,
    sous-dossiers jusqu'à 8 niveaux), `matching_files` (tous).
  - `stream` : registre global des flux reçus (`append`, `list`, `remove`, `read(nom,
génération, position)`), chacun borné (`set_max_bytes`, 32 Mio par défaut : la première
    moitié oubliée à une frontière d'évènement, génération incrémentée, les lecteurs
    repartent de zéro), `revision()` qui change à chaque envoi (une vue n'a rien à relire tant
    qu'elle ne bouge pas), `sanitize_name`.
  - `listen` (fonction `listen`, par défaut ; `default-features = false` pour un moteur sans
    réseau) : `listen(&IngestConfig)` → `Listener` (`reconfigure` ne rouvre que les protocoles
    modifiés, `shutdown` attend la fermeture des ports), `router()` pour un serveur axum.
    HTTP `POST /ingest`, `/ingest/{source}` et `/api/events/raw` (API d'ingestion de Seq :
    `Serilog.Sinks.Seq` sans autre réglage ; nom du flux par `?source=`, `x-loginu-source`
    ou `x-log-source`), UDP (un évènement log4j XML par datagramme : log4net `UdpAppender`,
    NLog ; JSON sinon), syslog sur le même port en UDP et TCP (RFC 5424 et 3164, comptage
    d'octets ou fin de ligne, RFC 6587), OTLP/HTTP `POST /v1/traces` et `/v1/logs`
    (protobuf ou JSON, gzip) : un span ou un log par ligne JSON dans `otel-<service>`
    (`traceId`, `spanId`, `parentSpanId`, `duration`, `kind`, `operation` : `request`,
    `http`, `sql`…). **Sûreté** : rien n'écoute par défaut (`IngestConfig` vide) ;
    `IngestPorts { http, udp, syslog, otlp, network }` donne des adresses sur la boucle
    locale, toutes les interfaces seulement avec `network` ; envois bornés (`MAX_BODY`
    16 Mio, `otlp::MAX_INFLATED` 64 Mio décompressés, un datagramme, `syslog::MAX_MESSAGE`
    256 Kio sans fin de ligne). Échecs d'ouverture en texte (`IngestStatus.error`, celui de
    Loginu) et codés (`failures` : protocole, adresse, `inUse`, `denied`). Ports proposés :
    5341 (Seq), 7071 (UDP), 5514 (syslog, 514 demande des droits), 4318 (OTLP).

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
    sur Cloud, `/rest/api/2/search` + `startAt` en auto-hébergé ; un site déclaré
    auto-hébergé qui répond 410 à l'ancienne recherche, retirée de Jira Cloud, est retenu
    comme Cloud jusqu'à sa prochaine configuration et la requête repart sur l'API de Cloud :
    adresse personnalisée, ou type choisi pour l'option « réseau local » derrière un proxy
    d'entreprise), filtres, tableaux Agile, mentions, « mes tickets ouverts » (`my_issues`),
    catégorie de statut pour la couleur.
    Détail et écritures (API v3 en ADF sur Cloud, v2 en balisage wiki en auto-hébergé,
    convertis par `markup`) :
    - `issue_detail` → `JiraIssueDetail` (`issue`, `description` entière en Markdown,
      `comments` : `CommentPage`, `transitions`, `parent`, `subtasks`, `links` :
      `JiraIssueLink` lu depuis ce ticket, `attachments` : `JiraAttachment` dont l'adresse
      `…/secure/attachment/ID/NOM` est construite sur le site) en deux requêtes parallèles
      (ticket avec `expand=transitions,transitions.fields`, commentaires) ; `comments` → une page de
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
    - `projects` → `JiraProject` ; `issue_types { project }` → `JiraIssueType` (`subtask`) ;
      `create_issue` (`project`, `issueTypeId`, `summary`, `description` en Markdown,
      `parent` pour une sous-tâche, `labels` ; `POST` jamais répété, puis le ticket relu ;
      champs exigés par l'écran de création : `invalidInput` de sujet `fields`) ;
      `log_work` (`timeSpent` au format de Jira, `1h 30m`, ou `timeSpentSeconds` ≥ 60,
      `comment` en Markdown, `started` facultatif) → `JiraWorklog` ;
    - sprint actif : `boards { project }` puis `board` (Scrum : `sprint` et ses tickets) ;
    - écritures : `accountRequired` en lecture anonyme, `X-Atlassian-Token: no-check`.
  - `confluence` : pages favorites et suivies par CQL, pages par identifiant ou adresse,
    modifications (`changes`), suivre / ne plus suivre ; manifeste `credentials_from: "jira"`.
    `search` : texte du titre ou du corps (`title ~ … or text ~ …`, par pertinence ; récents
    si vide), d'un espace (`space`), une requête CQL par page (`limit` ≤ 100), `next` à
    rendre en `after` pour la suite (`cursor` sur Cloud, `start` en auto-hébergé),
    `excerpt` des résultats de Cloud → `PageSearch`. `page_body` → `PageBody` (titre,
    adresse, version, clé d'espace, `markdown`), lecture seule : API v2 sur Cloud (`pages`,
    puis `blogposts`), `/rest/api/content/{id}?expand=body.storage,version,space` en
    auto-hébergé. `comment { id, body }` : commentaire en Markdown écrit au format de
    stockage (`markdown_to_storage`) au pied d'une page (`POST /content`, une fois) →
    `ConfluenceComment` (identifiant, adresse). Arborescence (API REST v1, commune à Cloud et
    à l'auto-hébergé) : `spaces` → `ConfluenceSpace` (par nom, 200 au plus), `page_tree`
    (`space` : pages racines, `/space/{clé}/content/page?depth=root` ; `parentId` : enfants,
    `/content/{id}/child/page`) → `PageTree` (un niveau, chaque page avec `hasChildren`) ;
    `recent` : pages consultées récemment (CQL `recentlyViewedContent`, compte exigé).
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
    conteneurs de mise en page ; toute autre macro devient le repère opaque `` `{nom}` ``),
    `markdown_to_storage` (l'inverse pour un commentaire : alertes `> [!NOTE]` en macros
    `info` / `tip` / `note` / `warning`, code en macro `code`, tâches en `ac:task-list`).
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
    - fonctions : dépôts ; issues (recherche par état, étiquettes, personne assignée, jalon et
      texte : 50 par défaut, 1 000 au plus par pages de 100 à curseur, `limit` ; détail avec PR liées et projets, titres de
      plusieurs numéros en une requête à alias, création, modification, commentaire) ; PR
      (liste avec revues et vérifications en une requête, PR ouvertes de plusieurs dépôts
      par lots à alias, « mes PR », listes de PR ouvertes `pull_request_lists` : les miennes, à relire, assignées et celles des dépôts des propriétaires suivis, une recherche par liste dans une seule requête ; étiquettes et conflits de chaque PR, PR d'un commit) ; statistiques d'une personne sur un dépôt `contributor_stats` (commits, lignes ajoutées et supprimées par semaine de `/stats/contributors`, PR ouvertes, fusionnées et relues, issues ouvertes et fermées en une requête GraphQL de compteurs ; réponse 202 rendue en `computing: true`, l'application refait l'essai) ; revue (détail GraphQL + fichiers REST en
      parallèle, état « vu », revue d'un bloc, `ownPullRequest`, réponse et résolution d'un
      fil) ; Actions (exécutions filtrées, jobs, journal texte d'un job, fin gardée au-delà
      de 32 Mo ; artefacts du dépôt ou d'une exécution avec leur branche et leur commit,
      `artifacts` / `run_artifacts`, archive zip lue par `download_artifact` sous une limite
      d'octets fixée par l'appelant, `tooLarge` au-delà) ; vue d'ensemble des dépôts du compte et de ses organisations (`repository_overview` : une requête GraphQL par page de 100, langage et sa couleur, étoiles, issues et PR ouvertes, dernier envoi ; 300 par défaut, 1 000 au plus) ; Projects v2 (projets d'un dépôt, `account_projects` : projets du compte et de ses organisations en une requête ; tableau avec ses vues enregistrées `ProjectView` et la valeur de chaque champ à choix unique ou itération `ProjectItem.values` ; déplacement par option ou `iterationId` ; ajout, création) ; références
      (`#42`, `owner/repo#42`, adresses d'issue, de PR, de commit, de job : `resolve`) ;
      GitHub Advanced Security (repris de Makeneko `actions/ghas.rs`) : alertes code scanning
      typées (`code_scanning_alerts`, `code_scanning_alert` avec l'aide de la règle,
      `code_scanning_instances`, `update_code_scanning_alert` : écarter avec une raison ou
      rouvrir), résumés des alertes code scanning, secret scanning et Dependabot à sévérité
      normalisée (`security_alerts`, `SecurityAlert::from_api`, jamais la valeur d'un
      secret), envoi d'un SARIF (`upload_sarif` : gzip puis base64, `encode_sarif`) et suivi
      de son traitement (`sarif_status`), dependency review entre deux références
      (`dependency_review` : dépendances ajoutées ou retirées, licences, vulnérabilités
      connues, avertissement de snapshots manquants). Listes d'alertes par pages numérotées (`state`,
      `per_page`, `page`, puis `ref`, `tool_name`, `severity`), 50 pages au plus ; une fonction
      désactivée répond `notFound` (sujet : le dépôt) ;
    - état public des hébergeurs (`status`, `StatusClient`, sans compte ni jeton, internet
      public seulement) : GitHub et Bitbucket (Statuspage), Azure DevOps (API de santé, par
      région), GitLab.com (status.io), ramenés à une forme commune `HostStatus` (santé de
      `operational` à `major-outage`, services, incidents et maintenances en cours, textes
      tels que publiés) ; `StatusSource::of_host` (`statusSourceOf` côté TypeScript) donne la
      page d'un hôte, aucune pour un serveur auto-hébergé. Une requête par lecture : à
      l'application d'espacer et de mettre en cache. Réponses réelles dans
      `fixtures/status/` (GitHub pendant un incident) ;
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

- **`bestiaire-coverage`** (ADR 0014 de Baku, `docs/adr/0014-code-coverage.md`) : lecture des
  rapports de couverture que produisent les collecteurs des projets, sans outil fourni ni
  lancé (l'application pilote coverlet, Microsoft.CodeCoverage, Vitest ou Jest et lit ici leurs
  rapports). Erreurs codées `{ code, subject?, detail? }` (`invalidReport`, `unknownFormat`,
  `io` ; `ErrorCode::ALL`). Premier consommateur : Baku ; Makeneko suivra (couverture de ses
  actions de tests .NET, seuils, macros).
  - Modèle commun : `CoverageReport` → `FileCoverage` (chemin `/`, `package` : assembly ou
    module) → `LineCoverage` (`line`, `hits`, `branches`, `coveredBranches`, champs à zéro
    omis), `LineStatus` (`covered`, `partial`, `uncovered`), `Totals` (`line_rate`,
    `branch_rate`). Dans un même rapport, deux mentions d'une ligne gardent le plus grand ;
    `merge` de deux rapports additionne les passages et garde le plus grand nombre de branches
    prises (borne basse : les formats ne disent pas lesquelles). `resolve(sources, base)` situe
    les chemins relatifs (contre les `sources` de Cobertura, le premier dont le fichier existe,
    sinon le dossier où les tests ont tourné) ; `relative_to(root)` les rend relatifs à un
    espace de travail (casse ignorée sous Windows) ; `normalize_path`, `join_path`,
    `is_absolute`.
  - Lecteurs : `cobertura::parse` (quick-xml en flux ; lignes de la classe, celles des méthodes
    seulement à défaut ; `condition-coverage="50% (1/2)"` ; `sources`), `opencover::parse`
    (`SequencePoint` de `sl` à `el`, `BranchPoint`, modules `skippedDueTo` ignorés, `uid` par
    module), `lcov::parse` (`SF`, `DA`, `BRDA`, `-` pour une branche jamais évaluée),
    `istanbul::parse` (`coverage-final.json` : une ligne prend le plus grand des passages des
    instructions qui y commencent, comme `istanbul-lib-coverage` ; enveloppe `data` des
    anciennes versions de nyc). `detect` reconnaît le format d'un texte (élément racine XML,
    `{`, `SF:` / `TN:`) ; `parse(text, base)` lit et situe ; `read_file`, `find_reports`
    (noms connus : `*.cobertura.xml`, `*.opencover.xml`, `lcov.info`, `*.lcov`,
    `coverage.info`, `coverage-final.json`, sur quatre niveaux : coverlet et Microsoft écrivent
    dans `<dossier>/<guid>/`) et `read_dir` (tous les rapports d'un dossier réunis).
  - `cobertura::write(report, source, timestamp)` : export en Cobertura 1.9 (un `package` par
    paquet, une `class` par fichier), relu à l'identique par `cobertura::parse`.
  - `diff::diff_coverage(report, &[ChangedLines])` : lignes modifiées instrumentées, couvertes,
    jamais exécutées (`uncovered`) ou à branche manquante (`partial`), par fichier ; un chemin
    relatif se compare à la fin des chemins du rapport.
  - Exemples réels dans `fixtures/` (chemins remplacés par `/home/dev/…`) : Cobertura de
    coverlet.collector 10.1.0 et de Microsoft.CodeCoverage 17.6 (`Format=cobertura`), OpenCover
    et LCOV de coverlet.console 10.1.0, `coverage-final.json` et LCOV de
    `@vitest/coverage-v8` 5.1.0 ; un test vérifie que les formats de coverlet donnent les mêmes
    totaux que l'en-tête de leur rapport.

- **`bestiaire-agents`** : agents de code **locaux** pilotés par une application (panneau
  Assistant de Gitsune), sans Tauri ni texte traduit.
  - GitHub Copilot CLI par l'**Agent Client Protocol** (`copilot --acp --stdio`, JSON-RPC 2.0
    en NDJSON, préversion publique de GitHub) : `initialize` (ni fichiers ni terminaux
    proposés : l'agent travaille lui-même dans son dossier), `session/new`, reprise par
    `session/resume` ou `session/load` (historique rejoué non relayé), `session/prompt`,
    `session/update` (texte, réflexion, appels d'outils avec diffs, plan),
    `session/request_permission`, `session/cancel` (autorisations en attente refusées) ; toute
    autre requête de l'agent répond « Method not found ».
  - Claude Code par son **flux JSON**, comme les Agent SDK : `claude --output-format
stream-json --verbose --input-format stream-json --permission-prompt-tool stdio
[--resume=<id>]`, stdin ouvert entre les tours, `control_request` `initialize` puis
    `can_use_tool` → `control_response` (`allow` avec `updatedInput`, et `updatedPermissions`
    pour « pour la session » ; `deny`), interruption par `control_request` `interrupt`.
    `TodoWrite` devient le plan ; `Edit` / `MultiEdit` / `Write` donnent leurs diffs.
  - Une seule forme d'événements (`AgentEvent`, camelCase, `type` en kebab-case) : `ready`,
    `message`, `thought`, `tool` (mise à jour partielle : champs absents inchangés), `plan`,
    `permission` (choix codés `allow_once`… que l'application traduit), `permission-cancelled`,
    `turn-ended`, `error` (codes : `notInstalled`, `spawnFailed`, `authRequired`, `protocol`,
    `agent`, `exited`), `exited`.
  - Rien n'est autorisé d'office ; identifiants laissés aux CLI (`copilot login`, compte
    Claude). `start` lance la CLI (PATH élargi des dossiers usuels, sans console sous Windows,
    processus tué à la fermeture) ; `status` / `program` pour la détection.
  - Tests : les deux pilotes face à de faux agents en mémoire (tour complet, autorisation,
    reprise, interruption, connexion à faire). `@bestiaire/ai` : types et `threadItems` (fil
    affichable depuis les entrées enregistrées).
- **`bestiaire-ai`** (issue #10) : la couche IA des applications, reprise des quatre copies
  « corriger ensemble » (Gitsune `d1e8270` `src-tauri/src/ai.rs` et `copilot.rs`, Loginu
  `6e6cf01` et Makeneko `2d13ff7` `ai.rs`, `copilot.rs`, `assist.rs`, Inkoi `a7a2fc0`
  `crates/bestiaire-ai`) ; ce qui vient de chacune : [ai-comparaison.md](ai-comparaison.md).
  Sans Tauri ni texte traduit : les consignes propres à chaque aide restent dans l'application.
  - Fournisseurs (`Provider`, kebab-case) : `anthropic` (API Messages, `anthropic-version`
    2026-10-21, repli côté serveur des modèles qui l'acceptent), `openai` (API Responses,
    `store: false`), `gemini` (`streamGenerateContent`), `copilot` (GitHub Copilot CLI de
    l'utilisateur), `local` (Chat Completions, sans clé ni proxy), `compatible` (Chat
    Completions avec une clé : Azure OpenAI, Mistral, OpenRouter…). `key_name` (`ai:<id>`),
    `label`, `input_budget` (24 000 caractères pour le local, 60 000 sinon), `supports_tools`.
  - Catalogue (`CATALOG`, `ProviderInfo`, `KnownModel` : identifiant, nom, gamme `Tier`, prix
    en dollars par million de jetons), `LOCAL_SERVERS`, `COMPATIBLE_EXAMPLES`, `COPILOT_AUTO`,
    `COPILOT_INSTALL_URL` ; copie générée pour les interfaces : `packages/ai/src/catalog.json`
    (`BESTIAIRE_BLESS=1 cargo test -p bestiaire-ai`, un test vérifie qu'elle est à jour).
  - Contrat (`message.rs`, camelCase) : `Prompt` (consigne + message, la forme des aides
    actuelles), `Request` (consigne, `messages`, `tools`, `maxTokens`, `effort`), `Message`
    (`role`, `content` : `Part::Text` / `ToolCall` / `ToolResult`, les résultats d'outils
    dans un message `user`), `Tool` (JSON Schema), `ToolCall` (`signature` : signature de
    réflexion de Gemini, à renvoyer), `StreamEvent` (`text`, `toolCallStart`, `toolCall`),
    `Reply` (texte, appels, `stop` : `end` / `max-tokens` / `tool-use` / `cancelled`,
    `usage`, `cancelled` ; `message()` pour le tour suivant), `AiText` (texte, `cancelled`).
  - `AiClient::new(AppIdentity)` : trois clients `bestiaire-net` (`cloud` : internet public,
    proxy ; `custom` : point d'accès compatible et adresses remplacées par
    `with_base_url`, réseau local permis ; `local` : sans proxy, connexion en 5 s).
    `stream(&Target, clé, &Request, &Cancel, on_event)` → `Reply` ; `complete(…, &Prompt, …,
on_text)` → `AiText` ; `check_key` (Claude, OpenAI, Gemini : liste des modèles, une
    page) ; `models(&Target, clé)` (liste lue chez le service : Claude, OpenAI sans les
    modèles qui ne rédigent pas, Gemini avec `generateContent`, serveur `GET /models` trié
    sans les plongements, `auto` pour Copilot). `Target` : `{ provider, model, endpoint? }`
    (modèle vide : celui du catalogue). `local_endpoint` valide une adresse `http(s)`.
  - Flux : SSE lu par octets (`sse::SseDecoder` : accent coupé entre deux paquets, `\r\n`,
    `\r`, commentaires, dernier évènement sans ligne vide), appels d'outils assemblés
    (arguments en morceaux de Claude, OpenAI et Chat Completions, rang sans identifiant
    d'Ollama, appels entiers de Gemini numérotés `call_1`…), réflexion ignorée, refus
    (`aiRefused` et sa catégorie). Reprises avant le flux sur 429 / 502 / 503 / 504 / 529
    (`RetryPolicy` de `bestiaire-net`, `Retry-After` jusqu'à 20 s, jamais sur un quota épuisé
    `insufficient_quota`) ; après le premier octet, plus de reprise (texte déjà montré).
    Délais : attente de la réponse puis entre deux morceaux (`Timeouts` : 300 s en ligne,
    1 800 s puis 600 s pour un modèle local), sans délai total. Flux de Claude, OpenAI ou
    Gemini coupé avant leur fin : `network` (« flux interrompu »).
  - Annulation : `Cancel` (clonable, réveille l'attente de la réponse, d'une reprise ou d'un
    morceau), `AiJobs` (demandes par identifiant d'opération : `run`, `cancel`).
  - `Ai::new(AiClient, Arc<dyn SecretStore>)` (`.with_policy(Policy::from_env("LOGINU_AI"))`) :
    `key`, `set_key` (vide : supprime), `key_status` → `KeyStatus` (booléens seulement),
    `check(fournisseur, clé saisie?)`, `models(&Target, clé saisie?)`, `stream(op_id, …)`,
    `complete(op_id, &Target, &Prompt, on_text)`, `cancel(op_id)`. Règle du poste
    (`Policy` : `off`, `0`, `false`, `no`, `disabled` ; `local` : le modèle local seulement,
    pas le point d'accès compatible) appliquée aux envois, aux vérifications et aux listes.
  - `copilot` : CLI cherchée dans le PATH et les dossiers usuels (`program`, `Cli::locate`)
    ou choisie (`Cli::at`, `AiClient::with_copilot`) ; `status` (version, compte : variable, `copilot login`, `gh`,
    sans réseau), `login(on_code)` (code de `copilot login --device-code`, CLI antérieure
    relancée sans l'option, 15 minutes au plus, `cancel_login`), `complete` /
    `complete_request` (sans outils, dossier de travail vide propre à la demande, annulable,
    arrêt de l'arbre de processus sous Windows). L'application ne voit aucun jeton.
  - Consignes (`prompt`) : `AiOptions` (`Target` aplati + `language`), `prompt_language`
    (`fr` → `French`), `system_prompt(intro, règles)`, `tagged`, `bounded`, `tail`,
    `bounded_lines`, `os_name`, `MASK_RULE`.
  - Masquage : `redact` (mêmes motifs que Loginu `redact.ts` : `clé=valeur`, JSON, `Bearer`,
    JWT, identifiants d'une adresse, préfixes `sk-`, `ghp_`, `AKIA`, `AIza`…, PEM, e-mails),
    `Redactor` (valeurs connues de l'application, 3 caractères au moins, les plus longues
    d'abord, puis `redact`), `url_credentials`, `MASK`. Cas communs avec `@bestiaire/ai` :
    `packages/ai/src/redact.cases.json`.
  - Erreurs codées `{ code, subject?, detail? }` (`ErrorCode::ALL`, camelCase) : `aiDisabled`,
    `aiKeyMissing`, `aiKeyRejected`, `aiKeystore`, `aiBusy`, `aiContextExceeded`,
    `aiModelMissing`, `aiServerUnreachable`, `aiRefused`, `aiProvider`, `invalidInput`,
    `copilotMissing`, `copilotLogin`, `processFailed`, `io`, `internal`, `invalidUrl`,
    `blocked`, `timeout`, `network`. Sujet : la marque (`Claude`), l'hôte d'un serveur ou
    d'un point d'accès, le modèle ou la variable de la règle. `From<bestiaire_net::Error>`
    (jeton refusé → `aiKeyRejected`, limite → `aiBusy`) et `From<SecretError>`.
  - Tests : flux enregistrés par fournisseur dans `fixtures/` (texte, appels d'outils,
    erreur en plein flux ; fictifs, hors Prettier) lus par chaque API, puis de bout en bout
    contre un faux serveur (`tests/mock`) qui les envoie par petits morceaux : deux tours
    d'appel d'outil, reprises après 429 et 529, quota épuisé, clé refusée, annulation en
    plein flux et pendant l'attente, flux coupé, service muet, listes des modèles, service
    complet (trousseau en mémoire, règle du poste) ; Copilot CLI simulée par un script
    (Linux, macOS) : flux, modèle, annulation, CLI non connectée, connexion par code.

- **`bestiaire-slint`** (repris de Vigil natif) : le kit d'interface des applications
  natives en Slint, détaillé plus bas (« Kit Slint »). Le crate ne dépend pas de Slint : il
  fournit le dossier `ui/` (`library_path()`, `library_paths()`), compilé par le `build.rs` de
  l'application, et les tracés des graphiques (`chart`). Galerie :
  `cargo run -p bestiaire-slint --example galerie` (`-- --clair` pour le thème clair).
- **`bestiaire-terminal`** (issue #112 de Datanuki) : un programme lancé dans un
  pseudo-terminal (`portable-pty` de WezTerm : ConPTY sous Windows, pty sous macOS et Linux),
  pour les panneaux Terminal des applications ; bureau seulement (pas d'iPad).
  - `Terminal::spawn(Command, Size, sink)` : `Command::new(programme).args(…).cwd(…)` ;
    variables d'environnement **du programme seulement** (`env`, `env_remove` : c'est là
    qu'un mot de passe passe, `PGPASSWORD`, jamais sur la ligne de commande visible de `ps`),
    `TERM=xterm-256color`, `COLORTERM=truecolor`, `LANG=en_US.UTF-8` sous macOS quand
    l'application n'a aucun réglage de langue (lancée depuis le Finder). Le `sink` reçoit sur
    un autre fil `Event::Output(octets)` (UTF-8 brut, décodé par l'émulateur),
    `Event::Answered`, puis toujours en dernier, une seule fois, `Event::Exit(ExitStatus)`.
    `write` (saisie), `resize`, `kill` ; lâcher le terminal arrête le programme.
  - Fin du programme : la lecture a 300 ms pour vider la sortie, sinon le pseudo-terminal est
    fermé (ConPTY ne ferme sa sortie qu'avec la console ; un programme laissé en arrière-plan
    garde le pty ouvert sous Unix) : jamais d'attente sans fin.
  - `Prompt::new("password:", secret)` (`Command::answer`) : le secret est écrit **une fois**
    quand la sortie se termine par l'invite (séquences d'échappement ignorées, casse ignorée,
    30 s au plus), seulement une fois l'écho du pty coupé (`tcgetattr`, attendu 1 s ;
    Windows : 100 ms), sinon jamais (il s'afficherait). Effacé de la mémoire (`zeroize`),
    absent de `Debug`, jamais remis à l'application.
  - `Terminals` : terminaux ouverts par identifiant (`open`, `write`, `resize`, `close`,
    `close_all`), retirés d'eux-mêmes à la fin du programme.
  - `shells` : `system_shells()` (Windows : PowerShell 7, Windows PowerShell, cmd, Git Bash ;
    macOS et Linux : zsh, bash, fish, sh, en shell de connexion sous macOS ; le défaut en
    premier : `$SHELL`, sinon PowerShell), `find_program` / `find_program_or` (`PATH`, puis
    emplacements usuels ; `PATHEXT` sous Windows). L'interface demande un profil, jamais une
    ligne de commande libre.
  - Erreurs `{ code, subject?, detail? }` : `pty`, `spawn` (sujet : le programme), `io`,
    `closed`. Tests réels avec `/bin/sh` (Unix) : sortie, saisie, taille, environnement,
    invite (et refus quand l'écho reste actif), programme laissé en arrière-plan, registre.

Vérifications (Linux : `sudo apt-get install libdbus-1-dev libfontconfig-dev pkg-config`, fontconfig
pour la galerie de `bestiaire-slint`) :

```sh
cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace
```

Les tests réseau tournent contre un faux serveur HTTP local (`TcpListener`, comme les
connecteurs d'Inkoi) : aucun accès à internet. Réponses de Jira (Cloud, API v3 ; Data Center,
API v2) et de Confluence (Cloud, API v2 et recherche ; Data Center) enregistrées dans
`crates/bestiaire-connectors/fixtures/` (données fictives, `{base}` remplacé par l'adresse du
faux serveur ; hors Prettier).

## Bibliothèque .NET (`dotnet/`)

Décision : ADR 0011 de Baku (`docs/adr/0011-dotnet-code-in-the-kit.md`), mêmes règles que les
crates et les paquets (corrigée ici, sous-module monté dans chaque application). Une
bibliothèque, **`Bestiaire.Diagnostics`** (net8.0), reprise de `Loginu.Profiler` (Loginu
5b783b6) : consommée par `loginu-dotnet` (coquille en ligne de commande) et par l'hôte de
diagnostic de Baku (ADR 0012). Description complète de son API : `dotnet/README.md`.

- **Processus** : `DotnetProcesses.List()` (ports de diagnostic), `NameOf`, `CommandLineOf`.
- **Profilage CPU** : `CpuProfiler` (fenêtres EventPipe de 2 s terminées par le rundown,
  `Microsoft-DotNETCore-SampleProfiler`), fenêtres remises par un rappel (`ProfileWindow` :
  `StackRow` cumulées par `StackAggregator`, trace `.nettrace` gardée sur demande) ;
  `StackJson.Line` écrit la ligne JSON `frames` lue par `cpu_profile` et `flame::from_samples`.
  Pièces : `EventPipeRecorder`, `EventPipeProviders`, `SampleReader`.
- **Compteurs** : `CounterSession` (EventCounters `System.Runtime` et autres fournisseurs,
  `Meter` de `System.Diagnostics.Metrics`), valeurs `CounterValue` remises au fil de l'eau.
  Lecture adaptée de `dotnet-counters` (MIT, en-tête de provenance).
- **Dump du tas** : `GcDumpCollector.CollectAsync` et `GcDumpReader.Read` → `GcDumpReport`
  (objets par type). Code de `dotnet-gcdump` (dotnet/diagnostics 10.0.750501, PerfView ; MIT)
  copié dans `GcDump/ThirdParty` avec en-têtes de provenance, types internes, hors analyseurs.
- **Erreurs** : `DiagnosticsException` et `DiagnosticsNotice`, codes de `DiagnosticsErrors`
  (`attachFailed`, `windowUnreadable`, `gcdumpUnreadable`…) : jamais de texte traduit, le détail
  est le message technique d'origine.
- **Dépendances** (MIT) : Microsoft.Diagnostics.NETCore.Client 0.2.750501
  (`requireLicenseAcceptance`) et Microsoft.Diagnostics.Tracing.TraceEvent 4.0.0 avec
  `ExcludeAssets="build;buildTransitive"` : ses binaires natifs Windows (`KernelTraceControl.dll`,
  `msdia140.dll`) n'arrivent pas dans les sorties (vérifié par un test ; `TraceLog` relit bien
  un `.nettrace`). À lister dans `docs/licenses.md` de l'application qui l'embarque.
- **Rester dans Loginu** : les projets de capture SQL (`Loginu.Sql`,
  `Loginu.EntityFrameworkCore`, `Loginu.EntityFramework6`, `Loginu.StartupHook`), dont les
  utilisateurs référencent les noms publics.

Utilisation : référence de projet vers
`vendor/bestiaire/dotnet/src/Bestiaire.Diagnostics/Bestiaire.Diagnostics.csproj` ; la CI de
l'application lit alors le sous-module (`submodules: true`) aussi pour ses jobs .NET.
Vérifications : `dotnet test dotnet/Bestiaire.Diagnostics.sln`. Cible `net8.0`, mais le
SDK le plus récent de la machine compile, avec ses analyseurs (`AnalysisLevel` `latest`,
avertissements en erreurs) : la CI (`ubuntu-latest`, SDK .NET 11 préinstallé) peut donc
refuser ce qu'un SDK 8 accepte (CA2026 sur `JsonDocument.Parse(…).RootElement`). Vérifier
aussi avec le SDK le plus récent.

## Paquets TypeScript

Un paquet par dossier, `packages/<nom>/`, sources seulement (aucune étape de build) :

```text
packages/connectors/
  package.json        { "name": "@bestiaire/connectors", "private": true, "type": "module",
                        "exports": "./src/index.ts", "peerDependencies": { … } }
  src/index.ts        point d'entrée
  src/*.test.ts       tests (Vitest)
```

- Dépendances en `peerDependencies` seulement (React, `@xmldom/xmldom`…) : c'est l'application
  qui les installe, dans ses `dependencies`, à une version compatible. Le kit les met dans les
  `devDependencies` de la racine pour ses propres tests et types (`npm run kit:test`). Un
  module importé depuis `vendor/bestiaire/packages/…` est résolu en remontant les dossiers
  jusqu'au `node_modules` de l'application. Ne jamais lancer `npm install` dans
  `vendor/bestiaire` (deux React dans le même bundle). Toute dépendance d'un paquet figure
  aussi dans `docs/licenses.md` de l'application qui l'embarque.
- Un paquet en importe un autre par son nom (`@bestiaire/diagram` depuis `@bestiaire/ef`),
  résolu par le même alias que dans les applications (`paths` de `packages/tsconfig.json`,
  `alias` de `packages/vitest.config.ts`) ; jamais de chemin relatif d'un paquet à l'autre.
- Pas de couleur en dur (variables CSS des thèmes de l'application), pas de texte en dur
  (textes passés en props ou clés de traduction), aucune dépendance vers une application.
- Le code doit passer les réglages TypeScript les plus stricts de la suite : l'application
  vérifie les fichiers qu'elle importe avec ses propres options.

### `@bestiaire/connectors`

Sans dépendance. Types du contrat de `bestiaire-connectors` (manifeste, `ConnectorErrorCode`
et `CONNECTOR_ERROR_CODES` pour vérifier que l'application traduit chaque code, sites, tickets,
pages ; détail et écritures Jira : `JiraIssueDetail`, `JiraComment`, `JiraCommentPage`,
`JiraTransition`, `JiraTransitionField`, `JiraUser`, `JiraIssueLink`, `JiraAttachment`,
`JiraProject`, `JiraIssueType`, `JiraNewIssue`, `JiraWorklog` ; Confluence :
`ConfluencePageSearch`, `ConfluencePageBody`, `ConfluenceSpace`, `ConfluencePageTree` ; webhooks : `WebhookService`, `WebhookLevel`, `WebhookMessage`) et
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
`SarifStatus`. Adresses refusées : `parseBlockedAddresses(detail)` lit le détail d'une
erreur `blocked` (`198.18.0.12 benchmark; 10.1.2.3 private`) en `BlockedAddress[]`
(`{ ip, category }`, `[]` pour une autre forme ; catégorie inconnue lue `reserved`),
`BLOCKED_CATEGORIES` pour vérifier que l'application traduit chaque `BlockedCategory`.

### `@bestiaire/analysis`

Sans dépendance. Types du contrat de `bestiaire-analysis` (`AnalysisErrorCode` et
`ANALYSIS_ERROR_CODES`, `SarifReport` / `Finding` / `SarifRule`, CodeQL, `SonarIssue`,
`Hotspot`, `QualityGate`, `CeTask`, `RuleDetail`…) et fonctions pures, mêmes lectures que le
Rust : `parseSeverity`, `severityFromScore`, `sonarSeverity`, `severityRank`,
`compareSeverity`, `SEVERITIES` ; `packLanguage`, `suiteReference`, `CODEQL_SUITES` ;
`groupFindings` (par règle, sévérité ou fichier, les plus graves d'abord), `compareFindings`,
`countBySeverity`.

### `@bestiaire/coverage`

Sans dépendance. Types du contrat de `bestiaire-coverage` (`CoverageErrorCode` et
`COVERAGE_ERROR_CODES`, `CoverageReport`, `FileCoverage`, `LineCoverage`, `LineStatus`,
`Totals`, `CoverageFormat`, `ChangedLines`, `DiffCoverage`, `DiffFile`) et fonctions pures,
mêmes lectures que le Rust : `lineStatus`, `fileTotals`, `reportTotals`, `addTotals`,
`lineRate`, `branchRate`, `mergeReports` (comme `CoverageReport::merge`), `findLine`
(dichotomie) ; `compareRows(key, descending)` trie les lignes d'un panneau (`name`, `lines`,
`branches`, `uncovered` ; sans branche : après les autres). Sans repasser par le moteur (le
rapport est déjà dans l'interface) : `toCobertura(report, source, timestamp)` donne le même texte
que `cobertura::write` (vérifié des deux côtés), `diffCoverage(report, changes)` le même résultat
que `diff::diff_coverage`, `normalizePath` comme `normalize_path`, `escapeXml`, `formatRate`.

### `@bestiaire/ai`

Sans dépendance. Types du contrat de `bestiaire-ai` (`AiProvider`, `AiTarget`, `AiOptions`,
`AiKeyStatus`, `AiPolicy`, `AiErrorCode` et `AI_ERROR_CODES`, `Message`, `Part`, `Tool`,
`ToolCall`, `ToolResult`, `AiRequest`, `Prompt`, `StreamEvent`, `Reply`, `StopReason`,
`Usage`, `AiText`, `AiChunk` / `AiStreamChunk` pour les évènements des applications,
`CopilotStatus`, `DeviceCode`, `KnownModel`, `ProviderInfo`, `LocalServer`) et fonctions
pures :

- catalogue, lu dans `catalog.json` (copie générée du crate, hors Prettier) : `AI_PROVIDERS`,
  `KEYED_PROVIDERS`, `MODEL_TIERS`, `providerInfo`, `knownModels`, `DEFAULT_MODELS`,
  `COPILOT_AUTO`, `COPILOT_INSTALL_URL`, `LOCAL_SERVERS`, `DEFAULT_LOCAL_URL`,
  `localServerOf`, `COMPATIBLE_EXAMPLES`, `inputBudget`, `formatPrice(modèle, langue)`
  (`0,10 $ / 0,50 $`, `$0.10 / $0.50`) ;
- masquage, même lecture que le crate : `redact`, `maskValues`, `createRedactor`,
  `urlCredentials`, `MASK`, `MIN_LENGTH` ;
- lecture des réponses (repris de Gitsune `src/lib/assist.ts`) : `withoutThinking`,
  `withoutFence`, `promptLanguage` ;
- conversation : `emptyReply`, `applyEvent` (réponse construite au fil du flux, sans
  modifier l'ancienne), `pendingToolCalls`, `replyMessage`, `toolResultsMessage`,
  `userMessage`, `messageText`.

### `@bestiaire/ef`

Repris de Datanuki (`src/lib/edmx/`, `src/lib/efcore/`, `tools/`, 1ceb776 ; décision 19 de
l'ADR 0018 de Baku) ; dépendance `@xmldom/xmldom` ^0.9.12 (MIT, pair) et `@bestiaire/diagram`
(échelle des diagrammes du concepteur). Aucun texte traduit : changements, notes et erreurs
sont des codes.

- **Modèle neutre du schéma** (`schema.ts`), que chaque application remplit avec ses propres
  types : `DbProvider` (`sqlite`, `postgres`, `sql-server`, `oracle`, `mysql`, `mariadb`,
  `duckdb`, `salesforce` ; `DB_PROVIDERS`), `DbColumn` (`name`, `dataType` écrit par la base,
  `nullable`, `primaryKey`, `default`, `autoIncrement`, `comment`), `DbTable` (`schema`,
  `name`, `kind` : `table` / `view`, `columns`), `DbRelation` (clé étrangère : `name`, `schema`,
  `table`, `columns`, `refSchema`, `refTable`, `refColumns`), `DbRoutine` (`kind` :
  `function` / `procedure`, `parameters` : `DbRoutineParameter` avec `DbParameterMode`,
  `returns`, `columns` des lignes renvoyées). Datanuki : mêmes formes que `ColumnInfo`,
  `Relation`, `RoutineParameter` et `Provider` de son moteur.
- **EF 6 (EDMX v3)** : `generateEdmx(tables, relations, options, positions, routines)`,
  `updateEdmx` (comme « Mettre à jour le modèle à partir de la base de données » de Visual
  Studio : le modèle de stockage régénéré, seules les différences reportées au modèle
  conceptuel, renommages gardés ; `target` / `mirror` pour un diagramme du concepteur),
  lectures `edmxTables`, `edmxRoutines`, `edmxOptions`, `edmxSummary` (texte compact pour les
  aides IA), `designerDiagrams` et `edmxDiagram` (dans l'EDMX ou son fichier
  `.edmx.diagram`, positions à l'échelle `DESIGNER_SCALE`) ; `EdmxChange` / `EdmxChangeKind`
  décrivent chaque changement. `EF_PROVIDERS` : fournisseur ADO.NET et jeton du manifeste par
  base. Noms et types : `identifier`, `singular`, `plural`, `unique`, `storeType`,
  `storeTypeFor` (noms du manifeste de Npgsql, `nvarchar(max)`), `conceptualType`,
  `isIdentity`, `keyColumns`. Refactorisation du modèle conceptuel (`applyModelChanges`,
  `checkModelChange`, `MODEL_CHANGE_KINDS`, `parseModelChanges` pour une réponse d'IA) :
  renommages suivis dans les références, les correspondances et les diagrammes. Modèles T4
  officiels « EF 6.x DbContext Generator » (`t4Templates`, fichiers `.tt` de dotnet/ef6tools,
  MIT, importés par `?raw` : l'application fournit `vite/client`). EDMX refusé : `EdmxError`
  (`code` : `edmxUnreadable`, détail du message de l'analyseur, `edmxNotV3`,
  `edmxIncomplete`), de la forme `{ code, subject?, detail? }` des erreurs de la suite.
- **EF Core** : `scaffoldEfCore(tables, relations, routines, options)` écrit ce que
  `dotnet ef dbcontext scaffold` produirait (une classe par table ou vue, contexte en Fluent
  API, vues sans clé, navigations nommées d'après les clés étrangères, `HasPrincipalKey`), plus
  les fonctions et procédures en méthodes du contexte (requêtes interpolées, donc
  paramétrées) ; `EfCoreFile`, `EfCoreNote` (`EfCoreNoteKind`), `EFCORE_PROVIDERS` (paquet
  NuGet et méthode `Use…`). Types CLR par base : `clrType`, `propertyType` ; identifiants C# :
  `csIdentifier`, `pascal`, `csString`. Le commentaire `/// <summary>` des méthodes des
  fonctions et procédures reste en français (code produit, comme dans Datanuki).
- Noms SQL (repris de Datanuki `src/lib/sql/ident.ts`) : `quoteIdent`, `qualifiedName`,
  `isReserved`.

**Validation par Entity Framework** (SDK .NET 8, en local ; pas de job dans la CI du kit) :
après un changement de l'EDMX ou du code EF Core, depuis la racine du dépôt,

```sh
BESTIAIRE_EDMX_SAMPLES=/tmp/edmx BESTIAIRE_EFCORE_SAMPLES=/tmp/efcore npm run kit:test -- packages/ef
dotnet run --project tools/edmx-check -- /tmp/edmx/*.edmx
dotnet run --project tools/efcore-check -p:Generated=/tmp/efcore/sqlserver -- sql-server
dotnet run --project tools/efcore-check -p:Generated=/tmp/efcore/postgres -- postgres
dotnet run --project tools/efcore-check -p:Generated=/tmp/efcore/mysql -- mysql
```

(`tools/*/README.md` : types d'un fournisseur, exécution sur une vraie base PostgreSQL.)

### `@bestiaire/diagram`

Sans dépendance. Diagrammes entité-relation, fonctions pures reprises de Datanuki
(`src/lib/diagram/`, pile de `src/store/diagramHistory.ts`, 1ceb776) :

- dimensions et disposition : `NODE_WIDTH`, `HEADER_HEIGHT`, `ROW_HEIGHT`, `MAX_ROWS`,
  `nodeHeight`, `shownHeight`, `rowCenter`, `autoLayout(nodes, edges)` (colonnes selon le plus
  long chemin de clés étrangères, barycentre des parents, colonne trop haute coupée),
  `relationPath` (courbe d'une colonne à l'autre, boucle par la droite), `bounds` ;
- `align(boxes, alignment)` / `canAlign` / `ALIGNMENTS` (bords, centres, répartition) ;
- `diagramSvg(nodes, edges, palette, icons, measure)` : image SVG autonome (pattes d'oie),
  couleurs déjà résolues passées par l'application (`ExportPalette`), `ellipsize` ;
- `validationIssues` (écarts d'un diagramme d'EDMX avec la base, dans l'ordre de lecture) et
  `centeredView` ;
- `mergeEdmxNodes` (tables d'un diagramme reflétant un EDMX : positions gardées, nouvelles
  tables à leur position du concepteur) et `diagramEntries` (diagrammes groupés par EDMX) ;
- pile annuler / rétablir sans store : `recordStep`, `undoStep`, `redoStep`, `mapSteps`,
  `emptyStacks`, `HISTORY_LIMIT` (l'application garde les piles où elle veut) ;
- `DiagramNode` (`schema`, `name`, `kind`, `x`, `y`).

**Étape suivante : le canevas entité-relation sans store.** Prévu par l'ADR 0018 de Baku, pas
encore extrait : la vue de Datanuki (`DiagramView.tsx`, `DiagramNodeView.tsx`, `NodeBody.tsx`)
lit encore ses stores (sessions, diagrammes, évènements du schéma, glisser depuis
l'arborescence). Il faudra :

- un composant `<ErCanvas>` contrôlé : tables (`DiagramNode` + colonnes affichées), relations,
  sélection, vue (`View`) et positions en props ; déplacement, sélection au rectangle,
  sélection multiple, tracé d'une relation en glissant une colonne, suppression, menus
  contextuels rendus par des fonctions de rappel ;
- textes (titres, infobulles, « + n colonnes ») et icônes passés par l'application, couleurs
  par variables CSS du thème (feuille `diagram.css` sous une classe racine, comme
  `log-render.css`) ;
- l'infrastructure de vue de Baku : déplacement et zoom, dessin des seules tables visibles,
  clavier d'une table à l'autre, vue en liste accessible, `@dagrejs/dagre` dans un worker
  (dépendance paire à ajouter, MIT) ;
- les raccourcis et l'historique restent à l'application (`recordStep` à la fin d'un
  déplacement) ; dépendance paire `react`, tests des fonctions de calcul (géométrie du
  rectangle, cible d'un dépôt) comme les autres paquets ;
- Datanuki branché sur ce canevas sans changer son comportement (puis il gagne le clavier et
  la vue en liste de Baku), Baku pour les diagrammes de classes (#54) et d'EF.

### `@bestiaire/terminal`

Émulateur du panneau Terminal (issue #112 de Datanuki), avec la crate `bestiaire-terminal`
côté moteur ; dépendances paires `@xterm/xterm`, `@xterm/addon-fit`, `@xterm/addon-webgl`
(chargé à la demande) et `react`.

- `TerminalView` : un xterm.js gardé **hors de React** (la sortie continue d'arriver quand
  l'onglet est caché, l'historique survit au démontage) ; `attach(host)` / `detach()`,
  `fit()` (rien tant qu'il est caché), `write(octets)`, `onInput` (octets à écrire dans le
  programme), `onResize`, `onTitle`, `setTheme`, `setFont`, `setRenderer('webgl' | 'dom')`
  (DOM pour l'affichage léger ; WebGL repasse au DOM s'il perd son contexte), `dispose()`.
- `<TerminalHost view autoFocus>` : l'accroche à l'écran, l'ajuste à chaque changement de
  taille (`ResizeObserver`, une mesure par image).
- Touches (`keyAction`, testé) : macOS ⌘C (avec une sélection) / ⌘V, les autres ⌘ à
  l'application ; ailleurs Ctrl+Maj+C, Ctrl+C avec une sélection (sinon interruption),
  Ctrl+Maj+V, Maj+Inser, Ctrl+V sous Windows. `appShortcut` : raccourcis de l'application
  jamais envoyés au programme. Coller laisse faire le navigateur (collage encadré d'xterm.js).
- Couleurs (`terminalTheme`, `readTerminalTheme`, testé) : variables **`--terminal-background`,
  `--terminal-foreground`, `--terminal-cursor`, `--terminal-selection`,
  `--terminal-selection-inactive`, `--terminal-scrollbar`, `--terminal-scrollbar-hover`,
  `--terminal-black` … `--terminal-bright-white`**, sinon `--bg`, `--text`, `--accent`,
  `--accent-soft`, `--bg-hover`, `--border`, `--border-strong`, `--ansi-*` ; relire le thème
  quand la palette change.
- `terminal.css` (tout sous `.bl-terminal`) et `@xterm/xterm/css/xterm.css`, à importer par
  l'application. CSP : `style-src 'unsafe-inline'` (styles d'xterm.js).

### `@bestiaire/seasons`

Thème des fêtes de Datanuki (6a39788 : `lib/festive.ts`, `components/Snowfall.tsx`), rendu
dynamique : l'occasion change avec la date, comme les « doodles ». Dépendance paire `react`.
Pas de réglage, pas de texte, pas de couleur : l'application garde ses réglages, traduit les
noms d'occasion et les vœux, et donne ses couleurs dans son thème.

- Calendrier (`calendar.ts`, testé, toujours en date locale) : `occasionOn(date, options)` →
  `christmas` (1er au 29 décembre), `newYear` (30 décembre au 2 janvier), `easter` (dimanche des
  Rameaux au lundi de Pâques), sinon la saison astronomique `winter` / `spring` / `summer` /
  `autumn` (équinoxes et solstices de Meeus, à une minute près, `solsticesAndEquinoxes`).
  Options : `hemisphere` (`south` inverse les saisons) et `calendar` (`orthodox` : Pâques
  julienne, Noël le 7 janvier). `greetingOn` : vœux du jour (24 au 26 décembre, 31 décembre et
  1er janvier, dimanche et lundi de Pâques, premier jour de chaque saison) ; `dayKey` pour ne
  les montrer qu'une fois par jour ; `msUntilTomorrow` pour changer d'occasion à minuit.
- `<SeasonalSky occasion palette onBurst>` : canevas au-dessus de l'application (sous les
  fenêtres modales : `--season-sky-z`, 450 par défaut), 30 images par seconde, arrêté fenêtre
  cachée. Neige et neige tassée (Noël, hiver), confettis et feux d'artifice (Nouvel An),
  pétales (Pâques, printemps), lucioles (été), feuilles (automne) ; la souris les écarte ;
  passant rare (6 à 14 minutes) : traîneau, lapin, papillon, étoile filante, oiseaux
  migrateurs. Code Konami : rafale de dix secondes et passant, `onBurst` pour l'annoncer.
  Logique dans `sky.ts` (testé). **À monter seulement si les animations sont permises**
  (réglage de l'application, `prefers-reduced-motion`, affichage allégé).
- `<SeasonalAccessory occasion>` : accessoire du logo (bonnet du Père Noël, chapeau de fête,
  oreilles de lapin, bonnet de laine, couronne de fleurs, chapeau de paille, béret), dans un
  conteneur `.seasonal-logo` qui porte aussi le logo ; place et inclinaison par
  `--season-accessory-width`, `-left`, `-top`, `-rotate`. Formes seules dans `ACCESSORIES`
  (chemins SVG, `new Path2D(d)` pour dessiner une icône de fenêtre). `logoClick` (cinq clics
  rapprochés) pour le mettre ou l'ôter.
- Couleurs, variables du thème : ciel **`--season-particle-1` à `-3`** (sinon `--text`),
  **`--season-ridge`**, **`--season-passer`** (sinon `--text-muted`), **`--season-glow`**
  (sinon `--accent`) ; accessoires **`--season-<teinte>`** pour chaque teinte de
  `ACCESSORY_TONES` (`red`, `fur`, `gold`, `party`, `pink`, `wool`, `wool-band`, `petal`,
  `petal-heart`, `leaf`, `straw`, `straw-shade`, `ribbon`, `beret`, `beret-band`, `leaf-warm`,
  `leaf-gold`), **`--season-shadow`**. Relire le ciel quand la palette change (`palette`).
- `seasons.css` à importer par l'application (`.seasonal-sky`, `.seasonal-logo`,
  `.seasonal-accessory`, arrivée de l'accessoire sous `[data-motion='on']`).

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
  ANSI ou syntaxe, teinte par niveau, emplacements activables à la souris et au clavier ;
  sans `follow`, la ligne en haut de l'écran y reste quand des lignes disparaissent au début
  d'une sortie bornée, retrouvée par identité avec `shiftedIndex`). Autres liens
  (`TextLink` : clés de tickets, références `#12`, trouvés par l'application) :
  `<SyntaxText links onLinkClick>` et `<LogLines findLinks onLinkClick>`, rendus comme les
  emplacements (`.log-path.log-link`), jamais par-dessus l'un d'eux (`freeLinks`).
- `log-render.css`, à importer par l'application (chemin du sous-module) : tout est sous
  `.bl-log`, uniquement des variables du thème (`--text`, `--text-muted`, `--error`, `--warn`,
  `--info`, `--debug`, `--syn-*` facultatives, `--ansi-black` … `--ansi-bright-white`).
- **Graphe de flammes** (repris de Loginu `src/lib/flame.ts`, `components/FlameGraph.tsx` et
  l'arbre d'appels de `ProfilePanel.tsx`, 5b783b6) :
  - fonctions pures de `flame.ts` : types du contrat (`FlameNode`, `FlameProfile`,
    `EndpointStats`, `SpanRef`, `FlameMode`), `flameFromSamples` / `flameFromSpans` (même règle
    que `bestiaire_logparse::flame`, pour les moteurs de démonstration), `splitStack`, mise en
    page `flameLayout(root, focus, minWidth)` → `FlameRect`, `nodeAt`, `hottestPath`,
    `matchedShare`, `nameMatches`, chemins par noms qui survivent aux mises à jour
    (`pathNames`, `resolveNames`), `groupOf` (service ou espace de noms), `serviceColor`,
    `operationClass` ;
  - `<FlameGraph root focus onFocus search color format centiles labels locale>` : rectangles
    en boutons (clic ou Entrée : zoom, sur le nœud zoomé : remonte), infobulle au survol,
    recherche ; `color` : `operation` (spans) ou `service` ;
  - `<CallTree root spans search format onFocus labels locale className>` : l'**alternative au
    clavier et en tableau** du graphe (tri par colonne, branches dépliées par bouton,
    `aria-expanded`, chemin le plus coûteux déplié à l'ouverture) ;
  - textes passés par `labels` (`FlameLabels` : `all`, `total`, `self`, `calls`, `samples`,
    `errors`, `name`, `expand`, `collapse`), valeurs mises en forme par `format` : aucun texte
    en dur ni store d'application ;
  - `flame.css`, à importer par l'application (chemin du sous-module), tout sous `.bl-flame`.
    Couleurs : variables de thème **`--flame-1` … `--flame-6`** (groupes : services des spans,
    espaces de noms des piles, `FLAME_COLORS`) et **`--flame-http`, `--flame-db`,
    `--flame-rpc`, `--flame-messaging`, `--flame-internal`** (types d'opération), à définir
    dans `themes.css` de l'application pour chaque palette (contraste élevé compris), plus les
    jetons communs (`--bg`, `--bg-elev`, `--bg-elev-2`, `--bg-hover`, `--text`, `--text-muted`,
    `--accent`, `--error`, `--border`, `--border-strong`, `--shadow`, `--radius`,
    `--radius-sm`, `--font-log`, `--ease` facultatif). Animations coupées par « réduire les
    animations ».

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

### Kit Slint (`bestiaire-slint`)

Pour les applications natives (Rust + Slint, sans webview, comme Vigil) : les mêmes
composants, le même thème et les mêmes icônes, sans recopier de `.slint`.

**Licence de Slint.** Slint est proposé sous GPL-3.0 ou sous sa licence gratuite (« Royalty-free »)
pour les applications de bureau. Une application publique sous GPL-3.0 peut prendre la première ;
une application privée ou sous une autre licence prend la seconde, qui demande une attribution
(widget `AboutSlint` dans l'application, ou mention « Made with Slint » sur sa page : vérifier les
conditions de la licence en vigueur). Le kit lui-même est sous MPL-2.0 et n'impose rien de plus.

**Brancher la bibliothèque.** Dépendance `path` (de build et normale), puis dans le
`build.rs` :

```toml
# Cargo.toml de l'application
[dependencies]
bestiaire-slint = { path = "vendor/bestiaire/crates/bestiaire-slint" }
[build-dependencies]
bestiaire-slint = { path = "vendor/bestiaire/crates/bestiaire-slint" }
slint-build = "1.18"
```

```rust
// build.rs
let config = slint_build::CompilerConfiguration::new().with_library_paths(bestiaire_slint::library_paths());
slint_build::compile_with_config("ui/app.slint", config).unwrap();
```

```slint
import { Theme, Icons, Card, Button, ButtonKind } from "@bestiaire/kit.slint";
```

Le kit suit la version de Slint de l'application (1.18 ici) : il ne la fixe pas.

**Composants** (`ui/kit/`, tous réexportés par `ui/kit.slint`) :

| Fichier                                           | Composants                                                                                                                                                     |
| ------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `button.slint`                                    | `Button` (`ButtonKind` : plain, primary, danger, danger-ghost, ghost, link, mini, mini-danger, ai), `IconButton`                                               |
| `card.slint`                                      | `Card` (`masked` : le contenu qui touche les bords suit l'arrondi ; `surface` : le fond), `Panel` (fond arrondi de toute hauteur), `SectionTitle`, `CardTitle` |
| `chip.slint`                                      | `StatusChip`, `Pill`, `Count`, `Badge`, `FilterChip`, `Tag`                                                                                                    |
| `banner.slint`                                    | `Banner`, `Notice`, `Spinner`                                                                                                                                  |
| `facts.slint`                                     | `Fact`, `KeyValue`, `FactGrid` (`FactItem`)                                                                                                                    |
| `shape.slint`                                     | `CornerMask`, `RoundedFill`, `AccentBar`, `AccentCallout`, `BarPiece`, `SegmentBar` (`BarSeg`)                                                                 |
| `fill-bar.slint`, `orb.slint`                     | `FillBar`, `StatusOrb`                                                                                                                                         |
| `line-chart.slint`                                | `LineChart` (`ChartSeries`, `ChartBand`, `XTick`), tracés calculés par `bestiaire_slint::chart`                                                                |
| `info-tip.slint`                                  | `InfoTip`, `Tip` (global), `TipLayer`                                                                                                                          |
| `modal.slint`                                     | `Modal` (confirmation), `Dialog` (fenêtre redimensionnable, agrandir, fermer)                                                                                  |
| `search.slint`, `select.slint`, `segmented.slint` | `SearchBox`, `TextField`, `Select`, `Segmented`                                                                                                                |
| `toggle.slint`, `checkbox.slint`                  | `Toggle`, `ToggleRow`, `CheckBox`                                                                                                                              |
| `icon.slint`, `focus.slint`                       | `Icon` (teinte), `Kbd`, `FocusRing`                                                                                                                            |

**Textes.** Le kit n'en contient aucun : libellés, aides et infobulles arrivent par les
propriétés, traduits par l'application (`@tr`). Seuls des symboles sont écrits en dur (✓, ✕, ●).

**Thème.** `Theme` (global) porte les jetons sombres et clairs sous les mêmes noms (fonds,
surfaces, bordures, textes, états `calm` / `busy` / `hot` / `info`, séries des graphiques,
rayons). `Theme.dark` suit le système ; l'application peut le forcer. Chaque application
règle son accent et son dégradé sans copier le kit, comme `[data-app]` du site
(`--app-1` / `--app-2`) :

```slint
export component AppWindow inherits Window {
    init => {
        Theme.accent-dark = #f0663b;   // accent en thème sombre
        Theme.accent-light = #9e2416;  // accent en thème clair
        Theme.app-1 = #f0663b;         // dégradé de l'application (logo, en-têtes)
        Theme.app-2 = #9e2416;
    }
}
```

Les couleurs propres à une application (mesures, catégories) restent chez elle, dans son
propre global (Vigil : `VigilTheme`).

**Icônes.** `Icons` (global) : icônes au trait 24 × 24 d'une couleur, reprises de Vigil
(`check`, `chevron`, `chevron-down`, `chevron-up`, `close`, `external`, `info`, `plus`,
`search`, `settings`, `sliders`, `sparkle`, `shield`, `calendar`, `bulb`), teintées par
`Icon { source: Icons.search; tint: Theme.text-3; }`. Les icônes propres à une application
(navigation, catégories) restent chez elle.

**Pièges du rendu logiciel.** Le rendu logiciel de Slint (celui par défaut, sans GPU : machines
virtuelles, bureau à distance) a des limites qui ont produit des défauts réels. Règles :

1. _Coordonnées des tracés en nombres entiers._ Slint écrit les nombres décimaux d'un
   `Path { commands: "…" }` composé en Slint dans la langue d'affichage : en français
   « 4.06 » devient « 4,06 », le tracé est invalide et rien ne s'affiche (accents
   invisibles, roue de chargement absente, en français seulement). Calculer en centièmes de
   pixel arrondis (`Math.round(x / 1px * 100)`) avec un `viewbox` à la même échelle. Les
   tracés écrits par Rust (`bestiaire_slint::chart`) utilisent toujours le point.
2. _Pas de `clip: true` pour arrondir._ Il découpe selon la boîte carrée, pas selon
   `border-radius` : ce qui touche le bord d'une carte arrondie (mini-graphique, barre)
   dépasse aux coins. Utiliser `Card { masked: true; }` ou `CornerMask` en dernier enfant.
3. _Pas de dégradé arrondi._ Un `background: @linear-gradient(…)` avec `border-radius` reste
   carré. Utiliser `RoundedFill` (dégradé au milieu, extrémités en tracés). Un dégradé radial
   transparent au cercle inscrit dessine un disque net (voir `StatusOrb`).
4. _Pas de dégradé sur un tracé._ Teinte unie, éventuellement un voile par-dessus.
5. _Pas de rotation d'image._ Deux images (chevrons) ou un arc tracé par crans (`Spinner`).
6. _Infobulles par `TipLayer`._ Dessinée dans une carte, une bulle est coupée par la carte et
   masquée par ses voisines : `InfoTip` confie le texte au global `Tip`, et un seul
   `TipLayer`, en dernier dans la fenêtre, la dessine au-dessus de tout, dans la fenêtre.
7. _Un composant par motif._ Accent à gauche d'une boîte arrondie : `AccentBar` /
   `AccentCallout` (jamais un `Rectangle` étroit) ; tuiles de faits : `FactGrid` (colonnes et
   hauteurs égales) ; barre empilée ou de progression : `SegmentBar` / `BarPiece` / `FillBar`
   (extrémités arrondies, écarts). Les jonctions entre tracés et rectangle se recouvrent d'un
   pixel pour les couleurs opaques (sinon l'anticrénelage laisse un trait clair).
8. _Texte qui passe à la ligne dans un `if` ou un `for` en ligne :_ il ne fait pas grandir
   son conteneur ; en faire un composant (voir `card.slint`).
9. _Coût des animations._ Sans GPU, chaque image redessine la zone touchée : animer seulement
   au changement (barres), placer à la main ce qui s'anime (hors mise en page), et pas
   d'animation infinie au repos.
10. _Pas de grand rectangle arrondi._ Un rectangle avec `border-radius` plus haut qu'environ
    32 000 pixels physiques fait paniquer Slint (`Overflow` dans
    `draw_rounded_rectangle_line`) dès qu'il est en partie visible : 16 000 px sur un écran
    Retina, moins de 11 000 à 300 %. Une carte qui contient une longue liste y arrive vite
    (plantage de Vigil sur macOS). `Card` et `Panel` arrondissent seulement deux petites
    bandes et dessinent un milieu droit : tout fond arrondi qui peut grandir avec une liste
    est un `Panel` (ou une `Card`), jamais un `Rectangle` arrondi.
11. _Toujours un `y` (ou un `x`) aux éléments placés à la main._ Sans position, Slint centre
    un élément dans son parent : une bande qui doit coller au haut (`height` seule) se dessine
    au milieu. C'est arrivé à la bande du haut de `Panel` : le haut de chaque carte manquait
    et une bande arrondie translucide apparaissait au milieu (Vigil). Écrire `y: 0;`.

**Vérifications.** `cargo test -p bestiaire-slint` compile la galerie, donc chaque
composant, avec l'interpréteur de Slint (aucune erreur ni avertissement admis), et teste les
tracés. Capture : `cargo run -p bestiaire-slint --example galerie` (sous Linux sans écran :
Xvfb).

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

### Couche IA (`bestiaire-ai`, `@bestiaire/ai`)

Chaque application garde ses consignes (`*_prompt`), ses commandes Tauri, ses textes et ses
réglages ; le reste vient du kit. État de l'application :

```rust
// src-tauri : à la place de AiState { jobs, http, local_http } (et de keystore.rs)
let client = bestiaire_ai::AiClient::new(AppIdentity::new("Loginu", env!("CARGO_PKG_VERSION")))?;
let ai = bestiaire_ai::Ai::new(client, Arc::new(KeyringStore::new("loginu")))
    .with_policy(bestiaire_ai::Policy::from_env("LOGINU_AI"));
```

| Appel actuel (Gitsune, Loginu, Makeneko, Inkoi)                           | Kit                                                                       |
| ------------------------------------------------------------------------- | ------------------------------------------------------------------------- |
| `ai::Prompt { system, user, max_tokens, effort: "low" }`                  | `Prompt { …, effort: Effort::Low }` ou `Prompt::new(s, u).effort(…)`      |
| `AiOptions { provider, model, endpoint, language }` (Loginu, Makeneko)    | `bestiaire_ai::AiOptions` (`options.target`, `options.language()`)        |
| `ai_stream(app, state, options, &prompt, op_id)`                          | `ai.complete(&op_id, &options.target, &prompt, emit)`                     |
| `ai::complete` / `complete_local` / `copilot::complete` (aiguillage)      | `AiClient::stream` / `complete` (un seul appel)                           |
| `AiJobs::run`, `ai_cancel` → `jobs.cancel(op_id)`                         | `ai.cancel(op_id)` (ou `AiJobs`, `Cancel` au lieu d'`AtomicBool`)         |
| `ai_status` (clés présentes)                                              | `ai.key_status()` → `KeyStatus` (mêmes champs que `AiStatus`)             |
| `set_ai_key(provider, key)`                                               | `ai.set_key(provider, key.as_deref())`                                    |
| `ai_check(provider, key)` → `check_key`                                   | `ai.check(provider, key).await`                                           |
| `ai_local_models(endpoint, provider, key)` → `local_models`               | `ai.models(&Target { provider, endpoint, .. }, key).await`                |
| `policy()`, `permitted` / `allowed` (Loginu, Makeneko)                    | `Policy::from_env`, `policy.check(provider)` (fait par `Ai`)              |
| `copilot_status`, `copilot_login(on_code)`, `copilot_login_cancel`        | `copilot::status()`, `copilot::login(on_code)`, `copilot::cancel_login()` |
| `Provider::patch_budget()` / `budget()` / `input_budget()`                | `Provider::input_budget()`                                                |
| `ai::install_tls()`, `local_client()`                                     | plus rien (clients de `bestiaire-net`)                                    |
| `bounded`, `tail`, `bounded_lines`, `os_name`, `LOG_RULES` (masquage)     | `prompt::bounded`, `tail`, `bounded_lines`, `os_name`, `MASK_RULE`        |
| `redact` de `src/lib/redact.ts` (Loginu), `Macros::mask` (Makeneko)       | `redact`, `createRedactor` (TS) ; `redact`, `Redactor` (Rust)             |
| `KEYED_SERVICES[p].models` / `.keysUrl` / `.keyPlaceholder` (`assist.ts`) | `knownModels(p)`, `providerInfo(p).keysUrl` / `.keyPlaceholder`           |
| `LOCAL_SERVERS`, `DEFAULT_MODELS`, `localServerOf`, `price` d'un modèle   | mêmes noms dans `@bestiaire/ai` ; prix : `formatPrice(modèle, langue)`    |
| `withoutThinking`, `withoutFence`, `promptLanguage`                       | `@bestiaire/ai`                                                           |

Transcription d'un son par le fournisseur (Inkoi, notes vocales) : `ai.transcribe(op_id, &target,
&Audio { bytes, file_name, mime }, model, language)` → `Option<Transcription>` (`None` : annulée par
`ai.cancel(op_id)`), phrases horodatées en millisecondes (`verbose_json` de l'API
`audio/transcriptions`, langue rendue en code ISO). OpenAI, modèle local et point d'accès compatible
seulement (`Provider::transcribes`, `transcribes()` en TS) ; ailleurs, `invalidInput` de sujet
`audio`. Son vide ou de plus de 25 Mo (`MAX_AUDIO`) : `invalidInput` de sujet `audioSize`, avant
tout envoi. Formulaire envoyé une fois, sans reprise. Aucun nouveau code d'erreur.

Erreurs : l'application convertit `bestiaire_ai::Error` en la sienne (`code.as_str()` pour la
clé de traduction) ou la renvoie telle quelle ; ajouter les codes absents de ses traductions
(`AI_ERROR_CODES` permet de les vérifier). Codes renommés : `providerApi` → `aiProvider`,
`commandFailed` → `processFailed`, `task` → `internal`, `aiTimeout` / `aiNetwork` (Loginu)
→ `timeout` / `network`.

Par application :

- **Gitsune** : `src-tauri/src/ai.rs` ne garde que ses consignes (commit, explications, revue
  de PR, conflits, fichiers d'assistant, hooks) ; `copilot.rs` supprimé ; dans
  `commands.rs`, `ai_stream`, `ai_key`, `ai_status`, `set_ai_key`, `ai_check`,
  `ai_local_models`, `copilot_*` passent par `Ai` (secrets : son `SecretStore` actuel).
  Différences visibles : reprises sur 429 / 529 avant d'afficher `aiBusy`, `aiContextExceeded`
  et `aiModelMissing` aussi pour Claude, OpenAI et Gemini, sujet des erreurs du local = hôte
  de l'adresse (au lieu de « modèle local »), flux coupé signalé. `src/lib/assist.ts` lit
  le catalogue du kit (prix mis en forme par `formatPrice`).
- **Loginu** : `ai.rs` (garde `explain_prompt`, `filter_prompt`, `summary_prompt`),
  `copilot.rs`, `keystore.rs` (le service `loginu` devient un `KeyringStore`), `assist.rs`
  réduit aux commandes ; `src/lib/redact.ts` remplacé par `@bestiaire/ai` (même résultat,
  testé par les mêmes cas). Différences : codes `aiTimeout` / `aiNetwork` → `timeout` /
  `network`, `promptLanguage` connaît le serbe, ordre des fournisseurs de Gitsune (Copilot
  après Gemini), plus d'`install_tls` (`ring`) : rustls de `bestiaire-net`.
- **Makeneko** : comme Loginu (`ai.rs` garde script, condition, échec, étapes ;
  `makeneko_core::keystore` → `KeyringStore`) ; `Secrets::mask` peut passer par `Redactor`
  (même règle de longueur) ; sujet de `aiDisabled` : `MAKENEKO_AI` sans parenthèses (texte
  de traduction à ajuster). Différence : la règle `local` refuse aussi la liste des modèles
  d'un point d'accès compatible. Code de connexion Copilot : son `Channel` reçoit le
  `DeviceCode` de `copilot::login`.
- **Inkoi** : `crates/bestiaire-ai` supprimé, dépendance vers le sous-module ;
  `src-tauri/src/ai.rs` et `secrets.rs` passent par `Ai` (règle du poste à décider) ; dans
  `error.rs`, le `match` sur `bestiaire_ai::ErrorCode` suit les nouveaux codes
  (`AiProvider`, `ProcessFailed`, `Internal`, `AiDisabled`, `AiKeystore`, `InvalidInput`,
  `InvalidUrl`, `Blocked`). `src/lib/ai/providers.ts` remplacé par le catalogue (noms des
  fournisseurs et des gammes à traduire dans ses fichiers de langue).
- **Baku** (panneau de conversation, MrBiggleux/baku#58) : `Ai::stream` avec `Request`
  (`messages`, `tools`), évènement `AiStreamChunk` vers l'interface, `applyEvent` et
  `replyMessage` / `toolResultsMessage` pour la conversation, `redact` / `createRedactor`
  avant l'envoi des fichiers.

### CI

Le dépôt `bestiaire` est public : la CI de l'application lit le sous-module sans jeton, que
l'application soit publique ou privée (le jeton du workflow ne sert qu'au dépôt lui-même).
Le secret `BESTIAIRE_TOKEN` peut être retiré de cette étape ; il ne reste utile que s'il sert
aussi à republier le site (droit d'écriture, README.md, « Republier quand une application sort
une release »).

```yaml
- uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
  with:
    submodules: true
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

`.github/workflows/kit.yml`, Linux seulement. Pour le moment, elle ne part que pour une release
du kit (tag `kit-v*`) ou à la demande depuis l'onglet Actions, et vérifie alors tout. Sur les PR
(bloc `pull_request` commenté dans le workflow), elle ne partait que pour une PR prête pour revue
(les brouillons sont ignorés), et seulement si les fichiers concernés avaient changé :

- **Crates Rust** (`crates/**`, `Cargo.*`, `rust-toolchain.toml`, `rustfmt.toml`) : fmt,
  clippy `-D warnings`, tests ;
- **Paquets TypeScript** (`packages/**`, `package*.json`, ESLint, Prettier) : format, lint,
  types, tests ;
- **Bibliothèque .NET** (`dotnet/**`) : `dotnet test dotnet/Bestiaire.Diagnostics.sln`
  (SDK 8 installé par `setup-dotnet`, mais le SDK le plus récent du runner compile).

Windows et macOS sont vérifiés par la CI des applications, qui compilent le kit avec le
sous-module.
