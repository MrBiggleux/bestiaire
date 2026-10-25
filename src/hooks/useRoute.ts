import { useSyncExternalStore } from 'react';
import { abonner, hashCourant, lireRoute, type Route } from '../lib/navigation';

/**
 * La page courante, d'après l'ancre de l'adresse.
 *
 * Astuce React : `useSyncExternalStore` branche un composant sur une source extérieure à
 * React (ici l'adresse du navigateur) ; c'est la façon recommandée plutôt qu'un
 * `useState` + `useEffect` qui écouterait `hashchange` (risque d'affichage incohérent).
 * Il compare les instantanés avec `Object.is` : on lit donc une chaîne (l'ancre), et la
 * route est dérivée à chaque rendu, sans objet recréé dans l'instantané.
 */
export function useRoute(): Route {
  const hash = useSyncExternalStore(abonner, hashCourant);
  return lireRoute(hash);
}
