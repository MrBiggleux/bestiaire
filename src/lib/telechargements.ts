/**
 * Téléchargements : le manifeste produit par scripts/manifeste.mjs (lu au chargement du
 * site, pour qu'ajouter un installateur n'oblige pas à reconstruire le site), le système du
 * visiteur et le choix du fichier à lui proposer.
 */

import type { CleMessage, Langue } from '../i18n';

export type Systeme = 'windows' | 'macos' | 'linux';

export type Nature =
  | 'installateur'
  | 'image-disque'
  | 'appimage'
  | 'paquet'
  | 'portable'
  | 'executable'
  | 'archive'
  | 'serveur'
  | 'noeud';

export interface Fichier {
  nom: string;
  /** Chemin relatif au dossier des téléchargements : `gitsune/0.3.0/Gitsune_0.3.0_x64-setup.exe`. */
  chemin: string;
  os: Systeme | null;
  arch: 'x64' | 'arm64' | 'x86' | 'universel' | null;
  format: string;
  nature: Nature;
  taille: number;
  sha256: string;
}

export interface VersionPubliee {
  version: string;
  /** Date du fichier le plus récent (AAAA-MM-JJ). */
  date: string;
  notes?: string;
  /**
   * Release marquée « pre-release » sur GitHub alors que son numéro est celui d'une version
   * finale (`1.3.0`) : écrit par scripts/manifeste.mjs, d'après l'historique.
   */
  prerelease?: boolean;
  fichiers: Fichier[];
}

/** Notes d'une version, publiée ici ou non (toutes les releases de l'application). */
export interface NoteDeVersion {
  version: string;
  /** Date de la release (AAAA-MM-JJ). */
  date: string;
  prerelease: boolean;
  /** Markdown nettoyé (scripts/lib/releases.mjs) ; vide si la release n'en a pas. */
  notes: string;
  /**
   * Les mêmes notes dans d'autres langues, tirées du dépôt de l'application
   * (scripts/lib/notes-traduites.mjs) ; une langue absente n'est pas traduite.
   */
  traductions?: Partial<Record<Langue, string>>;
}

export interface Manifeste {
  genere: string | null;
  /**
   * Par identifiant d'application, de la plus récente à la plus ancienne : `versions`, celles
   * dont les installateurs sont proposés ; `historique`, les notes de toutes les releases.
   */
  applications: Partial<
    Record<
      string,
      {
        versions: VersionPubliee[];
        historique?: NoteDeVersion[];
        /** Langue des notes (`notes`), français si absente (scripts/notes-traduites.json). */
        langueNotes?: Langue;
      }
    >
  >;
}

export const DOSSIER_TELECHARGEMENTS = 'telechargements';

export const MANIFESTE_VIDE: Manifeste = { genere: null, applications: {} };

export const NOMS_SYSTEMES: Record<Systeme, string> = {
  windows: 'Windows',
  macos: 'macOS',
  linux: 'Linux',
};

export const SYSTEMES: Systeme[] = ['windows', 'macos', 'linux'];

let chargement: Promise<Manifeste> | null = null;

/**
 * Retire des versions les signatures `<installateur>.sig` (nature `signature`) : le manifeste
 * les liste pour le programme de mise à jour des applications, le site ne les propose pas.
 */
export function sansSignatures(manifeste: Manifeste): Manifeste {
  const applications = Object.fromEntries(
    Object.entries(manifeste.applications).map(([id, app]) => [
      id,
      app && {
        ...app,
        versions: (app.versions ?? []).map((v) => ({
          ...v,
          fichiers: (v.fichiers ?? []).filter((f) => (f.nature as string) !== 'signature'),
        })),
      },
    ]),
  );
  return { ...manifeste, applications };
}

/**
 * Le manifeste, chargé une seule fois. Un manifeste absent (aucune version publiée) ou
 * illisible donne un manifeste vide : le site affiche alors « bientôt disponible ».
 *
 * Astuce React : la promesse est créée une fois, hors des composants, puis lue avec `use()`
 * (React 19) sous un <Suspense>. Créer la promesse dans le rendu la recréerait à chaque
 * fois, et le composant resterait suspendu indéfiniment.
 */
export function chargerManifeste(): Promise<Manifeste> {
  chargement ??= fetch(`${DOSSIER_TELECHARGEMENTS}/manifeste.json`, { cache: 'no-cache' })
    .then((reponse) => (reponse.ok ? (reponse.json() as Promise<Manifeste>) : MANIFESTE_VIDE))
    .then((manifeste) =>
      manifeste && manifeste.applications ? sansSignatures(manifeste) : MANIFESTE_VIDE,
    )
    .catch(() => MANIFESTE_VIDE);
  return chargement;
}

export function urlFichier(fichier: Fichier): string {
  return `${DOSSIER_TELECHARGEMENTS}/${fichier.chemin.split('/').map(encodeURIComponent).join('/')}`;
}

/** Versions publiées d'une application (de la plus récente à la plus ancienne). */
export function versionsDe(manifeste: Manifeste, id: string): VersionPubliee[] {
  return manifeste.applications[id]?.versions ?? [];
}

/**
 * Notes de version d'une application. Un manifeste sans historique (produit avant lui, ou à
 * la main) se rabat sur les notes des versions publiées.
 */
export function historiqueDe(manifeste: Manifeste, id: string): NoteDeVersion[] {
  const app = manifeste.applications[id];
  if (app?.historique) return app.historique;
  return (app?.versions ?? []).map((v) => ({
    version: v.version,
    date: v.date,
    prerelease: estPreversion(v),
    notes: v.notes ?? '',
  }));
}

/** Notes à afficher : leur texte et sa langue (attribut `lang`), traduit ou non. */
export interface NotesAffichees {
  texte: string;
  langue: Langue;
  /** Dans une autre langue que celle du visiteur, faute de traduction. */
  nonTraduites: boolean;
}

/** Langue des notes d'une application (celle de ses releases). */
export const langueDesNotes = (manifeste: Manifeste, id: string): Langue =>
  manifeste.applications[id]?.langueNotes ?? 'fr';

/**
 * Notes d'une version dans la langue du visiteur : sa traduction (historique), sinon le texte
 * d'origine (`origine` : celui d'une version publiée, son notes.md, sinon celui de l'historique).
 * `null` quand la version n'a aucune note.
 */
export function notesDans(
  manifeste: Manifeste,
  id: string,
  version: string,
  langue: Langue,
  origine?: string,
): NotesAffichees | null {
  const originale = langueDesNotes(manifeste, id);
  const note = manifeste.applications[id]?.historique?.find((h) => h.version === version);
  const texte = origine || note?.notes || '';
  const traduction = langue === originale ? undefined : note?.traductions?.[langue];
  if (traduction) return { texte: traduction, langue, nonTraduites: false };
  if (!texte) return null;
  return { texte, langue: originale, nonTraduites: langue !== originale };
}

/**
 * Préversion : un suffixe dans le numéro (`1.0.0-beta.1`), ou marquée comme telle par sa
 * release (même règle que scripts/lib/mises-a-jour.mjs, `estPreversion`).
 */
function estPreversion(version: Pick<VersionPubliee, 'version' | 'prerelease'>): boolean {
  return version.prerelease === true || version.version.includes('-');
}

/** Version à proposer : la plus récente version finale, sinon la plus récente préversion. */
export function derniereVersion(versions: VersionPubliee[]): VersionPubliee | undefined {
  return versions.find((v) => !estPreversion(v)) ?? versions[0];
}

/**
 * Système du visiteur, d'après le navigateur. `null` sur un mobile ou un système inconnu :
 * on ne recommande alors aucun fichier en particulier.
 */
export function detecterSysteme(nav: { userAgent: string; platform?: string }): Systeme | null {
  const texte = `${nav.platform ?? ''} ${nav.userAgent}`.toLowerCase();
  if (/android|iphone|ipad|ipod/.test(texte)) return null;
  if (texte.includes('mac')) return 'macos';
  if (texte.includes('win')) return 'windows';
  if (texte.includes('linux') || texte.includes('x11')) return 'linux';
  return null;
}

/** Préférences par système : le format le plus simple à installer d'abord. */
const PREFERENCES: Record<Systeme, Nature[]> = {
  windows: ['installateur', 'portable', 'executable', 'archive'],
  macos: ['image-disque', 'installateur', 'archive'],
  linux: ['appimage', 'paquet', 'archive'],
};

/** Fichier à mettre en avant pour un système (le manifeste range déjà .exe avant .msi). */
export function fichierRecommande(fichiers: Fichier[], systeme: Systeme): Fichier | undefined {
  for (const nature of PREFERENCES[systeme]) {
    const trouve = fichiers.find((f) => f.os === systeme && f.nature === nature);
    if (trouve) return trouve;
  }
  return undefined;
}

/** Fichiers d'une version regroupés par système (ceux sans système dans `autres`). */
export function parSysteme(fichiers: Fichier[]) {
  const groupes = SYSTEMES.map((systeme) => ({
    systeme,
    fichiers: fichiers.filter((f) => f.os === systeme),
  })).filter((g) => g.fichiers.length > 0);
  return { groupes, autres: fichiers.filter((f) => f.os === null) };
}

/** Clé de traduction (zone `fichiers`) de chaque nature de fichier. */
const NATURES: Record<Nature, CleMessage> = {
  installateur: 'fichiers.installateur',
  'image-disque': 'fichiers.imageDisque',
  appimage: 'fichiers.appimage',
  paquet: 'fichiers.paquet',
  portable: 'fichiers.portable',
  executable: 'fichiers.executable',
  archive: 'fichiers.archive',
  serveur: 'fichiers.serveur',
  noeud: 'fichiers.noeud',
};

const ARCHITECTURES: Record<NonNullable<Fichier['arch']>, CleMessage> = {
  x64: 'fichiers.x64',
  arm64: 'fichiers.arm64',
  x86: 'fichiers.x86',
  universel: 'fichiers.universel',
};

type Traduction = (cle: CleMessage) => string;

/** « Installateur · .exe · 64 bits », « Image disque · .dmg · Apple Silicon ». */
export function libelleFichier(fichier: Fichier, t: Traduction): string {
  const parties = [t(NATURES[fichier.nature])];
  if (fichier.nature !== 'appimage') parties.push(`.${fichier.format}`);
  if (fichier.os === 'macos' && fichier.arch === 'arm64') parties.push(t('fichiers.appleSilicon'));
  else if (fichier.os === 'macos' && fichier.arch === 'x64') parties.push(t('fichiers.intel'));
  else if (fichier.arch) parties.push(t(ARCHITECTURES[fichier.arch]));
  return parties.join(' · ');
}

/** « 84,2 Mo », « 84.2 MB » (unités du système international, comme les explorateurs). */
export function formaterTaille(octets: number, locale: string, t: Traduction): string {
  const unites: CleMessage[] = ['fichiers.octets', 'fichiers.ko', 'fichiers.mo', 'fichiers.go'];
  let valeur = octets;
  let i = 0;
  while (valeur >= 1000 && i < unites.length - 1) {
    valeur /= 1000;
    i++;
  }
  const nombre = new Intl.NumberFormat(locale, { maximumFractionDigits: 1 }).format(valeur);
  return `${nombre} ${t(unites[i])}`;
}

/** « 20 octobre 2026 », « 20 October 2026 », « 20. oktobar 2026. » depuis « 2026-10-20 ». */
export function formaterDate(iso: string, locale: string): string {
  const [annee, mois, jour] = iso.split('-').map(Number);
  return new Intl.DateTimeFormat(locale, { day: 'numeric', month: 'long', year: 'numeric' }).format(
    new Date(annee, mois - 1, jour),
  );
}
