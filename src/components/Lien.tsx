import type { ComponentProps, MouseEvent } from 'react';
import { naviguer } from '../lib/navigation';

/**
 * Lien interne (`#/…`) : navigation animée au clic, mais un vrai <a href> pour le reste
 * (ouvrir dans un nouvel onglet, copier le lien, lecteurs d'écran).
 *
 * Astuce React : depuis React 19, `ref` est une prop comme une autre ; plus besoin de
 * `forwardRef` pour qu'elle atteigne le <a> (elle passe avec `...props`).
 */
export function Lien({ href, onClick, ...props }: ComponentProps<'a'> & { href: string }) {
  const clic = (evenement: MouseEvent<HTMLAnchorElement>) => {
    onClick?.(evenement);
    const modifie =
      evenement.metaKey ||
      evenement.ctrlKey ||
      evenement.shiftKey ||
      evenement.altKey ||
      evenement.button !== 0;
    if (evenement.defaultPrevented || modifie) return;
    evenement.preventDefault();
    naviguer(href);
  };
  return <a href={href} onClick={clic} {...props} />;
}
