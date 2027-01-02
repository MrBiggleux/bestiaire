import { useEffect, useRef } from 'react';

/**
 * Met en pause les animations CSS d'un élément (classe `en-pause`, voir site.css) tant qu'il
 * est hors de l'écran ou que l'onglet est caché : une animation continue que personne ne voit
 * ne doit pas occuper le navigateur.
 *
 * Astuce React : comme dans `useRevele`, l'observateur modifie directement la classe de
 * l'élément (obtenu par `useRef`) ; aucun état, donc aucun nouveau rendu du composant. La
 * fonction renvoyée par l'effet défait tout au démontage.
 */
export function usePauseHorsEcran<T extends HTMLElement>() {
  const ref = useRef<T>(null);

  useEffect(() => {
    const element = ref.current;
    // Sans IntersectionObserver (très vieux navigateur), l'animation tourne simplement toujours.
    if (!element || !('IntersectionObserver' in window)) return;
    let aLEcran = true;
    const appliquer = () => element.classList.toggle('en-pause', !aLEcran || document.hidden);
    const observateur = new IntersectionObserver(([entree]) => {
      aLEcran = entree.isIntersecting;
      appliquer();
    });
    observateur.observe(element);
    document.addEventListener('visibilitychange', appliquer);
    return () => {
      observateur.disconnect();
      document.removeEventListener('visibilitychange', appliquer);
      element.classList.remove('en-pause');
    };
  }, []);

  return ref;
}
