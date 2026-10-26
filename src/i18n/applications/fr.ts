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
          'GitHub, Azure DevOps, GitLab et Bitbucket : relectures, vérifications de CI, tableaux par glisser-déposer.',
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
          'Variables à portées, environnements, assertions sans code et scripts JavaScript isolés.',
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
  },
};
