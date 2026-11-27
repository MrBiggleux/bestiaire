/**
 * Emblème figé du Bestiaire (`bestiaire.svg`, l'icône de l'onglet du navigateur) : un pétale par
 * application publiée, à sa couleur, autour d'un cœur à l'or du site. Il n'est plus écrit à la
 * main : le build le produit (plugin de vite.config.ts) depuis publication.json et
 * src/styles/themes.css, la seule source des couleurs. Ajouter ou masquer une application ne
 * demande donc rien ici. La version animée et thémée est src/components/LogoBestiaire.tsx.
 */

const COULEUR = /#[0-9a-f]{3,8}\b/i;

/** `--nom` défini dans le premier bloc dont le sélecteur commence par `selecteur`. */
function variable(css, selecteur, nom) {
  let depart = css.indexOf(selecteur);
  while (depart !== -1) {
    const ouverture = css.indexOf('{', depart);
    const fermeture = css.indexOf('}', ouverture);
    const bloc = css.slice(ouverture + 1, fermeture);
    const ligne = bloc.split(';').find((declaration) => declaration.trim().startsWith(`${nom}:`));
    const couleur = ligne?.match(COULEUR)?.[0];
    if (couleur) return couleur;
    depart = css.indexOf(selecteur, fermeture);
  }
  return null;
}

/** Couleur de chaque application (`--app-1` de `[data-app='<id>']`) et or du thème sombre. */
export function couleursEmbleme(css, ids) {
  const petales = ids.map((id) => {
    const couleur = variable(css, `[data-app='${id}']`, '--app-1');
    if (!couleur) throw new Error(`themes.css : pas de --app-1 pour « ${id} ».`);
    return { id, couleur };
  });
  const coeur = variable(css, ':root,', '--accent');
  if (!coeur) throw new Error('themes.css : pas de --accent dans le thème sombre.');
  return { petales, coeur };
}

/** Le SVG de l'emblème, mêmes proportions que LogoBestiaire. */
export function emblemeSvg({ petales, coeur }) {
  const pas = petales.length ? 360 / petales.length : 0;
  const lignes = petales.map(({ couleur }, i) => {
    const rotation = i === 0 ? '' : ` transform="rotate(${+(i * pas).toFixed(3)})"`;
    return `    <ellipse cx="0" cy="-15" rx="8.5" ry="14" fill="${couleur}"${rotation}/>`;
  });
  return [
    '<svg xmlns="http://www.w3.org/2000/svg" viewBox="-32 -32 64 64">',
    '  <!-- Emblème du Bestiaire : un pétale par application publiée, produit par',
    `       scripts/embleme.mjs (${petales.map((p) => p.id).join(', ')}). -->`,
    '  <g opacity="0.95">',
    ...lignes,
    '  </g>',
    `  <circle r="6" fill="${coeur}"/>`,
    '</svg>',
    '',
  ].join('\n');
}
