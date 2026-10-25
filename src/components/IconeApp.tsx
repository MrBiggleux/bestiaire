import type { Application } from '../data/applications';

interface Props {
  app: Application;
  taille?: number;
  /**
   * Nom de transition partagé entre la carte de l'application et l'en-tête de sa page :
   * le navigateur anime l'icône de l'une à l'autre. Un seul élément visible par nom.
   */
  transition?: boolean;
  className?: string;
}

export function IconeApp({ app, taille = 64, transition, className }: Props) {
  return (
    <img
      className={`icone-app ${className ?? ''}`}
      src={`apps/${app.id}.svg`}
      width={taille}
      height={taille}
      alt=""
      draggable={false}
      style={transition ? { viewTransitionName: `icone-${app.id}` } : undefined}
    />
  );
}
