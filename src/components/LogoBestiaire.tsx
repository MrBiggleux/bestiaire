import { APPLICATIONS_VISIBLES } from '../data/applications';

/**
 * Emblème de la suite : une fleur, un pétale par application présentée, à sa couleur.
 * (public/bestiaire.svg en est la version figée, pour l'onglet du navigateur : produite par
 * scripts/embleme.mjs avec les mêmes proportions.)
 */
export function LogoBestiaire({
  taille = 32,
  anime = false,
}: {
  taille?: number;
  anime?: boolean;
}) {
  return (
    <svg
      className={`logo-bestiaire${anime ? ' logo-anime' : ''}`}
      width={taille}
      height={taille}
      viewBox="-32 -32 64 64"
      aria-hidden
    >
      {APPLICATIONS_VISIBLES.map((app, i) => (
        <g key={app.id} transform={`rotate(${(i * 360) / APPLICATIONS_VISIBLES.length})`}>
          <ellipse
            className="petale"
            data-app={app.id}
            cx="0"
            cy="-15"
            rx="8.5"
            ry="14"
            style={{ animationDelay: `${i * 90}ms` }}
          />
        </g>
      ))}
      <circle className="coeur" r="6" />
    </svg>
  );
}
