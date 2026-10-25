import { useEffect, useRef } from 'react';

/**
 * Fait apparaître un élément quand il entre à l'écran (classe `revele`, animée en CSS).
 *
 * Astuce React : `useRef` donne accès à l'élément du DOM sans provoquer de nouveau rendu ;
 * l'IntersectionObserver modifie directement sa classe, ce qui évite de rendre à nouveau
 * le composant pour une simple animation.
 */
export function useRevele<T extends HTMLElement>() {
  const ref = useRef<T>(null);

  useEffect(() => {
    const element = ref.current;
    if (!element) return;
    if (!('IntersectionObserver' in window)) {
      element.classList.add('revele');
      return;
    }
    const observateur = new IntersectionObserver(
      ([entree]) => {
        if (entree.isIntersecting) {
          element.classList.add('revele');
          observateur.disconnect();
        }
      },
      { rootMargin: '0px 0px -8% 0px' },
    );
    observateur.observe(element);
    return () => observateur.disconnect();
  }, []);

  return ref;
}
