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
      'Gitsune réunit l’historique, l’indexation, les conflits, les pull requests et les issues dans une interface rapide, même sur un dépôt de 50 000 commits. Git est embarqué : rien d’autre à installer.',
    points: [
      {
        titre: 'Graphe des commits',
        texte:
          'Coloré par branche, avec avatars, tags et remises ; virtualisé pour rester fluide sur des dizaines de milliers de commits.',
      },
      {
        titre: 'Indexation bloc par bloc',
        texte:
          'Fichier par fichier ou bloc par bloc, diff en ligne ou côte à côte, assistant de résolution des conflits à trois volets.',
      },
      {
        titre: 'Pull requests et issues',
        texte:
          'Pull requests GitHub, Azure DevOps et GitLab (relectures, vérifications de CI) ; issues aussi chez Bitbucket ; tableaux par glisser-déposer.',
      },
      {
        titre: 'Multi-comptes et SSH',
        texte:
          'Un compte par dépôt, jetons rangés dans le trousseau du système, génération de clés ed25519.',
      },
      {
        titre: 'Commits signés et conventionnels',
        texte:
          'Signature OpenPGP, SSH ou X.509 ; aide à la saisie des Conventional Commits, branches protégées.',
      },
      {
        titre: 'Assistants IA',
        texte:
          'Instructions, skills et agents de Claude, Copilot, Codex ou Cursor, édités et partagés avec l’équipe.',
      },
    ],
    legendes: [
      'Le graphe des commits et le détail d’un commit',
      'Les pull requests, piles de PR comprises',
    ],
    presentation: [
      'Gitsune s’adresse à ceux qui passent leurs journées dans Git : développeurs, responsables de version, équipes qui jonglent entre GitHub, Azure DevOps et GitLab. Chaque dépôt s’ouvre dans un onglet, graphe, branches et modifications sous les yeux, et l’accueil rappelle où l’on en était : ce qui reste à commiter, à tirer ou à pousser.',
      'Au quotidien, il évite les allers-retours : on indexe un bloc plutôt qu’un fichier entier, on résout un conflit sans éditeur extérieur, on suit relectures et vérifications de CI sans ouvrir le navigateur. Les gestes risqués, comme supprimer une branche protégée ou y pousser en force, demandent toujours confirmation.',
      'Rapide et local : le moteur Rust embarque Git, rien d’autre à installer, et l’interface reste fluide sur un dépôt de 50 000 commits. Les jetons dorment dans le trousseau du système. Thèmes soignés, palette de commandes, aide intégrée en français, en anglais et en serbe : un client Git qu’on a plaisir à garder ouvert.',
    ],
    fonctions: [
      {
        titre: 'L’accueil qui fait le point',
        texte:
          'L’accueil rassemble les dépôts épinglés et récents, avec leur branche, leurs fichiers modifiés et leurs commits en avance ou en retard, à côté de vos commits de la semaine et du mois.',
        puces: [
          'Espaces de travail affichés selon leur arborescence',
          'Onglets groupés, colorés et étiquetés, à la Chromium',
          'Série de jours et carte d’activité sur douze semaines',
        ],
        legende:
          'L’accueil de Gitsune : statistiques de commits, dépôts épinglés et récents, espace de travail.',
      },
      {
        titre: 'Historique et diff précis',
        texte:
          'Cherchez un commit par message, auteur ou SHA, limitez le graphe à une branche, puis ouvrez chaque fichier modifié en diff unifié ou côte à côte, avec coloration syntaxique et contexte réglable.',
        puces: [
          'Issues et pull requests liées dans le détail',
          'Navigation au clavier entre changements et fichiers',
          'Statistiques du dépôt : auteurs, activité, heures',
        ],
        legende:
          'Le diff côte à côte d’un fichier, à côté du détail d’un commit signé et de ses issues liées.',
      },
      {
        titre: 'Des commits faits avec soin',
        texte:
          'Indexez un fichier entier ou seulement certains blocs, abandonnez ceux qui n’ont rien à faire là, puis écrivez un message vérifié selon la convention du dépôt avant de commiter, ou de commiter et pousser d’un coup.',
        puces: [
          'Type Conventional Commits complété au clavier',
          'Correcteur orthographique dans les messages',
          'Amend et signature OpenPGP, SSH ou X.509',
        ],
        legende:
          'Un fichier modifié indexé bloc par bloc, avec un message de commit reconnu conforme.',
      },
      {
        titre: 'Conflits résolus sur place',
        texte:
          'Quand une fusion, un rebase ou un cherry-pick s’arrête, un bandeau l’annonce et l’assistant parcourt les conflits un à un : la nôtre, la leur, les deux ou l’origine, avec un résultat modifiable à la main.',
        puces: [
          'Continuer, passer ou annuler l’opération en cours',
          'Les deux versions, dans un ordre ou l’autre',
          'Fichier indexé dès qu’il est marqué résolu',
        ],
        legende:
          'L’assistant de résolution d’une fusion en conflit, les deux versions gardées dans le résultat.',
      },
      {
        titre: 'Issues et tableaux de l’équipe',
        texte:
          'Les issues de GitHub, GitLab, Azure Boards et Bitbucket se filtrent, se commentent et se créent sans quitter Gitsune ; les cartes de GitHub Projects, des tableaux GitLab et d’Azure Boards se déplacent par glisser-déposer.',
        puces: [
          'Filtres par état, étiquettes, « assignées à moi »',
          'Fermeture comme terminée ou non prévue',
          'Une branche créée directement pour une issue',
        ],
        legende:
          'Le tableau GitHub Projects d’un dépôt de démonstration, avec ses colonnes Todo, In progress et Done.',
      },
    ],
  },
  datanuki: {
    traduction: 'le chien viverrin',
    embleme: 'Un tanuki portant la feuille qui lui sert, dans les contes, à se métamorphoser.',
    categorie: 'Client de bases de données',
    accroche: 'Le client de bases de données rapide et élégant, l’héritier de SQL Developer.',
    description:
      'Sept moteurs derrière une même interface : feuilles SQL, plans d’exécution, conception des tables, diagrammes et modèles Entity Framework. Les mots de passe restent dans le trousseau du système.',
    points: [
      {
        titre: 'Sept moteurs, une interface',
        texte:
          'SQL Server, PostgreSQL, Oracle, MySQL, MariaDB, SQLite et DuckDB, servis par un moteur Rust.',
      },
      {
        titre: 'Feuilles SQL',
        texte:
          'Complétion selon la clause, exécution de l’instruction sous le curseur, commandes SQL*Plus, fichiers .sql dans leur encodage.',
      },
      {
        titre: 'Plans d’exécution',
        texte:
          'Normalisés et analysés, quel que soit le moteur : les opérations coûteuses sautent aux yeux.',
      },
      {
        titre: 'Conception visuelle',
        texte:
          'Tables, index, clés étrangères, contraintes et vues ; le script est produit dans le dialecte de la base.',
      },
      {
        titre: 'Diagrammes',
        texte:
          'Relations dessinées à la souris, alignement, export en PNG, en SVG ou en script de création.',
      },
      {
        titre: 'Entity Framework',
        texte: 'Modèles EDMX (EF 6) mis à jour sans perdre vos renommages, et code EF Core.',
      },
    ],
    legendes: [
      'L’accueil et les connexions',
      'Un diagramme des tables et de leurs relations',
      'Le plan d’exécution d’une requête SQL Server',
    ],
    presentation: [
      'Datanuki s’adresse à celles et ceux qui passent leurs journées dans les bases de données : développeurs, administrateurs, analystes. SQL Server au bureau, PostgreSQL sur un projet, une vieille base Oracle à maintenir, un fichier DuckDB pour une analyse rapide : tout s’ouvre dans la même fenêtre, avec les mêmes gestes, sans changer d’outil ni de réflexes.',
      'Au quotidien, il se fait oublier. Les onglets et les feuilles SQL reviennent au lancement suivant, là où on les avait laissés ; les connexions se rangent par dossier et se colorent, la production en rouge ; la grille des résultats reste fluide sur de longues listes. Et les mots de passe ne quittent jamais le trousseau du système.',
      'Son esprit : celui de SQL Developer, en plus léger et plus élégant. Un moteur Rust exécute les requêtes, l’interface soignée se pare de Darcula, Nord, Solarized ou de ses propres couleurs, et ses panneaux s’ancrent où l’on veut, comme dans Visual Studio. Elle parle français, anglais et serbe.',
    ],
    fonctions: [
      {
        titre: 'L’éditeur qui lit la requête',
        texte:
          'L’auto-complétion propose ce qui a du sens à l’endroit du curseur : les colonnes des tables jointes après WHERE ou ON, celles de la table visée après UPDATE … SET, les tables après FROM ou JOIN.',
        puces: [
          'Coloration selon le dialecte de la base',
          'Instruction à exécuter surlignée d’avance',
          'Feuilles et onglets retrouvés au lancement suivant',
        ],
        legende:
          'Feuille PostgreSQL : après WHERE, la complétion propose les colonnes de customers et de orders, au-dessus des résultats de la requête précédente.',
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
          'Script SQL*Plus sur une base Oracle de démonstration : la console affiche les PROMPT, les lignes lues et la durée de chaque instruction.',
      },
      {
        titre: 'Résultats et transactions sous contrôle',
        texte:
          'Chaque requête garde son onglet de résultat, jusqu’à vingt, pour revenir à un SELECT sans le relancer. En validation manuelle, une pastille rappelle les modifications en attente jusqu’à Valider ou Annuler.',
        puces: [
          'Export Excel (.xlsx) et CSV, toutes lignes comprises',
          'Copie d’une valeur, d’une ligne ou en INSERT',
          'Choix demandé avant de fermer ou de quitter',
        ],
        legende:
          'Base PostgreSQL de démonstration en validation manuelle : deux onglets de résultats, la pastille de transaction en attente et le menu d’export.',
      },
      {
        titre: 'Concevoir sans écrire le DDL',
        texte:
          'Les fenêtres de conception créent ou modifient tables et vues : colonnes, index, clés étrangères, contraintes CHECK. Le script est écrit dans le dialecte de la base, prêt à exécuter ou à copier dans la feuille.',
        puces: [
          'Auto-incrément traduit selon la base',
          'Limites de SQLite et DuckDB signalées d’avance',
          'Fonctions et procédures exécutées avec leurs paramètres',
        ],
        legende:
          'Modification de la table orders : une colonne et un index ajoutés, et le script PostgreSQL produit juste en dessous.',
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
      'Loginu lit vos fichiers sur place, même de plusieurs gigaoctets, reconnaît leur format et affiche les nouvelles lignes en direct. Plusieurs sources se fusionnent sur une même chronologie.',
    points: [
      {
        titre: 'Vraiment rapide',
        texte: 'Environ 150 Mo/s au chargement, une recherche sur 3 millions de lignes en 0,2 s.',
      },
      {
        titre: 'En temps réel',
        texte:
          'Seuls les octets ajoutés sont relus ; rotation et troncature détectées, dossiers suivis.',
      },
      {
        titre: 'Vues multi-sources',
        texte:
          'Fichiers fusionnés et triés par heure, filtre à ±5 s autour d’un évènement, corrélation par identifiant.',
      },
      {
        titre: 'Formats reconnus',
        texte:
          'log4j, Serilog, NLog, JSON, journald, IIS, Kubernetes, syslog, ERRORLOG de SQL Server…',
      },
      {
        titre: 'Filtres et mise en forme',
        texte:
          'Filtres par colonne, colonnes extraites par regex, mise en forme conditionnelle, signets.',
      },
      {
        titre: 'Profils et traces',
        texte: 'Flame graphs des profils CPU, traces réseau HAR et plans SQL dans la même fenêtre.',
      },
    ],
    legendes: [
      'Deux sources fusionnées sur une même chronologie',
      'Le détail d’un évènement et sa corrélation',
    ],
    presentation: [
      'Loginu s’adresse à ceux qui passent leurs journées dans les logs : développeurs, équipes d’exploitation, support. On ouvre un fichier, un dossier ou un flux reçu par le réseau, et tout s’affiche aussitôt, même pour des fichiers de plusieurs gigaoctets. Le format est reconnu tout seul, les niveaux sont harmonisés, et les nouvelles lignes arrivent pendant qu’on lit.',
      'Au quotidien, il évite de jongler entre les terminaux : les fichiers de plusieurs services se fusionnent sur une même chronologie, une requête se suit d’un service à l’autre par son identifiant, et la même fenêtre montre les traces OpenTelemetry, les profils CPU et les requêtes SQL. Les espaces de travail gardent onglets et filtres, à partager avec l’équipe.',
      'Tout se passe sur votre poste : un moteur en Rust, une interface soignée, des thèmes clairs, sombres et à contraste élevé, des raccourcis adaptés à chaque système. Les aides IA restent facultatives, éteintes par défaut. Et quand l’équipe préfère un navigateur, le serveur Loginu publie la même interface sur une machine partagée.',
    ],
    fonctions: [
      {
        titre: 'Filtrer, regrouper, marquer',
        texte:
          'Filtres par colonne, recherche plein texte ou regex surlignée, regroupement par logger, par source ou par niveau : des millions de lignes se réduisent à l’essentiel, et des signets, posés comme des points d’arrêt, permettent d’y revenir.',
        puces: [
          'Niveaux harmonisés : INFO, Information et info réunis',
          'Colonnes extraites par regex, mise en forme conditionnelle',
          'Signets colorés et annotés, gardés dans l’espace de travail',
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
          'Zoom, survol du détail, clic pour retrouver la ligne',
        ],
        legende:
          'Le panneau Trace montre la cascade d’une requête GET api/cart : trois requêtes SQL sur une ligne de temps, chemin critique entouré.',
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
          'Claude, ChatGPT, Gemini, Copilot ou un modèle local',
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
      'Makeneko décrit un build comme un arbre d’étapes, ou un diagramme, avec macros, conditions et branches. Le même projet tourne dans l’application et dans Jenkins, Bamboo ou Azure DevOps.',
    points: [
      {
        titre: 'Arbre ou diagramme',
        texte:
          'Conditions, branches « Alors » et « Sinon », sous-routines, boucles et étapes de nettoyage toujours exécutées.',
      },
      {
        titre: 'En parallèle',
        texte:
          'Tests, CodeQL et SonarQube côte à côte, ou en arrière-plan jusqu’à une étape « Attendre ».',
      },
      {
        titre: 'Des actions pour tout le cycle',
        texte:
          'MSBuild, Visual Studio, tests .NET, Git, SVN, NuGet, npm, Docker, SQL Server, signature de code…',
      },
      {
        titre: 'Déploiement',
        texte: 'PsExec, WinRM, SSH, Web Deploy, services Windows, Robocopy, FTP et SFTP.',
      },
      {
        titre: 'Secrets protégés',
        texte:
          'Coffre chiffré, Keeper, 1Password, Azure Key Vault ou AWS ; jamais une valeur secrète dans un journal.',
      },
      {
        titre: 'Intégration continue',
        texte:
          'Ligne de commande, import des projets Visual Build Pro et migration vers des pipelines natifs.',
      },
    ],
    legendes: [
      'L’arbre des étapes et un build en cours',
      'Le même build en diagramme',
      'Des étapes exécutées en parallèle',
    ],
    presentation: [
      'Makeneko s’adresse à ceux qui fabriquent des logiciels de bureau et veulent un build lisible : compiler, tester, analyser, empaqueter puis déployer, étape par étape. Chaque étape a son nom, sa condition et son comportement en cas d’échec ; on voit d’un coup d’œil ce qui va se passer, et ce qui s’est passé.',
      'Au quotidien, on construit tout le projet ou une partie, on le valide avant de lancer, on suit la sortie en direct et, quand une étape résiste, on pose un point d’arrêt pour l’examiner. Les étapes de nettoyage s’exécutent toujours, et chaque build laisse son journal.',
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
        titre: 'Des macros partout',
        texte:
          'Une valeur qui change s’écrit une fois, en %NOM%, dans n’importe quel champ, avec sa valeur développée sous les yeux. Le bouton % ouvre un sélecteur qui cherche par nom ou par valeur, portée par portée.',
        puces: [
          'Cinq portées, des temporaires aux macros système',
          'Catégories reprises de Visual Build Pro',
          'Expressions $[ … ] : dates, calculs, JSONPath',
        ],
        legende:
          'L’onglet Macros d’un projet importé de Visual Build Pro : macros rangées par catégorie, secret vide à renseigner, expression $[ split(…) ] et valeurs effectives.',
      },
      {
        titre: 'Valider avant de construire',
        texte:
          'Sans rien exécuter, la validation repère les identifiants, noms de macros et conditions invalides, les sous-routines introuvables, puis les macros fournies par personne et les secrets vides. Tout s’affiche dans le panneau Problèmes.',
        puces: [
          'Erreurs du compilateur listées une fois, avec leur étape',
          'Remarques d’import à cocher au fil des corrections',
          'Prérequis : programmes, Windows, machines joignables',
        ],
        legende:
          'Le panneau Problèmes après une validation : un secret vide à renseigner, et les remarques de l’import d’un projet Visual Build Pro, à cocher.',
      },
      {
        titre: 'Appels d’API OpenAPI',
        texte:
          'L’étape « Appel d’API » lit la documentation OpenAPI d’une API REST, celle de GitHub comprise, et propose ses opérations dans une liste, avec leurs paramètres. Les réponses JSON nourrissent ensuite macros, conditions et boucles.',
        puces: [
          'Jeton, Basic ou clé d’API, depuis une macro secrète',
          'Pages suivantes réunies, attente sur limite de débit',
          'Valeurs extraites par JSONPath, comparaison JSON',
        ],
        legende:
          'Une étape « Appel d’API » du projet d’exemple GitHub : recherche « repos/ » parmi les opérations de la documentation, avec la méthode et le résumé de chacune.',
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
      'Snapitachi vise une capture instantanée, un éditeur d’annotations complet et une bibliothèque consultable, sans jamais rien envoyer dans le cloud. Le développement de la première version est en cours.',
    points: [
      {
        titre: 'En un éclair',
        texte:
          'Moins de 150 ms entre le raccourci et la sélection, la capture aussitôt dans le presse-papiers.',
      },
      {
        titre: 'Tous les modes',
        texte:
          'Plein écran, région, fenêtre, capture différée ou répétée, plusieurs écrans à DPI différents.',
      },
      {
        titre: 'Précision au pixel',
        texte: 'Loupe, dimensions en direct, pipette et magnétisme sur les fenêtres.',
      },
      {
        titre: 'Éditeur d’annotations',
        texte: 'Flèches, formes, texte, étapes numérotées, surligneur, recadrage et floutage.',
      },
      {
        titre: 'Bibliothèque',
        texte:
          'Toutes vos captures indexées, avec miniatures et recherche sur l’application, le titre, la date.',
      },
      {
        titre: 'Rien ne sort',
        texte: 'Aucune requête réseau émise par l’application : vos captures restent chez vous.',
      },
    ],
    legendes: [],
    presentation: [
      'Snapitachi s’adresse à ceux qui capturent l’écran toute la journée : pour un ticket, une documentation, un tutoriel ou une revue de maquette. L’ambition de sa première version tient en une phrase : un raccourci, une sélection précise, et l’image est déjà dans le presse-papiers, prête à être collée.',
      'Ensuite, tout est prévu pour rester à portée de main : un éditeur pour flécher, numéroter ou flouter ce qui doit l’être, et une bibliothèque qui garde chaque capture avec l’application et la fenêtre d’où elle vient. Les captures seront de vrais fichiers, rangés dans le dossier de votre choix, jamais dans un format fermé.',
      'Snapitachi est en cours de développement, dans l’esprit de la suite : rapide d’abord, local toujours. Il est conçu pour attendre discrètement dans la zone de notification, sans consommer de processeur au repos ni émettre la moindre requête réseau. Windows, macOS et Linux X11 sont visés en entier ; sous Wayland, un mode plus simple est prévu.',
    ],
    fonctions: [
      {
        titre: 'Du raccourci au presse-papiers',
        texte:
          'Les fenêtres de sélection seront préparées à l’avance : la première version vise moins de 150 ms entre le raccourci et la sélection, puis moins de 50 ms pour que la région capturée arrive dans le presse-papiers.',
        puces: [
          'Sélection préchargée sur chaque écran',
          'Par mode : copier, enregistrer ou ouvrir l’éditeur',
          'Durée de chaque étape dans les réglages avancés',
        ],
        legende: '',
      },
      {
        titre: 'Une sélection au pixel près',
        texte:
          'Prévu pour la première version : sur l’écran figé, la région se trace, se déplace et s’ajuste au pixel près avec les flèches du clavier, aidée par une loupe, les dimensions en direct et le magnétisme sur les fenêtres.',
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
      'Galerisu importe, classe et retrouve vos photos, repère les doublons et chiffre les images sensibles. Sa base PostgreSQL est embarquée : rien à installer, et une version portable tient sur une clé USB.',
    points: [
      {
        titre: 'Import et scan',
        texte:
          'Glisser-déposer ou scan récursif d’un dossier, traité en arrière-plan, vignettes WebP.',
      },
      {
        titre: 'Doublons et images similaires',
        texte: 'Doublons exacts et images visuellement proches, repérés et regroupés.',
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
        titre: 'Chiffrement et confidentialité',
        texte: 'Images sensibles chiffrées, galerie privée et mode confidentialité en un clic.',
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
      'Le classement se fait presque seul : des règles lisent les noms de fichiers dès l’import, les doublons sont repérés et les copies fusionnées sans perdre leurs informations. Les images sensibles passent en privé et disparaissent de l’écran d’un clic, pour parcourir ses photos sans craindre un regard par-dessus l’épaule.',
      'Tout reste chez vous : la base PostgreSQL est livrée avec l’application et démarre avec elle, sans serveur à installer. La version portable emporte images, base et réglages dans un seul dossier. Quant aux fonctions IA, elles existent, mais restent éteintes tant que vous ne les activez pas, et un modèle local peut les servir.',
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
        titre: 'Doublons démasqués',
        texte:
          'Galerisu repère les copies exactes, puis regroupe les images visuellement proches grâce à une empreinte perceptuelle. Pour fusionner, vous choisissez la version à garder : elle reprend les personnes, albums et tags des copies supprimées.',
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
          'Une règle associe un motif de nom de fichier à des actions : album, personne, tag, site, note, favori ou image privée. Elle s’applique à chaque import, ou d’un clic aux photos existantes, après un aperçu de ce qui changera.',
        puces: [
          'Contient, commence par, finit par ou expression régulière',
          'Vue Fichiers : les règles qui ciblent chaque fichier',
          'IA facultative : une phrase, un brouillon de règle',
        ],
        legende: '',
      },
      {
        titre: 'Retrouver chaque photo',
        texte:
          'La galerie se filtre par personne, album, tag, site, position ou note, et défile sans à-coups grâce à ses grilles virtualisées, même sur une très grande photothèque. La visionneuse plein écran zoome et passe d’une photo à l’autre au clavier.',
        puces: [
          'Personnes avec alias, portrait et albums liés',
          'Sélection multiple : tags, albums, personnes en lot',
          'Galerie aléatoire pour redécouvrir ses photos',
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
          'Variables à portées, environnements et assertions sans code ; scripts JavaScript prévus pour la 0.3.',
      },
      {
        titre: 'Campagnes de tests',
        texte:
          'Une collection ou un dossier rejoués une ou plusieurs fois, avec un jeu de données CSV ou JSON, suivis en direct.',
      },
      {
        titre: 'Sentiers',
        texte: 'Des enchaînements de requêtes dessinés en diagramme et exécutés pas à pas.',
      },
      {
        titre: 'En ligne de commande',
        texte: 'La commande kodama pour l’intégration continue : codes de retour et rapport JUnit.',
      },
    ],
    legendes: [],
    presentation: [
      'Kodama s’adresse aux développeurs et aux testeurs qui appellent des API toute la journée et veulent garder leurs requêtes chez eux. Pas de compte à créer, pas d’espace d’équipe dans le cloud : une collection est un simple dossier, chaque requête un petit fichier YAML que Git versionne et qu’une revue de code relit sans effort.',
      'Au quotidien, on compose une requête, on l’envoie, et l’écho revient aussitôt : une feuille colorée selon le statut, la durée et un corps lisible même quand il pèse lourd. Puis on enchaîne : des assertions sans code, des campagnes rejouées sur un jeu de données, des Sentiers dessinés en diagramme, et la même collection en intégration continue.',
      'Kodama est encore en développement : le socle de la version 0.1 est complet et la v1.0 avance. Des aides IA, désactivées par défaut, expliquent une erreur ou proposent des assertions, et les valeurs des variables secrètes leur restent masquées. L’exécution des scripts JavaScript et l’introspection GraphQL sont prévues pour la 0.3.',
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
        titre: 'Visualiseur pour grosses réponses',
        texte:
          'Même une réponse de plusieurs mégaoctets reste fluide : seules les lignes visibles sont dessinées. Un filtre JSONPath ne garde que les valeurs utiles, et la chronologie détaille DNS, connexion, TLS et attente du serveur.',
        puces: [
          'Recherche, blocs repliables, chemin d’une valeur copié',
          'Aperçu des pages HTML et des images',
          'Cookies reçus et requête réellement envoyée',
        ],
        legende:
          'Une réponse de 20 000 articles filtrée par $.items[*].name : 20 000 valeurs trouvées, affichées dans le même visualiseur.',
      },
      {
        titre: 'Imports, exports et documentation',
        texte:
          'Une collection Postman, Insomnia ou Bruno, une définition OpenAPI ou un enregistrement HAR deviennent des fichiers Kodama, avec un rapport de ce qui reste à faire. Aucun secret n’est écrit en clair.',
        puces: [
          'Export OpenAPI et documentation HTML autonome',
          'Exemples de code : cURL, C#, Python, Go…',
          'Collection mise à jour depuis sa définition OpenAPI',
        ],
        legende:
          'Le rapport d’import d’une collection Postman : secrets à renseigner, OAuth2 pas encore pris en charge, scripts gardés.',
      },
    ],
  },
  kagiryu: {
    traduction: 'le dragon',
    embleme:
      'Une clé (kagi) dont l’anneau est l’œil d’un dragon, cornes couchées et écailles sur la tige.',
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
};
