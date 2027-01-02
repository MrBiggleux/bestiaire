/**
 * Reconnaissance des fichiers déposés dans l'arborescence des téléchargements : système,
 * architecture, format et nature d'un fichier, d'après son nom (conventions de Tauri :
 * `Gitsune_0.3.0_x64-setup.exe`, `Loginu_0.2.0_aarch64.dmg`, `gitsune_0.3.0_amd64.deb`…)
 * ou le sous-dossier qui le contient (`windows/`, `macos/`, `linux/`).
 *
 * Module sans dépendance, partagé par scripts/manifeste.mjs et ses tests.
 */

/** Dossier de version : `1.2.3`, `0.4.0-beta.1`. */
export const MOTIF_VERSION = /^\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?$/;

/** Fichiers jamais proposés au téléchargement (archives de mise à jour, notes…). */
const IGNORES = [
  /^\./, // .DS_Store, .gitkeep…
  /\.app\.tar\.gz$/i, // archive du programme de mise à jour macOS
  /\.(md|txt|json|html)$/i, // notes de version, manifestes
  /^sha256sums/i,
  /^thumbs\.db$/i,
];

/** Formats reconnus : extension → système (s'il est imposé) et nature. */
const FORMATS = [
  { ext: '.tar.gz', format: 'tar.gz' },
  { ext: '.tar.xz', format: 'tar.xz' },
  { ext: '.appimage', format: 'AppImage', os: 'linux', nature: 'appimage' },
  { ext: '.deb', format: 'deb', os: 'linux', nature: 'paquet' },
  { ext: '.rpm', format: 'rpm', os: 'linux', nature: 'paquet' },
  { ext: '.flatpak', format: 'flatpak', os: 'linux', nature: 'paquet' },
  { ext: '.msi', format: 'msi', os: 'windows', nature: 'installateur' },
  { ext: '.msix', format: 'msix', os: 'windows', nature: 'installateur' },
  { ext: '.exe', format: 'exe', os: 'windows' },
  { ext: '.dmg', format: 'dmg', os: 'macos', nature: 'image-disque' },
  { ext: '.pkg', format: 'pkg', os: 'macos', nature: 'installateur' },
  { ext: '.zip', format: 'zip' },
  { ext: '.7z', format: '7z' },
];

/** Découpe un chemin en mots (`Galerisu_0.3.0_x64-portable.zip` → galerisu, 0, 3…). */
function mots(texte) {
  return texte
    .toLowerCase()
    .split(/[^a-z0-9]+/)
    .filter(Boolean);
}

function systemeDepuisMots(liste) {
  for (const mot of liste) {
    if (['windows', 'win', 'win32', 'win64'].includes(mot)) return 'windows';
    if (['macos', 'mac', 'osx', 'darwin', 'apple'].includes(mot)) return 'macos';
    if (mot === 'linux') return 'linux';
  }
  return null;
}

function architecture(texte) {
  const t = texte.toLowerCase();
  if (/x86_64|amd64|x64/.test(t)) return 'x64';
  if (/aarch64|arm64/.test(t)) return 'arm64';
  if (/universal/.test(t)) return 'universel';
  if (/i686|ia32|x86/.test(t)) return 'x86';
  return null;
}

/** Signature minisign d'un fichier, faite par `tauri signer sign` (`<installateur>.sig`). */
const MOTIF_SIGNATURE = /\.sig$/i;

/**
 * Décrit un fichier d'une version, d'après son chemin relatif au dossier de la version
 * (`Gitsune_0.3.0_x64-setup.exe`, `windows/Galerisu-portable.zip`). Renvoie `null` pour un
 * fichier à ignorer (notes, format inconnu) ou pour une signature, qui n'est décrite qu'avec
 * son installateur (`decrireFichiers`).
 */
export function decrireFichier(chemin) {
  const segments = chemin.split(/[\\/]/);
  const nom = segments[segments.length - 1];
  if (MOTIF_SIGNATURE.test(nom) || IGNORES.some((motif) => motif.test(nom))) return null;

  const minuscule = nom.toLowerCase();
  const connu = FORMATS.find((f) => minuscule.endsWith(f.ext));
  if (!connu) return null;

  const base = nom.slice(0, nom.length - connu.ext.length);
  const motsNom = mots(base);
  const os =
    connu.os ??
    systemeDepuisMots(motsNom) ??
    systemeDepuisMots(mots(segments.slice(0, -1).join(' ')));

  let nature = connu.nature;
  if (!nature) {
    // Le nœud de synchronisation de Kagiryu (`kagiryu-node_0.8.0_linux_x86_64.tar.gz`) : un
    // programme à part, que l'on fait tourner soi-même. « node » passe avant « server », pour
    // qu'un `kagiryu-node-server_…` soit bien un nœud.
    if (motsNom.includes('node') || motsNom.includes('noeud')) nature = 'noeud';
    else if (motsNom.includes('server') || motsNom.includes('serveur')) nature = 'serveur';
    else if (motsNom.includes('portable')) nature = 'portable';
    else if (connu.format === 'exe')
      nature = motsNom.some((m) => m === 'setup' || m === 'install' || m === 'installer')
        ? 'installateur'
        : 'executable';
    else nature = 'archive';
  }

  // Une version portable sans système dans son nom est celle de Windows
  // (`PixManager-0.3.0-portable.zip` de Galerisu) : sur Mac et Linux, l'image disque et
  // l'AppImage sont déjà portables.
  return {
    os: os ?? (nature === 'portable' ? 'windows' : null),
    arch: architecture(base),
    format: connu.format,
    nature,
  };
}

/**
 * Décrit tous les fichiers d'une version (chemins relatifs à son dossier) : ceux que
 * `decrireFichier` reconnaît, puis la signature `<fichier>.sig` de chacun, quand elle est
 * présente à côté de lui. Une signature reprend le système et l'architecture de son fichier,
 * avec le format `sig` et la nature `signature` : c'est l'entrée que les programmes de mise à
 * jour de la suite cherchent (nom `<installateur>.sig`, lu à son `chemin`). Une signature
 * orpheline (fichier absent ou ignoré, comme `*.app.tar.gz.sig`) est ignorée.
 *
 * Renvoie des `{ chemin, description }`, dans l'ordre des chemins reçus.
 */
export function decrireFichiers(chemins) {
  const decrits = new Map();
  for (const chemin of chemins) {
    const description = decrireFichier(chemin);
    if (description) decrits.set(chemin, description);
  }
  const resultat = [];
  for (const chemin of chemins) {
    const description = decrits.get(chemin);
    if (description) {
      resultat.push({ chemin, description });
      continue;
    }
    const signe = MOTIF_SIGNATURE.test(chemin) && decrits.get(chemin.slice(0, -'.sig'.length));
    if (signe)
      resultat.push({
        chemin,
        description: { os: signe.os, arch: signe.arch, format: 'sig', nature: 'signature' },
      });
  }
  return resultat;
}

/** Noyau (`1.0.0`) et préversion (`rc-1`, `beta.2`) d'une version ; les métadonnées `+…` ne comptent pas. */
function decouperVersion(version) {
  const sansMeta = version.split('+', 1)[0];
  // Au premier tiret seulement : une préversion peut en contenir (`1.0.0-rc-1`).
  const tiret = sansMeta.indexOf('-');
  return tiret === -1
    ? { noyau: sansMeta, pre: null }
    : { noyau: sansMeta.slice(0, tiret), pre: sansMeta.slice(tiret + 1) };
}

/**
 * Compare deux préversions selon semver (§ 11) : identifiants séparés par des points, comparés
 * un à un ; deux nombres par leur valeur (`beta.2` < `beta.10`), un nombre avant un texte, deux
 * textes dans l'ordre ASCII (`rc-1` < `rc-2`) ; à préfixe égal, la plus courte passe avant.
 */
function comparerPreversions(a, b) {
  const ia = a.split('.');
  const ib = b.split('.');
  for (let i = 0; i < Math.min(ia.length, ib.length); i++) {
    if (ia[i] === ib[i]) continue;
    const na = /^\d+$/.test(ia[i]);
    const nb = /^\d+$/.test(ib[i]);
    if (na && nb) {
      const ecart = Number(ia[i]) - Number(ib[i]);
      if (ecart !== 0) return ecart;
      continue; // `01` et `1` : même valeur
    }
    if (na !== nb) return na ? -1 : 1;
    return ia[i] < ib[i] ? -1 : 1;
  }
  return ia.length - ib.length;
}

/** Compare deux versions semver (`0.10.0` > `0.9.2`, `1.0.0` > `1.0.0-beta.2`). */
export function comparerVersions(a, b) {
  const va = decouperVersion(a);
  const vb = decouperVersion(b);
  const na = va.noyau.split('.').map(Number);
  const nb = vb.noyau.split('.').map(Number);
  for (let i = 0; i < 3; i++) {
    if (na[i] !== nb[i]) return na[i] - nb[i];
  }
  if (va.pre === vb.pre) return 0;
  if (va.pre === null) return 1; // une version finale passe devant ses préversions
  if (vb.pre === null) return -1;
  return comparerPreversions(va.pre, vb.pre);
}

/** Ordre d'affichage : système, puis format préféré (installateur avant archive…). */
const ORDRE_OS = { windows: 0, macos: 1, linux: 2 };
const ORDRE_NATURE = {
  installateur: 0,
  'image-disque': 0,
  appimage: 0,
  paquet: 1,
  portable: 2,
  executable: 3,
  archive: 4,
  serveur: 5,
  noeud: 5,
  signature: 6,
};

/** À nature égale : setup.exe avant .msi, .deb avant .rpm. */
const ORDRE_FORMAT = { exe: 0, msi: 1, msix: 2, deb: 0, rpm: 1, flatpak: 2 };

/** Puis par architecture : la plus répandue d'abord (sur Mac, Apple Silicon avant Intel). */
const ORDRE_ARCH = { x64: 0, universel: 1, arm64: 2, x86: 3 };
const ORDRE_ARCH_MAC = { arm64: 0, universel: 1, x64: 2 };
const rangArch = (f) => (f.os === 'macos' ? ORDRE_ARCH_MAC : ORDRE_ARCH)[f.arch] ?? 9;

export function comparerFichiers(a, b) {
  return (
    (ORDRE_OS[a.os] ?? 9) - (ORDRE_OS[b.os] ?? 9) ||
    (ORDRE_NATURE[a.nature] ?? 9) - (ORDRE_NATURE[b.nature] ?? 9) ||
    (ORDRE_FORMAT[a.format] ?? 9) - (ORDRE_FORMAT[b.format] ?? 9) ||
    rangArch(a) - rangArch(b) ||
    a.nom.localeCompare(b.nom)
  );
}
