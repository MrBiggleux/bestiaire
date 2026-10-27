/**
 * Catalogue de la suite : une entrée par application, dans l'ordre d'affichage. Ici, ce qui
 * ne dépend pas de la langue ; les textes (accroche, points forts, légendes…) sont dans
 * src/i18n/applications/<langue>.ts, réunis par `useCatalogue()` (src/i18n/index.ts).
 *
 * Les couleurs de chaque application (le dégradé de fond de son icône) ne sont pas ici mais
 * dans src/styles/themes.css (`[data-app='gitsune']`) : jamais de couleur en dur hors des
 * feuilles de thème.
 *
 * Masquer une application du site (sans toucher à ses releases) : `visible: false`. Elle
 * disparaît alors de l'accueil, des pages, des téléchargements, du pied de page et du logo ;
 * son adresse (`#/<id>`) mène à la page introuvable. Pour la voir quand même en local, voir
 * `afficherMasquees` plus bas.
 *
 * Nouvelle application : son entrée ici, ses textes dans les trois langues, son icône dans
 * public/apps/<id>.svg, ses couleurs dans themes.css, son dépôt dans scripts/depots.json.
 */
import type { Systeme } from '../lib/telechargements';

export type AppId =
  'gitsune' | 'datanuki' | 'loginu' | 'makeneko' | 'snapitachi' | 'galerisu' | 'kodama';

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
  | 'portable'
  | 'requete'
  | 'campagnes'
  | 'sentiers'
  | 'terminal'
  | 'layout-dashboard'
  | 'git-compare'
  | 'git-merge'
  | 'square-kanban'
  | 'square-terminal'
  | 'sheet'
  | 'keyboard'
  | 'images'
  | 'bug'
  | 'variable'
  | 'shield-check'
  | 'webhook'
  | 'route'
  | 'list-checks'
  | 'chart-gantt';

/** Ce qui ne dépend pas de la langue. */
export interface DonneesApplication {
  id: AppId;
  nom: string;
  /** Le mot technique et l'animal qui forment le nom. */
  mot: string;
  animal: string;
  kanji: string;
  /** Icônes des six points forts, dans l'ordre des textes. */
  icones: IconePoint[];
  plateformes: Systeme[];
  statut: 'disponible' | 'developpement';
  /** Présentée sur le site ; `false` la masque partout, même si elle a des releases. */
  visible: boolean;
  /** Fichiers de public/captures/, dans l'ordre des légendes. */
  captures: string[];
  /** Fonctions clés, dans l'ordre des textes `fonctions` : icône et capture qui l'illustre. */
  fonctions: { icone: IconePoint; capture: string | null }[];
}

/** Textes d'une application dans une langue. */
export interface TextesApplication {
  /** Traduction du nom de l'animal (« le renard »). */
  traduction: string;
  /** Ce que montre l'icône. */
  embleme: string;
  categorie: string;
  accroche: string;
  description: string;
  /** Un par icône de `icones`. */
  points: { titre: string; texte: string }[];
  /** Une par fichier de `captures`. */
  legendes: string[];
  /** Quelques paragraphes qui étoffent la description. */
  presentation: string[];
  /** Une par entrée de `fonctions` des données ; `legende` décrit sa capture. */
  fonctions: { titre: string; texte: string; puces: string[]; legende: string }[];
}

export type TextesApplications = Record<AppId, TextesApplication>;

export interface PointFort {
  icone: IconePoint;
  titre: string;
  texte: string;
}

export interface Capture {
  fichier: string;
  legende: string;
}

export interface Fonction {
  icone: IconePoint;
  titre: string;
  texte: string;
  puces: string[];
  /** `null` : pas encore de capture, une illustration la remplace. */
  capture: Capture | null;
}

/** Une application avec ses textes dans la langue courante. */
export interface Application
  extends
    Omit<DonneesApplication, 'icones' | 'captures' | 'fonctions'>,
    Omit<TextesApplication, 'points' | 'legendes' | 'fonctions'> {
  points: PointFort[];
  captures: Capture[];
  fonctions: Fonction[];
}

export const APPLICATIONS: DonneesApplication[] = [
  {
    id: 'gitsune',
    nom: 'Gitsune',
    mot: 'Git',
    animal: 'kitsune',
    kanji: '狐',
    icones: ['branches', 'blocs', 'pull-request', 'cle', 'signature', 'ia'],
    plateformes: ['windows', 'macos', 'linux'],
    statut: 'disponible',
    visible: true,
    captures: ['gitsune-graphe.webp', 'gitsune-pull-requests.webp'],
    fonctions: [
      { icone: 'layout-dashboard', capture: 'gitsune-accueil.webp' },
      { icone: 'git-compare', capture: 'gitsune-diff.webp' },
      { icone: 'blocs', capture: 'gitsune-indexation.webp' },
      { icone: 'git-merge', capture: 'gitsune-conflits.webp' },
      { icone: 'square-kanban', capture: 'gitsune-tableau.webp' },
    ],
  },
  {
    id: 'datanuki',
    nom: 'Datanuki',
    mot: 'data',
    animal: 'tanuki',
    kanji: '狸',
    icones: ['base', 'feuille', 'plan', 'conception', 'diagramme', 'entites'],
    plateformes: ['windows', 'macos', 'linux'],
    statut: 'disponible',
    visible: true,
    captures: ['datanuki-accueil.webp', 'datanuki-diagramme.webp', 'datanuki-plan.webp'],
    fonctions: [
      { icone: 'feuille', capture: 'datanuki-completion.webp' },
      { icone: 'square-terminal', capture: 'datanuki-sqlplus.webp' },
      { icone: 'sheet', capture: 'datanuki-resultats.webp' },
      { icone: 'conception', capture: 'datanuki-conception-table.webp' },
      { icone: 'entites', capture: 'datanuki-entity-framework.webp' },
    ],
  },
  {
    id: 'loginu',
    nom: 'Loginu',
    mot: 'log',
    animal: 'inu',
    kanji: '犬',
    icones: ['rapide', 'direct', 'sources', 'formats', 'filtres', 'profil'],
    plateformes: ['windows', 'macos', 'linux'],
    statut: 'disponible',
    visible: true,
    captures: ['loginu-vue-multi-sources.webp', 'loginu-detail.webp'],
    fonctions: [
      { icone: 'filtres', capture: 'loginu-regroupement-signets.webp' },
      { icone: 'chart-gantt', capture: 'loginu-trace-requete.webp' },
      { icone: 'profil', capture: 'loginu-flame-graph.webp' },
      { icone: 'base', capture: 'loginu-plan-sql.webp' },
      { icone: 'ia', capture: 'loginu-analyse-ia.webp' },
    ],
  },
  {
    id: 'makeneko',
    nom: 'Makeneko',
    mot: 'make',
    animal: 'neko',
    kanji: '猫',
    icones: ['arbre', 'parallele', 'outils', 'deploiement', 'coffre', 'ci'],
    plateformes: ['windows', 'macos', 'linux'],
    statut: 'disponible',
    visible: true,
    captures: ['makeneko-arbre.webp', 'makeneko-diagramme.webp', 'makeneko-parallele.webp'],
    fonctions: [
      { icone: 'bug', capture: 'makeneko-debogage.webp' },
      { icone: 'variable', capture: 'makeneko-macros.webp' },
      { icone: 'shield-check', capture: 'makeneko-validation.webp' },
      { icone: 'webhook', capture: 'makeneko-api.webp' },
      { icone: 'route', capture: 'makeneko-migration.webp' },
    ],
  },
  {
    id: 'snapitachi',
    nom: 'Snapitachi',
    mot: 'snap',
    animal: 'itachi',
    kanji: '鼬',
    icones: ['capture', 'modes', 'loupe', 'editeur', 'bibliotheque', 'hors-ligne'],
    plateformes: ['windows', 'macos', 'linux'],
    statut: 'developpement',
    visible: true,
    captures: [],
    fonctions: [
      { icone: 'rapide', capture: null },
      { icone: 'loupe', capture: null },
      { icone: 'editeur', capture: null },
      { icone: 'bibliotheque', capture: null },
      { icone: 'keyboard', capture: null },
    ],
  },
  {
    id: 'galerisu',
    nom: 'Galerisu',
    mot: 'galerie',
    animal: 'risu',
    kanji: '栗鼠',
    icones: ['import', 'doublons', 'regles', 'personnes', 'chiffrement', 'portable'],
    plateformes: ['windows', 'macos'],
    statut: 'disponible',
    // Masquée pour le moment, même si des releases existent déjà.
    visible: false,
    captures: [],
    fonctions: [
      { icone: 'import', capture: null },
      { icone: 'doublons', capture: null },
      { icone: 'regles', capture: null },
      { icone: 'images', capture: null },
      { icone: 'chiffrement', capture: null },
    ],
  },
  {
    id: 'kodama',
    nom: 'Kodama',
    // Pas un animal mais l'esprit des arbres qui renvoie l'écho : `echo`, la commande.
    mot: 'echo',
    animal: 'kodama',
    kanji: '木霊',
    icones: ['hors-ligne', 'feuille', 'requete', 'campagnes', 'sentiers', 'terminal'],
    plateformes: ['windows', 'macos', 'linux'],
    statut: 'developpement',
    // Masqué tant que la première version (MVP 0.1) n'est pas sortie.
    visible: false,
    captures: [],
    fonctions: [
      { icone: 'sentiers', capture: 'kodama-sentier.webp' },
      { icone: 'campagnes', capture: 'kodama-campagne.webp' },
      { icone: 'list-checks', capture: 'kodama-assertions.webp' },
      { icone: 'rapide', capture: 'kodama-visualiseur.webp' },
      { icone: 'import', capture: 'kodama-import-postman.webp' },
    ],
  },
];

/**
 * En développement seulement, `VITE_APPS_MASQUEES=1` dans `.env.development.local` (non suivi
 * par Git) affiche aussi les applications masquées, sans modifier ce fichier. Le site construit
 * (`npm run build`) et les tests ne lisent jamais ce réglage.
 */
const afficherMasquees = import.meta.env.DEV && import.meta.env.VITE_APPS_MASQUEES === '1';

/** Applications présentées sur le site, dans l'ordre d'affichage. */
export const APPLICATIONS_VISIBLES = APPLICATIONS.filter((app) => app.visible || afficherMasquees);

/** Réunit les données d'une application et ses textes dans une langue. */
export function avecTextes(donnees: DonneesApplication, textes: TextesApplication): Application {
  const { icones, captures, fonctions, ...reste } = donnees;
  return {
    ...reste,
    traduction: textes.traduction,
    embleme: textes.embleme,
    categorie: textes.categorie,
    accroche: textes.accroche,
    description: textes.description,
    points: icones.map((icone, i) => ({ icone, ...textes.points[i] })),
    captures: captures.map((fichier, i) => ({ fichier, legende: textes.legendes[i] ?? '' })),
    presentation: textes.presentation,
    fonctions: fonctions.map(({ icone, capture }, i) => {
      const { titre, texte, puces, legende } = textes.fonctions[i];
      return {
        icone,
        titre,
        texte,
        puces,
        capture: capture ? { fichier: capture, legende } : null,
      };
    }),
  };
}
