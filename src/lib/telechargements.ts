/**
 * Téléchargements : le manifeste produit par scripts/manifeste.mjs (lu au chargement du
 * site, pour qu'ajouter un installateur n'oblige pas à reconstruire le site), le système du
 * visiteur et le choix du fichier à lui proposer.
 */

export type Systeme = 'windows' | 'macos' | 'linux';

export type Nature =
  | 'installateur'
  | 'image-disque'
  | 'appimage'
  | 'paquet'
  | 'portable'
  | 'executable'
  | 'archive'
  | 'serveur';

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
  fichiers: Fichier[];
}

export interface Manifeste {
  genere: string | null;
  /** Par identifiant d'application ; versions de la plus récente à la plus ancienne. */
  applications: Partial<Record<string, { versions: VersionPubliee[] }>>;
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
    .then((manifeste) => (manifeste && manifeste.applications ? manifeste : MANIFESTE_VIDE))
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

const estPreversion = (version: string) => version.includes('-');

/** Version à proposer : la plus récente version finale, sinon la plus récente préversion. */
export function derniereVersion(versions: VersionPubliee[]): VersionPubliee | undefined {
  return versions.find((v) => !estPreversion(v.version)) ?? versions[0];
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

const NATURES: Record<Nature, string> = {
  installateur: 'Installateur',
  'image-disque': 'Image disque',
  appimage: 'AppImage',
  paquet: 'Paquet',
  portable: 'Version portable',
  executable: 'Exécutable',
  archive: 'Archive',
  serveur: 'Serveur',
};

const ARCHITECTURES: Record<NonNullable<Fichier['arch']>, string> = {
  x64: '64 bits',
  arm64: 'ARM64',
  x86: '32 bits',
  universel: 'universel',
};

/** « Installateur · .exe · 64 bits », « Image disque · Apple Silicon ». */
export function libelleFichier(fichier: Fichier): string {
  const parties = [NATURES[fichier.nature]];
  if (fichier.nature !== 'appimage') parties.push(`.${fichier.format}`);
  if (fichier.os === 'macos' && fichier.arch === 'arm64') parties.push('Apple Silicon');
  else if (fichier.os === 'macos' && fichier.arch === 'x64') parties.push('Intel');
  else if (fichier.arch) parties.push(ARCHITECTURES[fichier.arch]);
  return parties.join(' · ');
}

const OCTETS = new Intl.NumberFormat('fr-FR', { maximumFractionDigits: 1 });

/** « 84,2 Mo » (unités du système international, comme les explorateurs de fichiers). */
export function formaterTaille(octets: number): string {
  const unites = ['octets', 'Ko', 'Mo', 'Go'];
  let valeur = octets;
  let i = 0;
  while (valeur >= 1000 && i < unites.length - 1) {
    valeur /= 1000;
    i++;
  }
  return `${OCTETS.format(valeur)} ${unites[i]}`;
}

const DATES = new Intl.DateTimeFormat('fr-FR', { day: 'numeric', month: 'long', year: 'numeric' });

/** « 20 octobre 2026 » depuis « 2026-10-20 ». */
export function formaterDate(iso: string): string {
  const [annee, mois, jour] = iso.split('-').map(Number);
  return DATES.format(new Date(annee, mois - 1, jour));
}
