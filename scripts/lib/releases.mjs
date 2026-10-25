/**
 * Choix des releases GitHub à recopier dans l'arborescence des téléchargements : version lue
 * dans le tag, releases retenues, fichiers utiles. Module sans entrée-sortie, partagé par
 * scripts/recuperer-releases.mjs et ses tests.
 */
import { comparerVersions, decrireFichier } from './fichiers.mjs';

/**
 * Version d'un tag : `v0.3.0`, `0.3.0`, `loggy-v0.1.0` (release-please avec composant),
 * `gitsune-v1.0.0-beta.1`. `null` si le tag ne se termine pas par une version.
 */
export function versionDepuisTag(tag) {
  const trouve = /(?:^|[^0-9A-Za-z.])v?(\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?)$/.exec(tag ?? '');
  return trouve ? trouve[1] : null;
}

/** Fichiers d'une release à proposer (installateurs), sans signatures ni latest.json. */
export function fichiersUtiles(release) {
  return (release.assets ?? []).filter((asset) => decrireFichier(asset.name) !== null);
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
