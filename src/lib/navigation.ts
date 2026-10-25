/**
 * Navigation du site par l'ancre de l'adresse (`#/gitsune`, `#/telechargements`) : le site
 * reste un ensemble de fichiers statiques, servi par n'importe quel serveur, sans règle de
 * réécriture d'URL.
 */
import { flushSync } from 'react-dom';

export type Route =
  | { page: 'accueil' }
  | { page: 'application'; id: string }
  | { page: 'notes'; id: string }
  | { page: 'telechargements'; id?: string };

export function lireRoute(hash: string): Route {
  const [premier, second] = hash.replace(/^#\/?/, '').split('/').filter(Boolean);
  if (!premier) return { page: 'accueil' };
  if (premier === 'telechargements') return { page: 'telechargements', id: second };
  if (second === 'notes') return { page: 'notes', id: premier };
  return { page: 'application', id: premier };
}

export function lienVers(route: Route): string {
  switch (route.page) {
    case 'accueil':
      return '#/';
    case 'application':
      return `#/${route.id}`;
    case 'notes':
      return `#/${route.id}/notes`;
    case 'telechargements':
      return route.id ? `#/telechargements/${route.id}` : '#/telechargements';
  }
}

/* ── Petit « store » externe, lu par useSyncExternalStore (voir hooks/useRoute.ts) ── */

const abonnes = new Set<() => void>();

export function abonner(rappel: () => void): () => void {
  abonnes.add(rappel);
  window.addEventListener('popstate', rappel);
  window.addEventListener('hashchange', rappel);
  return () => {
    abonnes.delete(rappel);
    window.removeEventListener('popstate', rappel);
    window.removeEventListener('hashchange', rappel);
  };
}

export const hashCourant = () => window.location.hash;

const mouvementReduit = () => window.matchMedia('(prefers-reduced-motion: reduce)').matches;

/**
 * Va vers une page, avec une transition animée quand le navigateur sait la faire (View
 * Transitions) : l'icône d'une application glisse de sa carte jusqu'à l'en-tête de sa page.
 *
 * Astuce React : `startViewTransition` photographie la page, appelle la fonction, puis
 * photographie la nouvelle page. Le nouveau rendu doit donc être terminé quand la fonction
 * rend la main : `flushSync` force React à l'appliquer tout de suite, au lieu de le
 * regrouper avec les mises à jour suivantes comme il le fait d'habitude.
 */
export function naviguer(href: string) {
  if (href === window.location.hash || (href === '#/' && !window.location.hash)) {
    window.scrollTo({ top: 0, behavior: 'smooth' });
    return;
  }
  const appliquer = () => {
    history.pushState(null, '', href);
    // Haut de page avant le rendu : une page peut ensuite défiler d'elle-même dans un effet
    // (les téléchargements jusqu'à une application).
    window.scrollTo({ top: 0 });
    flushSync(() => abonnes.forEach((rappel) => rappel()));
  };
  if (document.startViewTransition && !mouvementReduit()) document.startViewTransition(appliquer);
  else appliquer();
}
