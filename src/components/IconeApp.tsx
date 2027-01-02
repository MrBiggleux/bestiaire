import type { AppId } from '../data/applications';

interface Props {
  app: { id: AppId };
  taille?: number;
  /**
   * Nom de transition partagé entre la carte de l'application et l'en-tête de sa page :
   * le navigateur anime l'icône de l'une à l'autre. Un seul élément visible par nom.
   */
  transition?: boolean;
  /**
   * Icône sous le premier écran (cartes, pied de page, applications voisines…) : le navigateur
   * ne la demande qu'à l'approche de l'écran (`loading="lazy"`), après ce qui se voit d'abord.
   */
  differee?: boolean;
  className?: string;
}

export function IconeApp({ app, taille = 64, transition, differee, className }: Props) {
  return (
    <img
      className={`icone-app ${className ?? ''}`}
      src={`apps/${app.id}.svg`}
      width={taille}
      height={taille}
      alt=""
      loading={differee ? 'lazy' : undefined}
      decoding="async"
      draggable={false}
      style={transition ? { viewTransitionName: `icone-${app.id}` } : undefined}
    />
  );
}
