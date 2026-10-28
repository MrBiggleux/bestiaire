/**
 * Choix des releases GitHub à recopier dans l'arborescence des téléchargements : version lue
 * dans le tag, releases retenues, fichiers utiles. Module sans entrée-sortie, partagé par
 * scripts/recuperer-releases.mjs et ses tests.
 */
import { comparerVersions, decrireFichier } from './fichiers.mjs';
import { FICHIERS_FRAICHEUR } from './mises-a-jour.mjs';

/**
 * Version d'un tag : `v0.3.0`, `0.3.0`, `loggy-v0.1.0` (release-please avec composant),
 * `gitsune-v1.0.0-beta.1`. `null` si le tag ne se termine pas par une version.
 */
export function versionDepuisTag(tag) {
  const trouve = /(?:^|[^0-9A-Za-z.])v?(\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?)$/.exec(tag ?? '');
  return trouve ? trouve[1] : null;
}

/**
 * Fichiers d'une release à recopier : les installateurs, sans signatures ni latest.json. Pour
 * une application qui se met à jour depuis le site (`miseAJour`), aussi les archives macOS
 * `.app.tar.gz` et la signature (`.sig`) de chacun de ces fichiers.
 */
export function fichiersUtiles(release, { miseAJour = false } = {}) {
  const assets = release.assets ?? [];
  const installateurs = assets.filter((asset) => decrireFichier(asset.name) !== null);
  if (!miseAJour) return installateurs;
  const archives = assets.filter((asset) => /\.app\.tar\.gz$/i.test(asset.name));
  const signes = new Set([...installateurs, ...archives].map((asset) => asset.name));
  const signatures = assets.filter(
    (asset) => /\.sig$/i.test(asset.name) && signes.has(asset.name.slice(0, -'.sig'.length)),
  );
  return [...installateurs, ...archives, ...signatures];
}

/**
 * Fichiers de fraîcheur (`freshness.json` et sa signature, produits et signés par
 * l'application) de la release la plus récente qui en a : `{ version, assets }`, ou `null`.
 */
export function fraicheurDepuisReleases(releases) {
  const candidates = releases
    .filter((release) => !release.draft && versionDepuisTag(release.tag_name))
    .filter((release) => (release.assets ?? []).some((a) => a.name === FICHIERS_FRAICHEUR[0]))
    .sort((a, b) => comparerVersions(versionDepuisTag(b.tag_name), versionDepuisTag(a.tag_name)));
  const release = candidates[0];
  if (!release) return null;
  return {
    version: versionDepuisTag(release.tag_name),
    assets: FICHIERS_FRAICHEUR.map((nom) => release.assets.find((a) => a.name === nom)).filter(
      Boolean,
    ),
  };
}

/**
 * Releases à publier, de la plus récente à la plus ancienne : publiées (pas de brouillon),
 * avec une version dans le tag et au moins un installateur, une seule par version, `max` au
 * plus. La dernière version finale est toujours gardée, même derrière des préversions.
 */
export function choisirReleases(releases, max) {
  const parVersion = new Map();
  for (const release of releases) {
    if (release.draft) continue;
    const version = versionDepuisTag(release.tag_name);
    if (!version || parVersion.has(version)) continue;
    if (fichiersUtiles(release).length === 0) continue;
    parVersion.set(version, { version, release });
  }
  const triees = [...parVersion.values()].sort((a, b) => comparerVersions(b.version, a.version));
  const retenues = triees.slice(0, Math.max(1, max));
  const finale = triees.find((r) => !r.version.includes('-'));
  if (finale && !retenues.includes(finale)) retenues[retenues.length - 1] = finale;
  return retenues;
}

/**
 * Notes d'une release, prêtes pour le site : le texte écrit pour GitHub, débarrassé de ce
 * qui n'a de sens que là-bas ou que le site affiche déjà.
 *
 * - liens : leur texte seul (les dépôts sont privés, leurs liens mèneraient à une erreur 404) ;
 *   références de commits de release-please (`([5f40059](…))`) retirées ;
 * - tableaux (liste des fichiers), blocs `<details>` (installation), commentaires HTML,
 *   « Full Changelog », lignes réduites à une adresse ou à « Jalon : … » retirés ;
 * - titre sans contenu propre, suivi d'un titre plus profond (« ## [0.2.0](…) (date) » de
 *   release-please, « ## Contenu de la version » de Galerisu) ou en tête (« **App 1.0** — … ») :
 *   le site affiche déjà la version et sa date.
 */
export function nettoyerNotes(texte, version) {
  let notes = (texte ?? '').replace(/\r\n?/g, '\n');
  notes = notes.replace(/<!--[\s\S]*?-->/g, '');
  notes = notes.replace(/<details>[\s\S]*?<\/details>/gi, '');
  notes = notes.replace(/\s*\(\[[0-9a-f]{7,40}\]\([^)]*\)\)/g, '');
  notes = notes.replace(/!?\[([^\]]*)\]\([^)]*\)/g, '$1');

  const lignes = notes
    .split('\n')
    .filter((ligne) => {
      const l = ligne.trim();
      if (l.startsWith('|')) return false;
      if (/^\*\*full changelog\*\*/i.test(l)) return false;
      if (/^(jalon|milestone)\s*:/i.test(l)) return false;
      if (/^<?https?:\/\/\S+>?$/.test(l)) return false;
      return true;
    })
    .map((ligne) => ligne.replace(/\s+$/, ''));

  // Première ligne qui ne fait qu'annoncer la version (titre ou ligne en gras).
  const premiere = lignes.findIndex((l) => l.trim() !== '');
  if (premiere >= 0 && version && lignes[premiere].includes(version)) {
    const l = lignes[premiere].trim();
    if (/^#{1,6}\s/.test(l) || /^\*\*[^*]+\*\*/.test(l)) lignes.splice(premiere, 1);
  }

  // Titres vides : suivis directement d'un titre plus profond.
  const niveau = (l) => /^(#{1,6})\s/.exec(l.trim())?.[1].length ?? 0;
  const gardees = lignes.filter((ligne, i) => {
    const n = niveau(ligne);
    if (!n) return true;
    const suivante = lignes.slice(i + 1).find((l) => l.trim() !== '');
    return !(suivante && niveau(suivante) > n);
  });

  return gardees
    .join('\n')
    .replace(/\n{3,}/g, '\n\n')
    .trim();
}

/**
 * Historique des notes de version d'une application : toutes les releases publiées (pas
 * seulement celles dont le site garde les installateurs), de la plus récente à la plus
 * ancienne, `max` au plus.
 */
export function historiqueDepuisReleases(releases, max = 100) {
  const parVersion = new Map();
  for (const release of releases) {
    if (release.draft) continue;
    const version = versionDepuisTag(release.tag_name);
    if (!version || parVersion.has(version)) continue;
    parVersion.set(version, {
      version,
      date: (release.published_at ?? release.created_at ?? '').slice(0, 10),
      prerelease: Boolean(release.prerelease) || version.includes('-'),
      notes: nettoyerNotes(release.body, version),
    });
  }
  return [...parVersion.values()]
    .sort((a, b) => comparerVersions(b.version, a.version))
    .slice(0, max);
}
