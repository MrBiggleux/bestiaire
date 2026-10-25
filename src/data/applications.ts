/**
 * Catalogue de la suite : une entrée par application, dans l'ordre d'affichage.
 *
 * Les couleurs de chaque application (le dégradé de fond de son icône) ne sont pas ici mais
 * dans src/styles/themes.css (`[data-app='gitsune']`) : jamais de couleur en dur hors des
 * feuilles de thème.
 *
 * Nouvelle application : son entrée ici, son icône dans public/apps/<id>.svg, ses couleurs
 * dans themes.css, et un dossier public/telechargements/<id>/ pour ses installateurs.
 */
import type { Systeme } from '../lib/telechargements';

export type AppId = 'gitsune' | 'datanuki' | 'loginu' | 'makeneko' | 'snapitachi' | 'galerisu';

/** Nom d'une icône de src/components/IconePoint.tsx. */
export type IconePoint =
  | 'branches'
  | 'blocs'
  | 'pull-request'
  | 'cle'
  | 'signature'
  | 'ia'
  | 'base'
  | 'feuille'
  | 'plan'
  | 'conception'
  | 'diagramme'
  | 'entites'
  | 'rapide'
  | 'direct'
  | 'sources'
  | 'formats'
  | 'filtres'
  | 'profil'
  | 'arbre'
  | 'parallele'
  | 'outils'
  | 'deploiement'
  | 'coffre'
  | 'ci'
  | 'capture'
  | 'modes'
  | 'loupe'
  | 'editeur'
  | 'bibliotheque'
  | 'hors-ligne'
  | 'import'
  | 'doublons'
  | 'regles'
  | 'personnes'
  | 'chiffrement'
  | 'portable';

export interface PointFort {
  icone: IconePoint;
  titre: string;
  texte: string;
}

export interface Capture {
  /** Fichier de public/captures/. */
  fichier: string;
  legende: string;
}

export interface Application {
  id: AppId;
  nom: string;
  /** Le mot technique et l'animal qui forment le nom. */
  mot: string;
  animal: string;
  kanji: string;
  traduction: string;
  /** Ce que montre l'icône. */
  embleme: string;
  categorie: string;
  accroche: string;
  description: string;
  points: PointFort[];
  plateformes: Systeme[];
  statut: 'disponible' | 'developpement';
  captures: Capture[];
}

export const APPLICATIONS: Application[] = [
  {
    id: 'gitsune',
    nom: 'Gitsune',
    mot: 'Git',
    animal: 'kitsune',
    kanji: '狐',
    traduction: 'le renard',
    embleme: 'Le kitsune-men, masque de renard des fêtes japonaises.',
    categorie: 'Client Git',
    accroche:
      'Le client Git élégant et rapide : la clarté visuelle de GitKraken, l’efficacité de Fork.',
    description:
      'Gitsune réunit l’historique, l’indexation, les conflits, les pull requests et les issues dans une interface rapide, même sur un dépôt de 50 000 commits. Git est embarqué : rien d’autre à installer.',
    points: [
      {
        icone: 'branches',
        titre: 'Graphe des commits',
        texte:
          'Coloré par branche, avec avatars, tags et remises ; virtualisé pour rester fluide sur des dizaines de milliers de commits.',
      },
      {
        icone: 'blocs',
        titre: 'Indexation bloc par bloc',
        texte:
          'Fichier par fichier ou bloc par bloc, diff en ligne ou côte à côte, assistant de résolution des conflits à trois volets.',
      },
      {
        icone: 'pull-request',
        titre: 'Pull requests et issues',
        texte:
          'GitHub, Azure DevOps, GitLab et Bitbucket : relectures, vérifications de CI, tableaux par glisser-déposer.',
      },
      {
        icone: 'cle',
        titre: 'Multi-comptes et SSH',
        texte:
          'Un compte par dépôt, jetons rangés dans le trousseau du système, génération de clés ed25519.',
      },
      {
        icone: 'signature',
        titre: 'Commits signés et conventionnels',
        texte:
          'Signature OpenPGP, SSH ou X.509 ; aide à la saisie des Conventional Commits, branches protégées.',
      },
      {
        icone: 'ia',
        titre: 'Assistants IA',
        texte:
          'Instructions, skills et agents de Claude, Copilot, Codex ou Cursor, édités et partagés avec l’équipe.',
      },
    ],
    plateformes: ['windows', 'macos', 'linux'],
    statut: 'disponible',
    captures: [
      { fichier: 'gitsune-graphe.webp', legende: 'Le graphe des commits et le détail d’un commit' },
      {
        fichier: 'gitsune-pull-requests.webp',
        legende: 'Les pull requests, piles de PR comprises',
      },
    ],
  },
  {
    id: 'datanuki',
    nom: 'Datanuki',
    mot: 'data',
    animal: 'tanuki',
    kanji: '狸',
    traduction: 'le chien viverrin',
    embleme: 'Un tanuki portant la feuille qui lui sert, dans les contes, à se métamorphoser.',
    categorie: 'Client de bases de données',
    accroche: 'Le client de bases de données rapide et élégant, l’héritier de SQL Developer.',
    description:
      'Sept moteurs derrière une même interface : feuilles SQL, plans d’exécution, conception des tables, diagrammes et modèles Entity Framework. Les mots de passe restent dans le trousseau du système.',
    points: [
      {
        icone: 'base',
        titre: 'Sept moteurs, une interface',
        texte:
          'SQL Server, PostgreSQL, Oracle, MySQL, MariaDB, SQLite et DuckDB, servis par un moteur Rust.',
      },
      {
        icone: 'feuille',
        titre: 'Feuilles SQL',
        texte:
          'Complétion selon la clause, exécution de l’instruction sous le curseur, commandes SQL*Plus, fichiers .sql dans leur encodage.',
      },
      {
        icone: 'plan',
        titre: 'Plans d’exécution',
        texte:
          'Normalisés et analysés, quel que soit le moteur : les opérations coûteuses sautent aux yeux.',
      },
      {
        icone: 'conception',
        titre: 'Conception visuelle',
        texte:
          'Tables, index, clés étrangères, contraintes et vues ; le script est produit dans le dialecte de la base.',
      },
      {
        icone: 'diagramme',
        titre: 'Diagrammes',
        texte:
          'Relations dessinées à la souris, alignement, export en PNG, en SVG ou en script de création.',
      },
      {
        icone: 'entites',
        titre: 'Entity Framework',
        texte: 'Modèles EDMX (EF 6) mis à jour sans perdre vos renommages, et code EF Core.',
      },
    ],
    plateformes: ['windows', 'macos', 'linux'],
    statut: 'disponible',
    captures: [
      { fichier: 'datanuki-accueil.webp', legende: 'L’accueil et les connexions' },
      {
        fichier: 'datanuki-diagramme.webp',
        legende: 'Un diagramme des tables et de leurs relations',
      },
      { fichier: 'datanuki-plan.webp', legende: 'Le plan d’exécution d’une requête SQL Server' },
    ],
  },
  {
    id: 'loginu',
    nom: 'Loginu',
    mot: 'log',
    animal: 'inu',
    kanji: '犬',
    traduction: 'le chien',
    embleme: 'Un shiba détective qui suit la piste sous son chapeau à carreaux.',
    categorie: 'Lecteur de logs',
    accroche: 'Le lecteur de logs qui suit la piste : rapide, en temps réel et multi-sources.',
    description:
      'Loginu lit vos fichiers sur place, même de plusieurs gigaoctets, reconnaît leur format et affiche les nouvelles lignes en direct. Plusieurs sources se fusionnent sur une même chronologie.',
    points: [
      {
        icone: 'rapide',
        titre: 'Vraiment rapide',
        texte: 'Environ 150 Mo/s au chargement, une recherche sur 3 millions de lignes en 0,2 s.',
      },
      {
        icone: 'direct',
        titre: 'En temps réel',
        texte:
          'Seuls les octets ajoutés sont relus ; rotation et troncature détectées, dossiers suivis.',
      },
      {
        icone: 'sources',
        titre: 'Vues multi-sources',
        texte:
          'Fichiers fusionnés et triés par heure, filtre à ±5 s autour d’un évènement, corrélation par identifiant.',
      },
      {
        icone: 'formats',
        titre: 'Formats reconnus',
        texte:
          'log4j, Serilog, NLog, JSON, journald, IIS, Kubernetes, syslog, ERRORLOG de SQL Server…',
      },
      {
        icone: 'filtres',
        titre: 'Filtres et mise en forme',
        texte:
          'Filtres par colonne, colonnes extraites par regex, mise en forme conditionnelle, signets.',
      },
      {
        icone: 'profil',
        titre: 'Profils et traces',
        texte: 'Flame graphs des profils CPU, traces réseau HAR et plans SQL dans la même fenêtre.',
      },
    ],
    plateformes: ['windows', 'macos', 'linux'],
    statut: 'disponible',
    captures: [
      {
        fichier: 'loginu-vue-multi-sources.webp',
        legende: 'Deux sources fusionnées sur une même chronologie',
      },
      { fichier: 'loginu-detail.webp', legende: 'Le détail d’un évènement et sa corrélation' },
    ],
  },
  {
    id: 'makeneko',
    nom: 'Makeneko',
    mot: 'make',
    animal: 'neko',
    kanji: '猫',
    traduction: 'le chat',
    embleme: 'Un maneki-neko, le chat porte-bonheur, et sa clochette dorée.',
    categorie: 'Automatisation des builds',
    accroche:
      'L’automatisation des builds dans l’esprit de Visual Build Pro, avec une ligne de commande pour la CI.',
    description:
      'Makeneko décrit un build comme un arbre d’étapes, ou un diagramme, avec macros, conditions et branches. Le même projet tourne dans l’application et dans Jenkins, Bamboo ou Azure DevOps.',
    points: [
      {
        icone: 'arbre',
        titre: 'Arbre ou diagramme',
        texte:
          'Conditions, branches « Alors » et « Sinon », sous-routines, boucles et étapes de nettoyage toujours exécutées.',
      },
      {
        icone: 'parallele',
        titre: 'En parallèle',
        texte:
          'Tests, CodeQL et SonarQube côte à côte, ou en arrière-plan jusqu’à une étape « Attendre ».',
      },
      {
        icone: 'outils',
        titre: 'Des actions pour tout le cycle',
        texte:
          'MSBuild, Visual Studio, tests .NET, Git, SVN, NuGet, npm, Docker, SQL Server, signature de code…',
      },
      {
        icone: 'deploiement',
        titre: 'Déploiement',
        texte: 'PsExec, WinRM, SSH, Web Deploy, services Windows, Robocopy, FTP et SFTP.',
      },
      {
        icone: 'coffre',
        titre: 'Secrets protégés',
        texte:
          'Coffre chiffré, Keeper, 1Password, Azure Key Vault ou AWS ; jamais une valeur secrète dans un journal.',
      },
      {
        icone: 'ci',
        titre: 'Intégration continue',
        texte:
          'Ligne de commande, import des projets Visual Build Pro et migration vers des pipelines natifs.',
      },
    ],
    plateformes: ['windows', 'macos', 'linux'],
    statut: 'disponible',
    captures: [
      { fichier: 'makeneko-arbre.webp', legende: 'L’arbre des étapes et un build en cours' },
      { fichier: 'makeneko-diagramme.webp', legende: 'Le même build en diagramme' },
      { fichier: 'makeneko-parallele.webp', legende: 'Des étapes exécutées en parallèle' },
    ],
  },
  {
    id: 'snapitachi',
    nom: 'Snapitachi',
    mot: 'snap',
    animal: 'itachi',
    kanji: '鼬',
    traduction: 'la belette',
    embleme: 'Un itachi qui surgit d’une sélection en cours, pattes posées sur le cadre.',
    categorie: 'Capture d’écran',
    accroche: 'La capture d’écran avancée, rapide et élégante : l’alternative légère à SnagIt.',
    description:
      'Snapitachi vise une capture instantanée, un éditeur d’annotations complet et une bibliothèque consultable, sans jamais rien envoyer dans le cloud. Le développement de la première version est en cours.',
    points: [
      {
        icone: 'capture',
        titre: 'En un éclair',
        texte:
          'Moins de 150 ms entre le raccourci et la sélection, la capture aussitôt dans le presse-papiers.',
      },
      {
        icone: 'modes',
        titre: 'Tous les modes',
        texte:
          'Plein écran, région, fenêtre, capture différée ou répétée, plusieurs écrans à DPI différents.',
      },
      {
        icone: 'loupe',
        titre: 'Précision au pixel',
        texte: 'Loupe, dimensions en direct, pipette et magnétisme sur les fenêtres.',
      },
      {
        icone: 'editeur',
        titre: 'Éditeur d’annotations',
        texte: 'Flèches, formes, texte, étapes numérotées, surligneur, recadrage et floutage.',
      },
      {
        icone: 'bibliotheque',
        titre: 'Bibliothèque',
        texte:
          'Toutes vos captures indexées, avec miniatures et recherche sur l’application, le titre, la date.',
      },
      {
        icone: 'hors-ligne',
        titre: 'Rien ne sort',
        texte: 'Aucune requête réseau émise par l’application : vos captures restent chez vous.',
      },
    ],
    plateformes: ['windows', 'macos', 'linux'],
    statut: 'developpement',
    captures: [],
  },
  {
    id: 'galerisu',
    nom: 'Galerisu',
    mot: 'galerie',
    animal: 'risu',
    kanji: '栗鼠',
    traduction: 'l’écureuil',
    embleme: 'Un écureuil qui amasse et range ses trésors, un tirage photo entre les pattes.',
    categorie: 'Gestion de photos',
    accroche:
      'Le gestionnaire de photos local-first : votre photothèque rangée, retrouvée, protégée.',
    description:
      'Galerisu importe, classe et retrouve vos photos, repère les doublons et chiffre les images sensibles. Sa base PostgreSQL est embarquée : rien à installer, et une version portable tient sur une clé USB.',
    points: [
      {
        icone: 'import',
        titre: 'Import et scan',
        texte:
          'Glisser-déposer ou scan récursif d’un dossier, traité en arrière-plan, vignettes WebP.',
      },
      {
        icone: 'doublons',
        titre: 'Doublons et images similaires',
        texte: 'Doublons exacts et images visuellement proches, repérés et regroupés.',
      },
      {
        icone: 'regles',
        titre: 'Règles automatiques',
        texte:
          'Albums, personnes, tags ou notes attribués selon le nom du fichier, avec un aperçu avant application.',
      },
      {
        icone: 'personnes',
        titre: 'Personnes, albums, lieux',
        texte:
          'Alias et portraits, albums, tags colorés, sites et positions géographiques, notes et favoris.',
      },
      {
        icone: 'chiffrement',
        titre: 'Chiffrement et confidentialité',
        texte: 'Images sensibles chiffrées, galerie privée et mode confidentialité en un clic.',
      },
      {
        icone: 'portable',
        titre: 'Rien à installer',
        texte:
          'PostgreSQL embarqué, version portable : configuration, images et base dans un seul dossier.',
      },
    ],
    plateformes: ['windows', 'macos'],
    statut: 'disponible',
    captures: [],
  },
];

export function trouverApplication(id: string | undefined): Application | undefined {
  return APPLICATIONS.find((app) => app.id === id);
}
