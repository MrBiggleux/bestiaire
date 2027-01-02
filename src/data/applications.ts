/**
 * Catalogue de la suite : une entrée par application, dans l'ordre d'affichage. Ici, ce qui
 * ne dépend pas de la langue ; les textes (accroche, points forts, légendes…) sont dans
 * src/i18n/applications/<langue>.ts, réunis par `useCatalogue()` (src/i18n/index.ts).
 *
 * Les couleurs de chaque application (le dégradé de fond de son icône) ne sont pas ici mais
 * dans src/styles/themes.css (`[data-app='gitsune']`) : jamais de couleur en dur hors des
 * feuilles de thème.
 *
 * Publier ou masquer une application : publication.json, à la racine du dépôt (`false` :
 * elle disparaît de l'accueil, des pages, des téléchargements, du pied de page et du logo ; son
 * adresse `#/<id>` mène à la page introuvable). Pour la voir quand même en local, voir
 * `afficherMasquees` plus bas.
 *
 * Nouvelle application : son entrée ici, ses textes dans les trois langues, son icône dans
 * public/apps/<id>.svg, ses couleurs dans themes.css, son dépôt dans scripts/depots.json, sa
 * ligne dans publication.json.
 */
import publication from '../../publication.json';
import type { Systeme } from '../lib/telechargements';

export type AppId =
  | 'gitsune'
  | 'datanuki'
  | 'loginu'
  | 'makeneko'
  | 'snapitachi'
  | 'galerisu'
  | 'kodama'
  | 'kagiryu'
  | 'inkoi'
  | 'baku';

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
  | 'chart-gantt'
  | 'activity'
  | 'radio-tower'
  | 'bell-ring'
  | 'columns-3'
  | 'briefcase-business'
  | 'message-square-code'
  | 'file-clock'
  | 'verrouillage'
  | 'fiches'
  | 'generateur'
  | 'accessibilite'
  | 'palette'
  | 'totp'
  | 'copie'
  | 'sauvegardes'
  | 'stylo'
  | 'livre'
  | 'cuisine';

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
  /**
   * Rangs (0 à 5) des points forts qui ne sont pas encore dans une version publiée : badge
   * « À venir ». À vider à la release suivante, comme les `aVenir` de `fonctions`.
   */
  pointsAVenir?: number[];
  plateformes: Systeme[];
  statut: 'disponible' | 'developpement';
  /** Fichiers de public/captures/, dans l'ordre des légendes. */
  captures: string[];
  /** Fonctions clés, dans l'ordre des textes `fonctions` : icône et capture qui l'illustre. */
  fonctions: { icone: IconePoint; capture: string | null; aVenir?: boolean }[];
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
  /** Pas encore dans une version publiée. */
  aVenir: boolean;
}

export interface Capture {
  fichier: string;
  legende: string;
}

/**
 * Taille des captures de public/captures/ (toutes en 1440 × 900, vérifié par un test) : donnée
 * aux <img> (`width`, `height`) pour que le navigateur réserve leur place avant de les recevoir.
 */
export const LARGEUR_CAPTURE = 1440;
export const HAUTEUR_CAPTURE = 900;

export interface Fonction {
  icone: IconePoint;
  titre: string;
  texte: string;
  puces: string[];
  /** `null` : pas encore de capture, une illustration la remplace. */
  capture: Capture | null;
  /** Pas encore dans une version publiée. */
  aVenir: boolean;
}

/** Une application avec ses textes dans la langue courante. */
export interface Application
  extends
    Omit<DonneesApplication, 'icones' | 'pointsAVenir' | 'captures' | 'fonctions'>,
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
    icones: ['branches', 'blocs', 'pull-request', 'cle', 'signature', 'webhook'],
    plateformes: ['windows', 'macos', 'linux'],
    statut: 'disponible',
    captures: ['gitsune-graphe.webp', 'gitsune-pull-requests.webp'],
    fonctions: [
      { icone: 'briefcase-business', capture: 'gitsune-mon-travail.webp', aVenir: true },
      { icone: 'message-square-code', capture: 'gitsune-revue.webp', aVenir: true },
      { icone: 'blocs', capture: 'gitsune-indexation.webp' },
      { icone: 'file-clock', capture: 'gitsune-blame.webp', aVenir: true },
      { icone: 'git-merge', capture: 'gitsune-conflits.webp' },
    ],
  },
  {
    id: 'datanuki',
    nom: 'Datanuki',
    mot: 'data',
    animal: 'tanuki',
    kanji: '狸',
    icones: ['base', 'feuille', 'plan', 'conception', 'import', 'cle'],
    plateformes: ['windows', 'macos', 'linux'],
    statut: 'disponible',
    captures: ['datanuki-accueil.webp', 'datanuki-diagramme.webp', 'datanuki-plan.webp'],
    fonctions: [
      { icone: 'git-compare', capture: 'datanuki-comparaison.webp' },
      { icone: 'sheet', capture: 'datanuki-grille.webp' },
      { icone: 'square-terminal', capture: 'datanuki-sqlplus.webp' },
      { icone: 'activity', capture: 'datanuki-activite.webp' },
      { icone: 'entites', capture: 'datanuki-entity-framework.webp' },
    ],
  },
  {
    id: 'loginu',
    nom: 'Loginu',
    mot: 'log',
    animal: 'inu',
    kanji: '犬',
    icones: ['rapide', 'direct', 'sources', 'formats', 'radio-tower', 'filtres'],
    plateformes: ['windows', 'macos', 'linux'],
    statut: 'disponible',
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
    captures: ['makeneko-arbre.webp', 'makeneko-diagramme.webp', 'makeneko-parallele.webp'],
    fonctions: [
      { icone: 'bug', capture: 'makeneko-debogage.webp' },
      { icone: 'square-terminal', capture: 'makeneko-application-console.webp' },
      { icone: 'bell-ring', capture: 'makeneko-notifications.webp' },
      { icone: 'import', capture: 'makeneko-import-vbp.webp' },
      { icone: 'route', capture: 'makeneko-migration.webp' },
    ],
  },
  {
    id: 'snapitachi',
    nom: 'Snapitachi',
    mot: 'snap',
    animal: 'itachi',
    kanji: '鼬',
    icones: ['rapide', 'modes', 'loupe', 'editeur', 'bibliotheque', 'hors-ligne'],
    plateformes: ['windows', 'macos', 'linux'],
    statut: 'developpement',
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
    icones: ['columns-3', 'doublons', 'regles', 'personnes', 'chiffrement', 'portable'],
    pointsAVenir: [0],
    plateformes: ['windows', 'macos'],
    statut: 'disponible',
    captures: [],
    fonctions: [
      { icone: 'import', capture: null },
      { icone: 'images', capture: null },
      { icone: 'doublons', capture: null },
      { icone: 'regles', capture: null },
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
    icones: ['hors-ligne', 'feuille', 'requete', 'rapide', 'sentiers', 'terminal'],
    plateformes: ['windows', 'macos', 'linux'],
    statut: 'developpement',
    captures: [],
    fonctions: [
      { icone: 'sentiers', capture: 'kodama-sentier.webp' },
      { icone: 'campagnes', capture: 'kodama-campagne.webp' },
      { icone: 'list-checks', capture: 'kodama-assertions.webp' },
      { icone: 'cle', capture: 'kodama-oauth2.webp' },
      { icone: 'import', capture: 'kodama-import-postman.webp' },
    ],
  },
  {
    id: 'kagiryu',
    nom: 'Kagiryu',
    // Le mot de la technique est japonais : 鍵 kagi, la clé ; et le dragon, 竜 ryū.
    mot: 'kagi',
    animal: 'ryū',
    kanji: '竜',
    icones: ['hors-ligne', 'chiffrement', 'verrouillage', 'fiches', 'generateur', 'accessibilite'],
    plateformes: ['windows', 'macos', 'linux'],
    statut: 'developpement',
    // Pas encore de capture : l'application est masquée tant que le MVP (0.2) n'est pas sorti.
    captures: [],
    fonctions: [
      { icone: 'palette', capture: null },
      { icone: 'totp', capture: null },
      { icone: 'copie', capture: null },
      { icone: 'import', capture: null },
      { icone: 'sauvegardes', capture: null },
    ],
  },
  {
    id: 'inkoi',
    nom: 'Inkoi',
    // ink, l'encre, et 鯉 koi, la carpe.
    mot: 'ink',
    animal: 'koi',
    kanji: '鯉',
    icones: ['blocs', 'stylo', 'base', 'hors-ligne', 'chiffrement', 'ia'],
    plateformes: ['windows', 'macos', 'linux'],
    statut: 'developpement',
    captures: ['inkoi-accueil.webp', 'inkoi-projet.webp', 'inkoi-carte-mentale.webp'],
    fonctions: [
      { icone: 'livre', capture: 'inkoi-livre.webp' },
      { icone: 'layout-dashboard', capture: 'inkoi-tableau-de-bord.webp' },
      { icone: 'chart-gantt', capture: 'inkoi-chronologie.webp' },
      { icone: 'diagramme', capture: 'inkoi-diagramme.webp' },
      { icone: 'cuisine', capture: 'inkoi-recettes.webp' },
    ],
  },
  {
    id: 'baku',
    nom: 'Baku',
    // Pas un animal mais le yōkai qui dévore les cauchemars : ici, il dévore les bugs.
    mot: 'bug',
    animal: 'baku',
    kanji: '獏',
    icones: ['hors-ligne', 'editeur', 'bug', 'list-checks', 'git-compare', 'ia'],
    plateformes: ['windows', 'macos', 'linux'],
    statut: 'developpement',
    captures: ['baku-editeur.webp', 'baku-completion.webp', 'baku-nuget.webp'],
    fonctions: [
      { icone: 'bug', capture: 'baku-debogage.webp' },
      { icone: 'list-checks', capture: 'baku-tests.webp' },
      { icone: 'shield-check', capture: 'baku-couverture.webp' },
      { icone: 'entites', capture: 'baku-entity-framework.webp' },
      { icone: 'activity', capture: 'baku-profilage.webp' },
    ],
  },
];

/**
 * En développement seulement, `VITE_APPS_MASQUEES=1` dans `.env.development.local` (non suivi
 * par Git) affiche aussi les applications masquées, sans modifier ce fichier. Le site construit
 * (`npm run build`) et les tests ne lisent jamais ce réglage.
 */
const afficherMasquees = import.meta.env.DEV && import.meta.env.VITE_APPS_MASQUEES === '1';

/**
 * Publication de chaque application (publication.json). Le typage refuse un fichier où il
 * manque une application du catalogue.
 */
export const PUBLICATION: Record<AppId, boolean> = publication.applications;

/** Applications présentées sur le site, dans l'ordre d'affichage. */
export const APPLICATIONS_VISIBLES = APPLICATIONS.filter(
  (app) => PUBLICATION[app.id] || afficherMasquees,
);

/** Réunit les données d'une application et ses textes dans une langue. */
export function avecTextes(donnees: DonneesApplication, textes: TextesApplication): Application {
  const { icones, pointsAVenir = [], captures, fonctions, ...reste } = donnees;
  return {
    ...reste,
    traduction: textes.traduction,
    embleme: textes.embleme,
    categorie: textes.categorie,
    accroche: textes.accroche,
    description: textes.description,
    points: icones.map((icone, i) => ({
      icone,
      ...textes.points[i],
      aVenir: pointsAVenir.includes(i),
    })),
    captures: captures.map((fichier, i) => ({ fichier, legende: textes.legendes[i] ?? '' })),
    presentation: textes.presentation,
    fonctions: fonctions.map(({ icone, capture, aVenir = false }, i) => {
      const { titre, texte, puces, legende } = textes.fonctions[i];
      return {
        icone,
        titre,
        texte,
        puces,
        capture: capture ? { fichier: capture, legende } : null,
        aVenir,
      };
    }),
  };
}
