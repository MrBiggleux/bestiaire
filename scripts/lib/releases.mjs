/**
 * Choix des releases GitHub à recopier dans l'arborescence des téléchargements : version lue
 * dans le tag, releases retenues, fichiers utiles. Module sans entrée-sortie, partagé par
 * scripts/recuperer-releases.mjs et ses tests.
 */
import { comparerVersions, decrireFichiers } from './fichiers.mjs';
import { FICHIERS_FRAICHEUR, estPreversion } from './mises-a-jour.mjs';

/**
 * Version d'un tag : `v0.3.0`, `0.3.0`, `loggy-v0.1.0` (release-please avec composant),
 * `gitsune-v1.0.0-beta.1`. `null` si le tag ne se termine pas par une version.
 */
export function versionDepuisTag(tag) {
  const trouve = /(?:^|[^0-9A-Za-z.])v?(\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?)$/.exec(tag ?? '');
  return trouve ? trouve[1] : null;
}

/**
 * Fichiers d'une release à recopier : les installateurs et la signature `<installateur>.sig`
 * de chacun (vérifiée par le programme de mise à jour des applications), sans latest.json ni
 * signature orpheline (`*.app.tar.gz.sig`). Pour une application servie par
 * tauri-plugin-updater (`miseAJour`, scripts/mises-a-jour.json), aussi les archives macOS
 * `.app.tar.gz` et leur signature.
 */
export function fichiersUtiles(release, { miseAJour = false } = {}) {
  const assets = release.assets ?? [];
  const retenus = new Set(decrireFichiers(assets.map((asset) => asset.name)).map((f) => f.chemin));
  if (miseAJour) {
    const archives = assets.filter((asset) => /\.app\.tar\.gz$/i.test(asset.name));
    for (const archive of archives) {
      retenus.add(archive.name);
      if (assets.some((asset) => asset.name === `${archive.name}.sig`))
        retenus.add(`${archive.name}.sig`);
    }
  }
  return assets.filter((asset) => retenus.has(asset.name));
}

/**
 * Sans empreinte annoncée, un fichier plus petit que cela (signature, manifeste…) est toujours
 * repris : une signature refaite garde la même taille, et le reprendre ne coûte rien.
 */
export const PETIT_FICHIER = 1_000_000;

/**
 * Empreinte SHA-256 qu'annonce GitHub pour un fichier de release (`digest: "sha256:<hex>"`,
 * absente des releases anciennes) : 64 chiffres hexadécimaux en minuscules, ou `null`.
 */
export function empreinteAnnoncee(asset) {
  const trouve = /^sha256:([0-9a-f]{64})$/i.exec(asset?.digest ?? '');
  return trouve ? trouve[1].toLowerCase() : null;
}

/**
 * Le fichier déjà présent est-il encore celui de la release ? `local` : `{ taille, modifie,
 * sha256 }` du fichier sur le disque (`modifie` en millisecondes ; `sha256` n'est utile que si
 * la release annonce une empreinte), `null` s'il manque.
 *
 * - Avec une empreinte annoncée : seule l'égalité des empreintes compte. La taille ne prouve
 *   rien : une signature refaite a la même longueur, un installateur reconstruit peut l'avoir.
 * - Sans empreinte (release ancienne) : un petit fichier est toujours repris ; un gros est gardé
 *   s'il a la même taille et si la release ne l'a pas remplacé depuis qu'il a été téléchargé
 *   (`updated_at` du fichier de la release, pas plus récent que le fichier local).
 */
export function estAJour(asset, local) {
  if (!local || local.taille !== asset.size) return false;
  const annoncee = empreinteAnnoncee(asset);
  if (annoncee) return local.sha256 === annoncee;
  if (asset.size < PETIT_FICHIER) return false;
  const remplace = Date.parse(asset.updated_at ?? '');
  return Number.isFinite(remplace) && Number.isFinite(local.modifie) && remplace <= local.modifie;
}

/**
 * Défaut d'un fichier qui vient d'être téléchargé (`recu` : `{ taille, sha256 }`) : le message
 * de l'erreur, ou `null` s'il est bien celui de la release (taille, et empreinte quand la
 * release en annonce une). Un fichier en défaut n'est jamais gardé.
 */
export function defautDuFichierRecu(asset, recu) {
  if (recu.taille !== asset.size)
    return `${asset.name} : ${recu.taille} octets reçus sur ${asset.size}`;
  const annoncee = empreinteAnnoncee(asset);
  if (annoncee && recu.sha256 !== annoncee)
    return (
      `${asset.name} : empreinte SHA-256 inattendue, fichier refusé ` +
      `(reçue ${recu.sha256}, annoncée par la release ${annoncee})`
    );
  return null;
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
 * plus. La dernière version finale est toujours gardée, même derrière des préversions. Une
 * préversion : un suffixe dans le numéro (`1.0.0-beta.1`) ou la case « pre-release » de GitHub,
 * même sur un tag de version finale (`v1.3.0`) — la règle du canal `stable` des mises à jour
 * (`estPreversion`, scripts/lib/mises-a-jour.mjs).
 */
export function choisirReleases(releases, max) {
  const parVersion = new Map();
  for (const release of releases) {
    if (release.draft) continue;
    const version = versionDepuisTag(release.tag_name);
    if (!version || parVersion.has(version)) continue;
    // Une signature ne vient qu'avec son installateur : aucun fichier retenu, aucun installateur.
    if (fichiersUtiles(release).length === 0) continue;
    parVersion.set(version, { version, release });
  }
  const triees = [...parVersion.values()].sort((a, b) => comparerVersions(b.version, a.version));
  const retenues = triees.slice(0, Math.max(1, max));
  const finale = triees.find(
    (r) => !estPreversion({ version: r.version, prerelease: r.release.prerelease }),
  );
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
      // `created_at` est la date du commit du tag : elle reste juste quand une release est
      // republiée plus tard (dépôt recréé), contrairement à `published_at`.
      date: (release.created_at ?? release.published_at ?? '').slice(0, 10),
      prerelease: Boolean(release.prerelease) || version.includes('-'),
      notes: nettoyerNotes(release.body, version),
    });
  }
  return [...parVersion.values()]
    .sort((a, b) => comparerVersions(b.version, a.version))
    .slice(0, max);
}

/**
 * Historique complété : les entrées de `principal`, puis celles de `complement` dont la
 * version n'y figure pas, de la plus récente à la plus ancienne. Sert à garder les versions
 * publiées depuis un poste (`npm run publication` des applications) à côté de celles des
 * releases, et les `notes.md` des versions présentes à côté d'un `historique.json`.
 */
export function completerHistorique(principal, complement) {
  const versions = new Set((principal ?? []).map((h) => h.version));
  return [
    ...(principal ?? []),
    ...(complement ?? []).filter((h) => h?.version && !versions.has(h.version)),
  ].sort((a, b) => comparerVersions(b.version, a.version));
}
