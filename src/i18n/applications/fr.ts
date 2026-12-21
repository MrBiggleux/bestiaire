import type { TextesApplications } from '../../data/applications';

/** Textes des applications en français (la référence). */
export const applicationsFr: TextesApplications = {
  gitsune: {
    traduction: 'le renard',
    embleme: 'Le kitsune-men, masque de renard des fêtes japonaises.',
    categorie: 'Client Git',
    accroche:
      'Le client Git élégant et rapide : la clarté visuelle de GitKraken, l’efficacité de Fork.',
    description:
      'Gitsune réunit l’historique, l’indexation, les conflits, les pull requests et les issues dans une interface rapide, même sur des dizaines de milliers de commits. Git est embarqué : rien d’autre à installer.',
    points: [
      {
        titre: 'Graphe des commits',
        texte:
          'Coloré par branche, avec avatars, tags et remises ; chargé par pages pour rester fluide sur des dizaines de milliers de commits.',
      },
      {
        titre: 'Indexation bloc par bloc',
        texte:
          'Fichier par fichier ou bloc par bloc, diff unifié ou côte à côte avec coloration syntaxique ; lignes choisies une à une (à venir).',
      },
      {
        titre: 'Pull requests et issues',
        texte:
          'PR GitHub, Azure DevOps et GitLab avec relectures et CI ; issues et tableaux, Bitbucket compris ; relecture complète dans Gitsune (à venir).',
      },
      {
        titre: 'Multi-comptes et SSH',
        texte:
          'Un compte par dépôt, jetons rangés dans le trousseau du système, clés ed25519 ; connexion Microsoft pour Azure DevOps (à venir).',
      },
      {
        titre: 'Commits signés et encadrés',
        texte:
          'Signature OpenPGP, SSH ou X.509, Conventional Commits guidés, branches protégées et règles communes à tous vos dépôts.',
      },
      {
        titre: 'Hooks et skills d’équipe',
        texte:
          'Modèles de hooks prêts à l’emploi, sources partagées par l’équipe, instructions et skills des assistants de code éditées sur place.',
      },
    ],
    legendes: [
      'Le graphe des commits et le détail d’un commit',
      'Les pull requests, piles de PR comprises',
    ],
    presentation: [
      'Gitsune s’adresse à ceux qui passent leurs journées dans Git : développeurs, responsables de version, équipes qui jonglent entre GitHub, Azure DevOps et GitLab. Chaque dépôt s’ouvre dans un onglet, graphe, branches et modifications sous les yeux, et la vue « Mon travail » rassemble les branches à pousser et les pull requests de tous vos comptes (à venir).',
      'Au quotidien, il évite les allers-retours : on indexe un bloc plutôt qu’un fichier entier, on résout un conflit sans éditeur extérieur, on suit relectures et vérifications de CI sans ouvrir le navigateur. Les gestes risqués, comme supprimer une branche protégée ou y pousser en force, demandent toujours confirmation.',
      'Rapide et local : le moteur Rust embarque Git, rien d’autre à installer, et les jetons dorment dans le trousseau du système. Des aides IA facultatives, désactivées par défaut, proposent un message de commit ou relisent un diff, avec Claude, ChatGPT, Gemini, Copilot ou un modèle local. Thèmes soignés, contraste élevé, aide intégrée en trois langues.',
    ],
    fonctions: [
      {
        titre: 'Mon travail, tous comptes confondus',
        texte:
          'Une seule vue rassemble les branches de vos dépôts qui attendent un push, vos pull requests ouvertes et les relectures qu’on vous demande, sur GitHub, GitLab et Azure DevOps. Une PR s’ouvre directement en relecture dans son clone local.',
        puces: [
          'Push de la branche courante en un clic',
          'Nouvelles demandes de relecture notifiées',
          'Pull requests de toute une organisation, filtrées',
        ],
        legende:
          'La vue « Mon travail » : branches à pousser à gauche, pull requests de deux comptes à droite.',
      },
      {
        titre: 'Relire une PR sur place',
        texte:
          'Conversation, fils de discussion et diff de tous les fichiers s’affichent dans Gitsune. Commentez une ligne, marquez un fichier comme vu, puis terminez la revue : commenter, approuver ou demander des changements, tout part d’un bloc.',
        puces: [
          'Diff unifié ou côte à côte, en arborescence',
          'Commentaires en attente jusqu’à la fin',
          'Merge requests GitLab et PR Azure DevOps',
        ],
        legende:
          'La revue d’une pull request : le diff d’un fichier et un fil de discussion à sa ligne.',
      },
      {
        titre: 'Des commits faits avec soin',
        texte:
          'Indexez un fichier entier ou seulement certains blocs, abandonnez ceux qui n’ont rien à faire là, puis écrivez un message vérifié selon la convention du dépôt avant de commiter, ou de commiter et pousser d’un coup.',
        puces: [
          'Lignes choisies une à une dans le diff (à venir)',
          'Type Conventional Commits complété au clavier',
          'Correcteur orthographique, amend et signature',
        ],
        legende:
          'Trois lignes choisies dans le diff d’un fichier, avec un message de commit reconnu conforme.',
      },
      {
        titre: 'Blame et historique d’une ligne',
        texte:
          'Le blame montre l’auteur, le commit et l’âge de chaque bloc de lignes ; un clic ouvre la fiche du commit avec sa pull request d’origine. On remonte le temps pas à pas, jusqu’à la version qui a créé une ligne.',
        puces: [
          'Blame avant un commit, renommages suivis',
          'Historique d’un fichier, chargé par pages',
          'Lignes pas encore commitées signalées',
        ],
        legende: 'Le blame d’un fichier et la fiche d’un commit, avec sa pull request d’origine.',
      },
      {
        titre: 'Conflits résolus sur place',
        texte:
          'Quand une fusion, un rebase ou un cherry-pick s’arrête, un bandeau l’annonce et l’assistant parcourt les conflits un à un : la nôtre, la leur, les deux ou l’origine, avec un résultat modifiable à la main.',
        puces: [
          'Continuer, passer ou annuler l’opération en cours',
          'Ou un outil externe : WinMerge, Meld, KDiff3…',
          'Fichier indexé dès qu’il est marqué résolu',
        ],
        legende:
          'L’assistant de résolution d’une fusion en conflit, les deux versions gardées dans le résultat.',
      },
    ],
  },
  datanuki: {
    traduction: 'le chien viverrin',
    embleme: 'Un tanuki portant la feuille qui lui sert, dans les contes, à se métamorphoser.',
    categorie: 'Client de bases de données',
    accroche: 'Le client de bases de données rapide et élégant, l’héritier de SQL Developer.',
    description:
      'Sept moteurs et Salesforce derrière une même interface : feuilles SQL, plans d’exécution, comparaison de schémas, conception, diagrammes et Entity Framework. Les mots de passe restent dans le trousseau du système.',
    points: [
      {
        titre: 'Sept moteurs, et Salesforce',
        texte:
          'SQL Server, PostgreSQL, Oracle, MySQL, MariaDB, SQLite et DuckDB derrière un moteur Rust, plus Salesforce en lecture seule.',
      },
      {
        titre: 'Feuilles SQL',
        texte:
          'Complétion selon la clause, jointures proposées d’après les clés étrangères, snippets à compléter, fichiers .sql gardés dans leur encodage.',
      },
      {
        titre: 'Plans d’exécution',
        texte:
          'Estimés ou réels, normalisés pour chaque moteur : parcours complets, points chauds et estimations erronées sont expliqués.',
      },
      {
        titre: 'Conception et diagrammes',
        texte:
          'Tables et vues conçues sans écrire de DDL, relations tracées à la souris, export en PNG, SVG ou script.',
      },
      {
        titre: 'Connexions bien rangées',
        texte:
          'Dossiers, étiquettes et couleurs ; reprises de SQL Developer, DBeaver, DataGrip, SSMS ou pgAdmin, et vérifiées toutes d’un coup.',
      },
      {
        titre: 'Secrets au trousseau',
        texte:
          'Mots de passe et clés d’IA restent dans le trousseau du système ; le transfert vers un autre poste est chiffré.',
      },
    ],
    legendes: [
      'L’accueil et les connexions',
      'Un diagramme des tables et de leurs relations',
      'Le plan d’exécution d’une requête SQL Server',
    ],
    presentation: [
      'Datanuki s’adresse à celles et ceux qui passent leurs journées dans les bases de données : développeurs, administrateurs, analystes. SQL Server au bureau, PostgreSQL sur un projet, une vieille base Oracle à maintenir, un fichier DuckDB pour une analyse rapide, un coup d’œil aux données Salesforce : tout s’ouvre dans la même fenêtre, avec les mêmes gestes.',
      'Au quotidien, il se fait oublier. Les onglets et les feuilles reviennent au lancement suivant ; les connexions, reprises en quelques clics de l’outil d’avant, se rangent en dossiers et en étiquettes, la production en rouge. Et avant une livraison, il compare la recette à la production puis écrit le script qui les remet d’accord.',
      'Son esprit : celui de SQL Developer, en plus léger. Un moteur Rust exécute les requêtes, l’interface se pare de Darcula, Nord ou de ses propres couleurs, et ses panneaux s’ancrent comme dans Visual Studio. Des aides IA, facultatives et désactivées par défaut, écrivent ou expliquent une requête sans jamais voir les données. Datanuki parle français, anglais et serbe.',
    ],
    fonctions: [
      {
        titre: 'Comparer deux schémas',
        texte:
          'Recette contre production : Datanuki lit deux schémas en parallèle et montre ce qui diffère, des colonnes et des index jusqu’au code des vues et des routines, côte à côte. Les données se comparent aussi, ligne à ligne, par leur clé.',
        puces: [
          'Script de synchronisation relu avant exécution',
          'Index renommés et commentaires pris en compte',
          'Lignes lues en flux des deux côtés',
        ],
        legende:
          'Comparaison des bases PostgreSQL de démonstration, recette et production : la fonction order_total, différente entre A et B, affichée côte à côte.',
      },
      {
        titre: 'La grille comme un tableur',
        texte:
          'Sans toucher à la requête, les résultats se regroupent en sections dépliables, se colorent selon leurs valeurs et se totalisent en pied de colonne, sous-totaux compris. Un clic les change en graphique, ou en carte pour les géodonnées.',
        puces: [
          'Données modifiées en place, script affiché avant application',
          'Deux résultats comparés, cellules modifiées en évidence',
          'Export Excel et CSV, toutes lignes comprises',
        ],
        legende:
          'Commandes de la base PostgreSQL de démonstration groupées par pays : statuts colorés, barres de données sur le montant et sommes en pied de grille.',
      },
      {
        titre: 'Scripts Oracle façon SQL*Plus',
        texte:
          'Les scripts SQL*Plus s’exécutent tels quels : PROMPT s’affiche dans la console, les variables de substitution sont demandées quand elles manquent, et les scripts appelés par @fichier s’enchaînent avec leurs arguments.',
        puces: [
          'DEFINE, ACCEPT, VARIABLE et PRINT pris en charge',
          'SPOOL mis en forme par COLUMN et SET',
          'Erreurs de compilation PL/SQL avec ligne et colonne',
        ],
        legende:
          'Script SQL*Plus sur la base Oracle de démonstration : la console affiche les PROMPT, les requêtes avec leurs variables remplacées et la durée de chaque instruction.',
      },
      {
        titre: 'L’activité du serveur en direct',
        texte:
          'Un bouton, à côté de la cloche, montre les sessions d’un serveur ouvert : utilisateur, poste, programme, requête en cours et attente. Les sessions bloquées et celles qui les bloquent sautent aux yeux ; la liste se rafraîchit toutes les cinq secondes.',
        puces: [
          'Requête annulée ou session fermée, après confirmation',
          'Requête d’une session reprise dans une feuille',
          'PostgreSQL, SQL Server, Oracle, MySQL et MariaDB',
        ],
        legende:
          'Base SQL Server de démonstration : la session 52 bloque deux autres sessions, signalées en rouge au-dessus des résultats de la feuille.',
      },
      {
        titre: 'Du schéma à Entity Framework',
        texte:
          'Datanuki produit le modèle EDMX d’Entity Framework 6 avec ses modèles T4, ou du code EF Core comme dotnet ef dbcontext scaffold. Une mise à jour depuis la base conserve les renommages faits dans Visual Studio.',
        puces: [
          'Fonctions et procédures en méthodes du contexte',
          'Diagramme créé depuis un EDMX existant',
          'EDMX validés par Entity Framework 6 lui-même',
        ],
        legende:
          'Fenêtre Entity Framework : génération d’un EDMX avec trois fonctions et procédures cochées et les modèles T4 de Visual Studio.',
      },
    ],
  },
  loginu: {
    traduction: 'le chien',
    embleme: 'Un shiba détective qui suit la piste sous son chapeau à carreaux.',
    categorie: 'Lecteur de logs',
    accroche: 'Le lecteur de logs qui suit la piste : rapide, en temps réel et multi-sources.',
    description:
      'Loginu lit vos fichiers sur place, même de plusieurs gigaoctets, reconnaît leur format et affiche les nouvelles lignes en direct. Fichiers et flux reçus par le réseau se fusionnent sur une même chronologie.',
    points: [
      {
        titre: 'Vraiment rapide',
        texte: 'Environ 150 Mo/s au chargement, une recherche sur 3 millions de lignes en 0,2 s.',
      },
      {
        titre: 'En temps réel',
        texte:
          'Seuls les octets ajoutés sont relus ; rotation et troncature détectées, nouveaux fichiers d’un dossier suivi ajoutés.',
      },
      {
        titre: 'Vues multi-sources',
        texte:
          'Fichiers fusionnés et triés par heure, filtre à ±5 s autour d’un évènement, corrélation par identifiant.',
      },
      {
        titre: 'Formats reconnus',
        texte:
          'Une quarantaine : log4j, Serilog, NLog, JSON, journald, IIS, Kubernetes, syslog, ERRORLOG de SQL Server…',
      },
      {
        titre: 'Logs reçus par le réseau',
        texte:
          'HTTP compatible Seq, UDP, syslog et OpenTelemetry : chaque émetteur devient un flux, fusionnable avec vos fichiers.',
      },
      {
        titre: 'Filtres et mise en forme',
        texte:
          'Filtres par colonne, colonnes extraites par regex, mise en forme conditionnelle sur la ligne ou la cellule.',
      },
    ],
    legendes: [
      'Deux sources fusionnées sur une même chronologie',
      'Le détail d’un évènement et sa corrélation',
    ],
    presentation: [
      'Loginu s’adresse à ceux qui passent leurs journées dans les logs : développeurs, équipes d’exploitation, support. On ouvre un fichier, un dossier ou un flux reçu par le réseau, et tout s’affiche aussitôt, même pour des fichiers de plusieurs gigaoctets. Le format est reconnu tout seul, les niveaux sont harmonisés, et les nouvelles lignes arrivent pendant qu’on lit.',
      'Au quotidien, il évite de jongler entre les terminaux : les fichiers de plusieurs services se fusionnent sur une même chronologie, une requête se suit d’un service à l’autre par son identifiant, et la même fenêtre montre traces OpenTelemetry, profils CPU et requêtes SQL. Les panneaux s’ancrent où l’on veut, comme dans Visual Studio, et les espaces de travail se partagent avec l’équipe.',
      'Tout se passe sur votre poste : un moteur en Rust, une interface soignée, des thèmes clairs, sombres et à contraste élevé, des raccourcis adaptés à chaque système. Les aides IA restent facultatives, éteintes par défaut. Et quand l’équipe préfère un navigateur, le serveur Loginu publie la même interface sur une machine partagée.',
    ],
    fonctions: [
      {
        titre: 'Filtrer, regrouper, marquer',
        texte:
          'Recherche plein texte ou regex surlignée, regroupement par logger, par source ou par niveau : des millions de lignes se réduisent à l’essentiel, et des signets, posés comme des points d’arrêt, permettent d’y revenir d’un geste.',
        puces: [
          'Niveaux harmonisés : INFO, Information et info réunis',
          'Signets colorés et annotés, gardés dans l’espace de travail',
          'Erreurs ajoutées aux signets, parcourues sans filtrer la grille',
        ],
        legende:
          'Des logs regroupés par logger, la recherche « user= » surlignée et trois signets listés dans le panneau Signets.',
      },
      {
        titre: 'Suivre une requête',
        texte:
          'Loginu relie les évènements de plusieurs fichiers et services par leur identifiant de corrélation. Avec OpenTelemetry, le panneau Trace déroule la cascade d’une requête : spans imbriqués sur une ligne de temps, logs placés à leur instant, chemin critique en évidence.',
        puces: [
          '« Suivre cet identifiant » filtre toutes les sources',
          'Traces et logs reçus en OTLP/HTTP, un flux par service',
          'Requêtes HAR du navigateur reliées aux logs du serveur',
        ],
        legende:
          'Le panneau Trace déroule une requête POST api/payments en erreur : trois requêtes SQL sur une ligne de temps, spans en erreur hachurés.',
      },
      {
        titre: 'Voir où part le temps',
        texte:
          'Le panneau Profil cumule les spans de la période choisie, ou les piles d’un profil CPU, en flame graph et en arbre d’appels. Le profileur .NET en direct s’attache à une application sans la redémarrer ni demander de droits d’administrateur.',
        puces: [
          'Profils speedscope, Chrome trace et .cpuprofile reconnus',
          'Temps total, temps propre et nombre d’appels',
          'Endpoints : moyenne, p50, p95 et taux d’erreur',
        ],
        legende:
          'Le flame graph d’un profil CPU de démonstration : contrôleurs, services et appels SQL d’une API, largeur proportionnelle au temps.',
      },
      {
        titre: 'Du log à la base',
        texte:
          'Une requête SQL trouvée dans un log, ou envoyée par Entity Framework sans modifier l’application, s’affiche mise en forme et colorée. Loginu l’exécute sur SQL Server, PostgreSQL ou Oracle, paramètres préremplis, et montre son plan d’exécution.',
        puces: [
          'Modifications annulées par défaut (ROLLBACK)',
          'Plan estimé ou réel, opération la plus coûteuse marquée',
          'Connexions de Datanuki proposées sans rien ressaisir',
        ],
        legende:
          'Le dialogue d’exécution : requête et paramètre repris du log, plan réel PostgreSQL, opération la plus coûteuse marquée d’une flamme.',
      },
      {
        titre: 'Aides IA facultatives',
        texte:
          'Désactivées par défaut, les aides IA expliquent un évènement, traduisent une demande en langage naturel en filtres vérifiés et analysent les erreurs d’une vue : résumé, chronologie, cause probable, pistes, puis vos questions.',
        puces: [
          'Claude, ChatGPT, Gemini, Copilot, modèle local ; compatible OpenAI (à venir)',
          'Secrets masqués avant l’envoi, par défaut',
          'Clés d’API rangées dans le trousseau du système',
        ],
        legende:
          'Le panneau Analyses IA résume les erreurs et avertissements d’une vue filtrée (réponse de démonstration, sans fournisseur).',
      },
    ],
  },
  makeneko: {
    traduction: 'le chat',
    embleme: 'Un maneki-neko, le chat porte-bonheur, et sa clochette dorée.',
    categorie: 'Automatisation des builds',
    accroche:
      'L’automatisation des builds dans l’esprit de Visual Build Pro, avec une ligne de commande pour la CI.',
    description:
      'Makeneko décrit un build comme un arbre d’étapes, ou un diagramme, avec macros, conditions et branches. Le même projet tourne dans l’application, dans Jenkins, Bamboo ou Azure DevOps, ou en programme autonome.',
    points: [
      {
        titre: 'Arbre ou diagramme',
        texte:
          'Conditions, branches « Alors » et « Sinon », étapes enfants, sous-routines, boucles et étapes de nettoyage toujours exécutées.',
      },
      {
        titre: 'En parallèle',
        texte:
          'Tests, CodeQL et SonarQube côte à côte, ou en arrière-plan jusqu’à une étape « Attendre ».',
      },
      {
        titre: 'Actions pour tout le cycle',
        texte:
          'MSBuild, Visual Studio, tests .NET, Git, SVN, NuGet, npm, SQL Server, signature de code, appels d’API OpenAPI…',
      },
      {
        titre: 'Déploiement et serveurs',
        texte:
          'PsExec, WinRM, SSH, Web Deploy, IIS, services Windows, Robocopy, Docker, FTP et SFTP.',
      },
      {
        titre: 'Secrets protégés',
        texte:
          'Coffre chiffré, Keeper, 1Password, Azure Key Vault ou AWS ; jamais une valeur secrète dans un journal.',
      },
      {
        titre: 'Intégration continue',
        texte:
          'Ligne de commande : sortie en direct ou en JSON, codes de retour clairs, specs Bamboo et pipelines Azure générés.',
      },
    ],
    legendes: [
      'L’arbre des étapes et un build en cours',
      'Le même build en diagramme',
      'Des étapes exécutées en parallèle',
    ],
    presentation: [
      'Makeneko s’adresse à ceux qui fabriquent des logiciels de bureau et veulent un build lisible : compiler, tester, analyser, empaqueter puis déployer, étape par étape. Chaque étape a son nom, sa condition et son comportement en cas d’échec ; on voit d’un coup d’œil ce qui va se passer, et ce qui s’est passé.',
      'Au quotidien, on construit tout le projet ou une partie, on suit la sortie en direct et, quand une étape résiste, on pose un point d’arrêt pour l’examiner. Une fois au point, le build part sur le serveur ou devient un programme à transmettre. Des aides IA facultatives, désactivées par défaut, savent aussi écrire un script ou expliquer un échec.',
      'L’esprit reste celui de Visual Build Pro, dont les projets .bld s’ouvrent directement, mais sur Windows, macOS et Linux, avec un moteur Rust partagé par l’application et la ligne de commande : le build lancé sur votre poste est le même que celui de Jenkins, Bamboo ou Azure DevOps.',
    ],
    fonctions: [
      {
        titre: 'Un débogueur pour le build',
        texte:
          'Comme dans Visual Studio, un point d’arrêt met le build en pause avant une étape, avant même sa condition. On avance ensuite pas à pas, en entrant au besoin dans un groupe, une sous-routine ou un projet imbriqué.',
        puces: [
          'Pile d’appels jusqu’à l’étape en cours',
          'Espions : macros visibles, valeurs changées en rouge',
          'Secrets toujours masqués, même en pause',
        ],
        legende:
          'Un build en pause sur un point d’arrêt, dans une boucle : flèche sur l’étape « Comparer », et onglet Espions où les macros changées depuis la pause précédente sont en rouge.',
      },
      {
        titre: 'Un build devenu programme',
        texte:
          '« Exporter en application console » crée un programme qui lance le build d’un double-clic ou en ligne de commande, sur une machine sans Makeneko : le projet, ses sous-projets et les fichiers cités par ses étapes sont dedans.',
        puces: [
          'Mêmes options et codes de retour que makeneko run',
          'Coffre chiffré et étapes globales embarqués',
          'Export refusé tant qu’un secret reste en clair',
        ],
        legende:
          'La fenêtre « Application console » du projet Application .NET : trois fichiers embarqués (le projet, un fichier cité par une étape, un sous-projet) et la commande makeneko pack équivalente.',
      },
      {
        titre: 'Alertes et analyses de sécurité',
        texte:
          'L’étape « Notifier » prévient un canal Microsoft Teams, Slack, Discord, Google Chat ou Mattermost par webhook. Veracode et GitHub Advanced Security comptent les défauts ou alertes par sévérité et font échouer le build au seuil choisi.',
        puces: [
          'Alerte à chaque échec, depuis les étapes globales',
          'Adresse du webhook jamais écrite dans la sortie',
          'Rapport SARIF envoyé vers GitHub code scanning',
        ],
        legende:
          'Les étapes globales : une alerte Microsoft Teams appelée à chaque échec, adresse du webhook masquée, et dans la palette les analyses Veracode et GitHub Advanced Security.',
      },
      {
        titre: 'Depuis Visual Build Pro',
        texte:
          'Un projet .bld s’ouvre comme un projet Makeneko, avec un rapport d’import à cocher au fil des corrections. Les scripts VBScript de Visual Build Pro fonctionnent tels quels, et un .bld peut même rester confié à VisBuildCmd.',
        puces: [
          'Valeurs chiffrées changées en macros secrètes à renseigner',
          'Retrait des étapes repris en étapes enfants',
          'Macros et sous-routines globales importées aussi',
        ],
        legende:
          'Le rapport d’import de « Publication web.bld » : valeur chiffrée à renseigner, macro à fournir, sous-routine globale introuvable et réglages ignorés.',
      },
      {
        titre: 'Vers des pipelines natifs',
        texte:
          'Un projet devient un pipeline Azure DevOps ou un workflow GitHub Actions : chaque étape passe en tâche native quand c’est possible, sinon en script PowerShell, et en dernier recours en appel à Makeneko sur l’agent.',
        puces: [
          'Rapport : natives, scripts, à reprendre, serveur dédié',
          'VBScript traduit en PowerShell lisible',
          'Tout un dossier de .bld converti d’un coup',
        ],
        legende:
          'L’assistant de migration vers Azure DevOps : agents choisis d’après l’analyse, et rapport qui classe chaque étape et conseille un serveur dédié.',
      },
    ],
  },
  snapitachi: {
    traduction: 'la belette',
    embleme: 'Un itachi qui surgit d’une sélection en cours, pattes posées sur le cadre.',
    categorie: 'Capture d’écran',
    accroche: 'La capture d’écran avancée, rapide et élégante : l’alternative légère à SnagIt.',
    description:
      'Snapitachi vise une capture instantanée, un éditeur d’annotations complet et une bibliothèque consultable, sans jamais rien envoyer dans le cloud. La première version est en cours de développement : son socle, l’ouverture éclair de la sélection sur l’écran figé, est déjà en place et mesuré.',
    points: [
      {
        titre: 'Ouverture éclair, mesurée',
        texte:
          'Du déclenchement à l’écran figé et voilé : 57 ms sous Windows, 116 ms sous macOS, pour 150 ms visées.',
      },
      {
        titre: 'Tous les modes prévus',
        texte:
          'Plein écran, écran actif, région, fenêtre, dernière zone et capture différée, sur des écrans à DPI différents.',
      },
      {
        titre: 'Précision au pixel',
        texte:
          'Prévu : loupe, dimensions en direct, pipette et magnétisme sur les bords des fenêtres.',
      },
      {
        titre: 'Annotations non destructives',
        texte:
          'Prévu : flèches, formes, texte, étapes numérotées, surligneur, recadrage et flou, modifiables après coup.',
      },
      {
        titre: 'De vrais fichiers',
        texte:
          'Prévu : des PNG nommés selon votre modèle, et un index local pour les retrouver en quelques lettres.',
      },
      {
        titre: 'Rien ne sort',
        texte:
          'Ni compte, ni télémétrie, ni service distant : vos captures ne quittent pas votre machine.',
      },
    ],
    legendes: [],
    presentation: [
      'Snapitachi s’adresse à ceux qui capturent l’écran toute la journée : pour un ticket, une documentation, un tutoriel ou une revue de maquette. Sa première version tient en une promesse : un raccourci, une sélection précise, et l’image est déjà dans le presse-papiers, prête à être collée.',
      'Le développement a commencé par le plus difficile : la vitesse. Tout est préparé au démarrage, si bien qu’au déclenchement chaque écran est simplement figé et voilé, sans rien créer. Mesuré sur du vrai matériel sous Windows et macOS, ce socle tient déjà le budget de 150 ms. La sélection, la loupe et la pipette arrivent maintenant par-dessus.',
      'Viendront ensuite un éditeur pour flécher, numéroter ou flouter, et une bibliothèque de vrais fichiers, rangés dans le dossier de votre choix. Snapitachi attendra dans la zone de notification, sans presque rien consommer au repos ni rien envoyer sur le réseau. Windows, macOS et Linux X11 sont visés en entier ; sous Wayland, un mode plus simple est prévu.',
    ],
    fonctions: [
      {
        titre: 'Écran figé en un éclair',
        texte:
          'Déjà en place : pour chaque écran, un fond natif et un overlay transparent sont préparés dès le démarrage, et reconstruits quand un écran change. Au déclenchement, rien n’est créé : l’image est figée et voilée en 57 ms sous Windows, sur deux écrans 4K.',
        puces: [
          'Mesures et méthode publiées dans le dépôt',
          'Un clic droit annule et libère tout',
          'Prévu : presse-papiers en moins de 50 ms',
        ],
        legende: '',
      },
      {
        titre: 'Une sélection au pixel près',
        texte:
          'Prévu pour la première version : sur l’écran figé, la région se trace, se déplace et s’ajuste au pixel près au clavier, aidée par une loupe, les dimensions en direct et le magnétisme sur les fenêtres. La géométrie multi-écrans est déjà prête.',
        puces: [
          'Pipette : couleur en HEX, RGB ou HSL',
          'Mode fenêtre : un survol, puis un clic',
          'Sélection à cheval sur plusieurs écrans',
        ],
        legende: '',
      },
      {
        titre: 'Annoter sans rien abîmer',
        texte:
          'L’éditeur prévu garde l’image d’origine intacte et enregistre les annotations à part : vous pourrez rouvrir une capture des jours plus tard pour déplacer une flèche ou corriger un texte, avant d’exporter l’image finale.',
        puces: [
          'Étapes numérotées, renumérotées automatiquement',
          'Flou et pixellisation définitifs à l’export',
          'Export en fichier ou dans le presse-papiers',
        ],
        legende: '',
      },
      {
        titre: 'Des captures bien rangées',
        texte:
          'Dans la première version, chaque capture sera un vrai fichier, nommé selon votre modèle et accompagné de l’application, du titre de la fenêtre et de la date. Un index local, reconstructible à tout moment, permettra de la retrouver en quelques lettres.',
        puces: [
          'Modèle de nom : date, application, titre, compteur',
          'Métadonnées écrites aussi dans le fichier PNG',
          'Recherche plein texte, tri et filtres',
        ],
        legende: '',
      },
      {
        titre: 'Toujours à portée de main',
        texte:
          'Snapitachi est prévu pour attendre dans la zone de notification, sans fenêtre ouverte : un raccourci global par mode, une capture différée avec compte à rebours, et une ligne de commande pour les scripts.',
        puces: [
          'Fermer la fenêtre la masque, sans quitter',
          'Lancement au démarrage, déjà masqué',
          'Wayland : mode de base par le portail',
        ],
        legende: '',
      },
    ],
  },
  galerisu: {
    traduction: 'l’écureuil',
    embleme: 'Un écureuil qui amasse et range ses trésors, un tirage photo entre les pattes.',
    categorie: 'Gestion de photos',
    accroche:
      'Le gestionnaire de photos local-first : votre photothèque rangée, retrouvée, protégée.',
    description:
      'Galerisu importe, classe et retrouve vos photos, repère les doublons et chiffre les images privées. Sa base PostgreSQL est embarquée : rien à installer, et une version portable tient sur une clé USB.',
    points: [
      {
        titre: 'Vue en colonnes',
        texte:
          'Un clic montre la photo ou la fiche à droite, avec sa note et ses liens ; un double-clic l’ouvre.',
      },
      {
        titre: 'Doublons et images similaires',
        texte:
          'Copies exactes et images visuellement proches repérées, puis fusionnées sans perdre personnes, albums ni tags.',
      },
      {
        titre: 'Règles automatiques',
        texte:
          'Albums, personnes, tags ou notes attribués selon le nom du fichier, avec un aperçu avant application.',
      },
      {
        titre: 'Personnes, albums, lieux',
        texte:
          'Alias et portraits, albums, tags colorés, sites et positions géographiques, notes et favoris.',
      },
      {
        titre: 'Discrétion au quotidien',
        texte:
          'Images privées chiffrées sur le disque, galerie à part et mode confidentialité qui masque tout en un clic.',
      },
      {
        titre: 'Rien à installer',
        texte:
          'PostgreSQL embarqué, version portable : configuration, images et base dans un seul dossier.',
      },
    ],
    legendes: [],
    presentation: [
      'Galerisu est fait pour ceux dont les photos s’entassent dans des dossiers sans fin : souvenirs de famille, archives, images glanées au fil des années. Il les rassemble dans une seule photothèque, les range par personnes, albums et tags, et vous aide à retrouver celle que vous cherchez sans fouiller le disque.',
      'Le classement se fait presque seul : des règles lisent les noms de fichiers dès l’import, les doublons sont repérés et les copies fusionnées sans perdre leurs liens. Pour parcourir, la vue en colonnes montre chaque photo ou chaque album à côté de la liste, sans changer de page (à venir). Et les images privées disparaissent de l’écran d’un clic.',
      'Tout reste chez vous : la base PostgreSQL est livrée avec l’application et démarre avec elle, et la version portable emporte images, base et réglages dans un seul dossier. Les thèmes de la suite et un mode à contraste élevé sont de la partie. Les fonctions IA, facultatives, restent éteintes tant que vous ne les activez pas, et un modèle local peut les servir.',
    ],
    fonctions: [
      {
        titre: 'Importer sans attendre',
        texte:
          'Déposez des images ou désignez un dossier : Galerisu le parcourt en entier, sous-dossiers compris, en arrière-plan, et vous laisse travailler pendant ce temps. Chaque photo reçoit sa vignette WebP et passe aussitôt par vos règles automatiques.',
        puces: [
          'Progression suivie, import annulable à tout moment',
          'Fichiers déjà présents écartés dès l’import',
          'JPEG, PNG, GIF, WebP, BMP et TIFF',
        ],
        legende: '',
      },
      {
        titre: 'Retrouver chaque photo',
        texte:
          'La galerie se filtre par personne, album, tag, site, position ou note, et défile sans à-coups même sur une très grande photothèque. Dans la vue en colonnes, un album ou une personne liste ses photos, et la photo choisie s’ouvre dans une quatrième colonne (à venir).',
        puces: [
          'Note et favori modifiables dans le panneau (à venir)',
          'Colonnes redimensionnables, vue désactivable (à venir)',
          'Sélection multiple : tags, albums, personnes en lot',
        ],
        legende: '',
      },
      {
        titre: 'Doublons démasqués',
        texte:
          'Galerisu repère les copies exactes, puis regroupe les images visuellement proches grâce à une empreinte perceptuelle. Pour fusionner, vous choisissez la version à garder : elle reprend les personnes, albums, tags, sites et positions des copies supprimées.',
        puces: [
          'Seuil de ressemblance réglable au curseur',
          'Faux positifs ignorés aux analyses suivantes',
          'Doublons de personnes signalés aussi',
        ],
        legende: '',
      },
      {
        titre: 'Des règles qui classent',
        texte:
          'Une règle associe un motif de nom de fichier à des actions : album, personne, tag, site, position, note, favori ou image privée. Elle s’applique à chaque import, ou d’un clic aux photos existantes, après un aperçu de ce qui changera.',
        puces: [
          'Contient, commence par, finit par ou expression régulière',
          'Vue Fichiers : les règles qui ciblent chaque fichier',
          'IA facultative : une phrase, un brouillon de règle',
        ],
        legende: '',
      },
      {
        titre: 'Images privées, hors de vue',
        texte:
          'Une image passée en privé est chiffrée sur le disque, original et vignette, avec votre clé de chiffrement. Les images privées restent masquées tant que vous ne les déverrouillez pas : une discrétion du quotidien, pas un coffre-fort.',
        puces: [
          'Galerie privée, à part du reste',
          'Un clic pour tout masquer à nouveau',
          'Jamais envoyées aux fonctions IA',
        ],
        legende: '',
      },
    ],
  },
  kodama: {
    traduction: 'l’esprit des arbres',
    embleme: 'Une pousse à deux feuilles, d’où partent les ondes d’un écho.',
    categorie: 'Client d’API',
    accroche:
      'Appelle. L’écho répond. Le client d’API local-first : l’alternative à Postman, Insomnia et Bruno.',
    description:
      'Kodama envoie vos requêtes REST et GraphQL et vérifie leurs réponses, sans compte, sans synchronisation dans le cloud, sans télémétrie. Le développement de la première version est en cours.',
    points: [
      {
        titre: 'Ni compte ni cloud',
        texte:
          'Tout reste sur votre machine : aucune inscription, aucune synchronisation, aucune télémétrie.',
      },
      {
        titre: 'Collections en fichiers',
        texte:
          'Un fichier YAML lisible par requête, à versionner avec Git ; les secrets restent dans le trousseau du système.',
      },
      {
        titre: 'REST et GraphQL',
        texte:
          'Variables à portées, environnements, authentification jusqu’à OAuth2 avec PKCE ; scripts JavaScript et introspection GraphQL prévus pour la 0.3.',
      },
      {
        titre: 'Grosses réponses fluides',
        texte:
          'Seules les lignes visibles sont dessinées : une réponse de plusieurs mégaoctets reste fluide, filtre JSONPath et recherche compris.',
      },
      {
        titre: 'Campagnes et Sentiers',
        texte:
          'Collections rejouées sur un jeu de données CSV ou JSON, enchaînements de requêtes dessinés en diagramme et débogués pas à pas.',
      },
      {
        titre: 'En ligne de commande',
        texte:
          'La commande kodama pour l’intégration continue : mêmes collections, campagnes et Sentiers, codes de retour, rapports JUnit et HTML.',
      },
    ],
    legendes: [],
    presentation: [
      'Kodama s’adresse aux développeurs et aux testeurs qui appellent des API toute la journée et veulent garder leurs requêtes chez eux. Pas de compte à créer, pas d’espace d’équipe dans le cloud : une collection est un simple dossier, chaque requête un petit fichier YAML que Git versionne et qu’une revue de code relit sans effort.',
      'Au quotidien, on compose une requête, on l’envoie, et l’écho revient aussitôt : une feuille colorée selon le statut, la durée et un corps lisible même quand il pèse lourd. Puis on enchaîne : des assertions sans code, des campagnes rejouées sur un jeu de données, des Sentiers dessinés en diagramme, et la même collection en intégration continue.',
      'Kodama est encore en développement : le socle de la 0.1 est complet, les Sentiers sont là, et OAuth2, proxy, certificats et cookies viennent d’arriver. Des aides IA facultatives, désactivées par défaut, expliquent une erreur ou proposent des assertions, sans jamais voir la valeur d’une variable secrète. Scripts JavaScript et introspection GraphQL sont prévus pour la 0.3.',
    ],
    fonctions: [
      {
        titre: 'Sentiers dessinés et débogués',
        texte:
          'Un Sentier enchaîne des requêtes : une étape reprend le jeton reçu par la précédente, choisit une branche ou boucle sur une liste. On le compose en diagramme, puis on l’inspecte étape par étape, points d’arrêt compris.',
        puces: [
          'Conditions, boucles, pauses, journal et sous-Sentiers',
          'Pile et variables en direct pendant une pause',
          'Fichier .trail.yml lisible, lancé aussi en CLI',
        ],
        legende:
          'Le Sentier « Inscription d’un administrateur » après son exécution : neuf étapes réussies, et l’inspection de l’étape detail.',
      },
      {
        titre: 'Campagnes enregistrées et comparées',
        texte:
          'Rejouez des dossiers ou des requêtes, une fois par ligne d’un fichier CSV ou JSON. La campagne s’enregistre avec la collection, et chaque passage se compare au précédent : nouveaux échecs, requêtes qui ralentissent.',
        puces: [
          'Fichier .campaign.yml versionné avec la collection',
          'Rapports HTML autonome et JUnit',
          'Même campagne en ligne de commande',
        ],
        legende:
          'Deux passages de la campagne « Recette des utilisateurs » comparés : réussites, échecs, durée et envois disparus.',
      },
      {
        titre: 'Tests sans écrire de code',
        texte:
          'Chaque requête porte ses assertions : statut, durée, en-tête, champ JSONPath ou schéma JSON. Elles sont vérifiées à chaque envoi, et les valeurs reprises de la réponse alimentent les requêtes suivantes, comme un jeton de connexion.',
        puces: [
          'Égale, contient, expression régulière, longueur, type…',
          'Schéma JSON : chaque écart avec son chemin',
          'Jeton repris de la réponse, gardé masqué',
        ],
        legende:
          '« Créer un utilisateur » : trois assertions réussies, dont le schéma JSON, et l’identifiant repris de la réponse.',
      },
      {
        titre: 'OAuth2, proxy et cookies',
        texte:
          'Kodama obtient lui-même les jetons OAuth2, par code d’autorisation avec PKCE ou client credentials, les garde au trousseau et les rafraîchit avant leur expiration. Proxy, autorités d’entreprise et certificats clients se règlent une fois pour le poste.',
        puces: [
          'Proxy du système, manuel ou SOCKS5, avec exclusions',
          'Certificats clients PEM ou PKCS#12 (mTLS)',
          'Un bocal à cookies par environnement, modifiable',
        ],
        legende:
          '« Lister les utilisateurs » en OAuth2 avec PKCE : jeton valable, rafraîchi automatiquement, et la requête envoyée, jeton et cookie masqués.',
      },
      {
        titre: 'Imports, exports et documentation',
        texte:
          'Une collection Postman, Insomnia ou Bruno (OAuth2 compris), une définition OpenAPI ou un enregistrement HAR deviennent des fichiers Kodama, avec un rapport de ce qui reste à faire. Aucun secret n’est écrit en clair.',
        puces: [
          'Export OpenAPI et documentation HTML autonome',
          'Exemples de code : cURL, C#, Python, Go…',
          'Collection mise à jour depuis sa définition OpenAPI',
        ],
        legende:
          'Le rapport d’import d’une collection Postman : secrets à renseigner, dont celui du client OAuth2, et scripts gardés pour la 0.3.',
      },
    ],
  },
  kagiryu: {
    traduction: 'le dragon',
    embleme: 'Un petit dragon (ryū) couleur jade qui serre dans ses pattes une clé (kagi).',
    categorie: 'Gestionnaire de mots de passe',
    accroche:
      'Vos secrets sous la garde du dragon. Le gestionnaire de mots de passe local-first, sans compte ni cloud.',
    description:
      'Kagiryu range mots de passe, secrets et notes sécurisées dans un coffre chiffré qui reste sur votre machine : ni compte, ni synchronisation dans le cloud, ni télémétrie. Le développement de la première version est en cours.',
    points: [
      {
        titre: 'Ni compte ni cloud',
        texte:
          'Un fichier de coffre sur votre machine : aucune inscription, aucune synchronisation, aucune télémétrie.',
      },
      {
        titre: 'Chiffrement authentifié',
        texte:
          'Clé tirée du mot de passe maître par Argon2id, coffre chiffré et authentifié par XChaCha20-Poly1305.',
      },
      {
        titre: 'Verrouillage automatique',
        texte:
          'Le coffre se referme après un temps d’inactivité, au verrouillage de l’écran et à la mise en veille.',
      },
      {
        titre: 'Sept types de fiches',
        texte:
          'Identifiants, notes sécurisées, cartes, identités, clés SSH, identifiants d’API et licences ; champs personnalisés, dossiers, étiquettes, favoris et corbeille.',
      },
      {
        titre: 'Générateur',
        texte:
          'Mots de passe et phrases de passe générés à la demande ; la copie s’efface d’elle-même du presse-papiers.',
      },
      {
        titre: 'Accessible',
        texte:
          'Thèmes à fort contraste, focus bien visible, mouvement réduit et taille du texte réglable ; en français, en anglais et en serbe.',
      },
    ],
    legendes: [],
    presentation: [
      'Kagiryu s’adresse à ceux qui veulent garder leurs mots de passe chez eux, sans abonnement ni serveur à qui faire confiance. Le coffre est un simple fichier, chiffré et authentifié : le mot de passe maître ne quitte jamais votre machine, et sans lui le fichier reste illisible.',
      'Au quotidien, tout passe par le clavier : une recherche instantanée, une palette de commandes, trois volets que l’on redimensionne ou replie. On copie un mot de passe ou un code à usage unique d’un geste, et le presse-papiers s’efface tout seul peu après.',
      'Kagiryu est encore en développement : la version 0.2 réunira tout ce qu’il faut pour s’en servir chaque jour. Les secrets restent dans le moteur Rust, et l’interface ne reçoit une valeur que lorsque vous la révélez. La biométrie, l’analyse de la santé des mots de passe, les pièces jointes, les passkeys, l’extension de navigateur et la synchronisation viendront plus tard.',
    ],
    fonctions: [
      {
        titre: 'Tout au clavier',
        texte:
          'La recherche réagit dès la première lettre, et la palette de commandes lance n’importe quelle action sans lâcher le clavier. Dossiers et étiquettes dans un volet, la liste dans le deuxième, la fiche dans le troisième : chacun se redimensionne ou se replie.',
        puces: ['Recherche instantanée', 'Palette de commandes', 'Navigation complète au clavier'],
        legende: '',
      },
      {
        titre: 'Codes à usage unique intégrés',
        texte:
          'Ajoutez un code TOTP à une fiche depuis son adresse otpauth:// ou depuis l’image de son QR code : Kagiryu affiche le code et le temps qu’il lui reste, et le copie d’un geste.',
        puces: [
          'Adresse otpauth:// ou image d’un QR code',
          'Compte à rebours jusqu’au code suivant',
          'Copie effacée automatiquement du presse-papiers',
        ],
        legende: '',
      },
      {
        titre: 'Le presse-papiers sous contrôle',
        texte:
          'La copie se fait dans le moteur Rust : le secret ne passe pas par l’interface, et le presse-papiers s’efface après un délai. Un mot de passe ne s’affiche que si vous le demandez.',
        puces: [
          'Effacement automatique du presse-papiers',
          'Secret affiché seulement à la demande',
          'Générateur de mots de passe et de phrases de passe',
        ],
        legende: '',
      },
      {
        titre: 'Quitter son ancien gestionnaire',
        texte:
          'Importez l’export JSON de Bitwarden ou le fichier CSV d’un navigateur, et retrouvez vos fiches. Pour sauvegarder ou changer de machine, l’export chiffré emporte tout le coffre.',
        puces: [
          'Bitwarden (JSON), navigateurs et CSV générique',
          'Export chiffré, à réimporter',
          'Export en clair, après avertissement',
        ],
        legende: '',
      },
      {
        titre: 'Sauvegardes et rotation des clés',
        texte:
          'Kagiryu garde des sauvegardes chiffrées de votre coffre et sait renouveler ses clés de chiffrement. Le manifeste du coffre est authentifié : une altération du fichier est détectée.',
        puces: [
          'Sauvegardes chiffrées gérées par l’application',
          'Rotation des clés du coffre',
          'Manifeste authentifié',
        ],
        legende: '',
      },
    ],
  },
  inkoi: {
    traduction: 'la carpe',
    embleme:
      'Une carpe kōhaku (koi) enroulée en ensō, le cercle tracé d’un seul coup de pinceau, autour d’une goutte d’encre (ink).',
    categorie: 'Notes et documents',
    accroche: 'Notes, documents, carnets et projets au même endroit. Local-first, sans abonnement.',
    description:
      'Inkoi réunit des documents à blocs, des carnets manuscrits au stylet, des bases de données, un tableur, des diagrammes et des tableaux de bord. Vos pages restent sur votre appareil, dans une base SQLite. Le développement de la première version est en cours.',
    points: [
      {
        titre: 'Documents à blocs',
        texte:
          'Menu « / », titres et blocs dépliants, encadrés, colonnes, tableaux, équations, code, liens entre pages et rétroliens.',
      },
      {
        titre: 'Carnets au stylet',
        texte:
          'Encre sensible à la pression, papiers variés, lasso, gomme par tracé ou par zone, formes reconnues et rejet de la paume.',
      },
      {
        titre: 'Bases de données',
        texte:
          'Propriétés typées, formules, relations et cumuls ; vues tableau, kanban, calendrier, chronologie, galerie, liste et formulaire.',
      },
      {
        titre: 'Local-first',
        texte:
          'Vos pages restent dans une base SQLite sur l’appareil, avec une sauvegarde avant chaque mise à jour du format et une archive ZIP lisible de toutes vos données.',
      },
      {
        titre: 'Synchronisation chiffrée',
        texte:
          'Chiffrée de bout en bout, par un dossier que vous synchronisez déjà (OneDrive, Google Drive, NAS, Syncthing…) : ni serveur ni compte.',
      },
      {
        titre: 'IA à votre main',
        texte:
          'Désactivée par défaut, avec votre clé (Claude, OpenAI, Gemini), votre abonnement GitHub Copilot ou un modèle local ; seul le contenu choisi est envoyé.',
      },
    ],
    legendes: [
      'L’accueil : salutation, page du jour, tâches du jour et pages récentes.',
      'Un projet en kanban : colonnes, étiquettes et groupes repliables.',
      'Une carte mentale, construite au clavier.',
    ],
    presentation: [
      'Inkoi rassemble dans une seule application ce que l’on trouve d’habitude dans plusieurs : des pages et des documents à blocs, des carnets écrits au stylet, des bases de données, un tableur avec formules, des tâches avec rappels et des diagrammes.',
      'Tout reste sur votre appareil. Les pages vivent dans une base SQLite, et la synchronisation passe par un dossier que vous synchronisez déjà, chiffrée de bout en bout, sans serveur à qui faire confiance. L’IA est désactivée par défaut et ne reçoit que ce que vous lui confiez.',
      'Inkoi est encore en développement, avant sa première version publiée. Il s’appelait Notylus jusqu’en novembre 2026.',
    ],
    fonctions: [
      {
        titre: 'Écrire un livre',
        texte:
          'Un livre réunit ses parties dans l’arbre des pages : couverture, page de titre, chapitres, index. Le plan se réordonne, chaque partie compte ses mots, et des objectifs d’écriture suivent le livre et la journée.',
        puces: [
          'Plan réordonnable, filtre et sélection multiple',
          'Compteur de mots et objectifs d’écriture',
          'Mode lecture de tout le livre',
        ],
        legende: 'Le plan d’un livre, avec les mots de chaque partie et l’objectif d’écriture.',
      },
      {
        titre: 'Tableaux de bord',
        texte:
          'Des widgets sur une grille de 12 colonnes, déplacés et redimensionnés à la souris, au doigt ou au clavier : indicateurs, graphiques, listes et notes, calculés par le cœur sur les bases de l’espace.',
        puces: [
          'Grille de 12 colonnes, utilisable au clavier',
          'Indicateurs, graphiques, listes et notes',
          'Lignes de chaque base lues une seule fois',
        ],
        legende: 'Un tableau de bord commercial : indicateurs et graphiques tirés d’une base.',
      },
      {
        titre: 'Chronologie de projet',
        texte:
          'La vue chronologie d’une base, façon Gantt : barres à glisser et à étirer, jalons, avancement, regroupement par phase et dépendances fléchées qui décalent les tâches suivantes.',
        puces: [
          'Barres à glisser et à étirer',
          'Jalons et avancement',
          'Dépendances qui décalent les tâches suivantes',
        ],
        legende: 'Le planning d’un lancement, regroupé par phase.',
      },
      {
        titre: 'Diagrammes',
        texte:
          'Organigrammes et logigrammes façon Visio ou draw.io, avec une bibliothèque de 148 formes en 10 catégories : général, flèches, logigramme, BPMN, UML, entité-relation, réseau, maquettes…',
        puces: [
          'Bibliothèque de 148 formes',
          'Cartes mentales et tableaux blancs',
          'Export en image',
        ],
        legende: 'Une architecture applicative dessinée avec la bibliothèque de formes.',
      },
      {
        titre: 'Livre de recettes',
        texte:
          'Un modèle prêt à servir : chaque recette a ses ingrédients et ses étapes, la galerie se filtre, la liste de courses se compose d’elle-même, et un mode « en cuisine » garde l’écran lisible pendant qu’on cuisine.',
        puces: ['Galerie des recettes, filtres et vues', 'Liste de courses', 'Mode « en cuisine »'],
        legende: 'Le livre de recettes en galerie.',
      },
    ],
  },
  baku: {
    traduction: 'le dévoreur de cauchemars',
    embleme: 'Un baku tout rond et ensommeillé, à la courte trompe, sous un croissant de lune.',
    categorie: 'Environnement de développement',
    accroche:
      'Le yōkai qui dévore les cauchemars. Ici, il dévore les bugs : l’IDE libre et local pour .NET et le Web.',
    description:
      'Baku est un environnement de développement rapide pour C#, ASP.NET, Angular, React et TypeScript, sans abonnement, sans compte, sans télémétrie. Le développement de la première version est en cours.',
    points: [
      {
        titre: 'Gratuit et local',
        texte:
          'Ni abonnement, ni compte, ni télémétrie : espaces de travail, réglages et disposition des panneaux restent sur votre machine.',
      },
      {
        titre: 'C# et TypeScript complets',
        texte:
          'Le serveur de langage Roslyn pour C#, celui de TypeScript pour le Web et Angular : complétion, infobulles, diagnostics, actions de code et renommage.',
      },
      {
        titre: 'Débogage .NET et Web',
        texte:
          'Applications .NET avec netcoredbg, Node.js et le navigateur avec vscode-js-debug, deux débogueurs libres ; sessions composées et attachement à un processus.',
      },
      {
        titre: 'Tests et couverture',
        texte:
          'xUnit, NUnit et MSTest, Vitest, Jest, Karma et Playwright dans un même panneau, lancés ou débogués, avec la couverture des lignes et des branches.',
      },
      {
        titre: 'Git, sans le reste',
        texte:
          'État des fichiers, blame, historique d’un fichier et branche extraite ; commits, fusions et dépôts distants restent dans Gitsune, ouvert d’un clic.',
      },
      {
        titre: 'IA facultative',
        texte:
          'Un assistant qui parle de votre code avec le fournisseur de votre choix, désactivé par défaut : rien n’est envoyé tant que vous ne l’activez pas.',
      },
    ],
    legendes: [
      'Un composant Angular ouvert dans l’éditeur, à côté de la solution Contoso.Shop dans l’explorateur.',
      'La complétion C# de Roslyn dans un contrôleur ASP.NET Core, avec la documentation de la méthode choisie.',
      'Le gestionnaire NuGet de la solution : un paquet, ses versions et les projets qui l’utilisent.',
    ],
    presentation: [
      'Baku s’adresse aux développeurs .NET et Web qui veulent un environnement complet sans abonnement ni compte : une solution Visual Studio, un projet Angular ou un simple dossier s’ouvre dans son onglet, avec l’explorateur de solution, les dépendances lues par MSBuild, NuGet, le terminal et les tâches.',
      'Au quotidien, on écrit avec l’aide des serveurs de langage de C# et de TypeScript, on génère, on lance le projet de démarrage avec ses jeux d’arguments, on débogue et on relance les tests en échec. Les outils plus lourds, profileur, Entity Framework ou couverture, ne se chargent qu’à la demande : le démarrage reste rapide.',
      'Baku est encore en développement : il n’a pas encore de version publiée. Il fait partie de la suite Bestiaire : Git est confié à Gitsune, et les connecteurs Jira, Confluence et GitHub sont partagés avec les autres applications.',
    ],
    fonctions: [
      {
        titre: 'Débogage pas à pas',
        texte:
          'Lancez le projet de démarrage sous le débogueur, ou attachez-vous à un processus en cours. Points d’arrêt, variables, pile des appels et sortie de l’application restent sous les yeux, et les configurations de lancement se partagent avec l’équipe.',
        puces: [
          'Points d’arrêt conditionnels et points de journalisation',
          'Paramètres des exceptions et « Uniquement mon code »',
          'Fichier .baku/launch.json à valider avec le code',
        ],
        legende:
          'Une session arrêtée dans OrdersController : variables locales, pile des appels et sortie de l’API.',
      },
      {
        titre: 'Tous les tests dans un panneau',
        texte:
          'Les tests de l’espace de travail en arbre, du projet jusqu’aux cas d’un test paramétré, avec leur état et leur durée. On lance ou on débogue un test, un groupe ou tout un projet, et un échec montre son message, les valeurs comparées et sa pile.',
        puces: [
          'xUnit, NUnit, MSTest, Vitest, Jest, Karma, Playwright',
          'Théories, TestCase et DataRow détaillés',
          'Lancer et déboguer depuis l’éditeur',
        ],
        legende:
          'Le panneau Tests : Total_sums_the_lines en échec, avec la valeur attendue, la valeur obtenue et la pile.',
      },
      {
        titre: 'Couverture du code',
        texte:
          'Lancez des tests avec la couverture : chaque fichier montre ses lignes et ses branches couvertes, et l’éditeur les colore. Baku utilise le collecteur que le projet a déjà, sans jamais lui ajouter de paquet.',
        puces: [
          'Lignes et branches, par projet et par fichier',
          'Couverture des lignes modifiées sur la branche',
          'Couleurs dans la marge de l’éditeur',
        ],
        legende:
          'Le panneau Couverture après les tests de Contoso.Shop : lignes et branches couvertes, fichier par fichier.',
      },
      {
        titre: 'Entity Framework',
        texte:
          'Le panneau Entity Framework liste les DbContext, leurs entités et leurs migrations, pour EF Core 6 et suivants comme pour EF6. Le modèle se dessine en diagramme, et la génération depuis une base garde la chaîne de connexion hors de la ligne de commande.',
        puces: [
          'Diagramme des entités, positions enregistrées',
          'Migrations ajoutées, appliquées ou retirées',
          'Fichiers .edmx compris',
        ],
        legende: 'Le diagramme du ShopDbContext : entités, propriétés et relations.',
      },
      {
        titre: 'Profileur .NET',
        texte:
          'Choisissez une application .NET en cours : le profileur enregistre où passe son temps processeur, suit sa mémoire et montre chaque requête HTTP avec ses commandes SQL et ses appels sortants, sans modifier l’application.',
        puces: [
          'Graphe de flammes, arbre d’appels et points chauds',
          'Requêtes ASP.NET Core en direct, SQL compris',
          'Analyse du profil par l’IA, sur demande',
        ],
        legende:
          'Le profileur processeur sur l’API Contoso.Shop : le graphe de flammes de trois secondes d’enregistrement.',
      },
    ],
  },
};
