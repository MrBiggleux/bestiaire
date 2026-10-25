import { useCallback, useEffect, useState } from 'react';

/** Choix du visiteur : suivre le système, ou imposer le clair ou le sombre. */
export type ChoixTheme = 'systeme' | 'clair' | 'sombre';

const CLE = 'bestiaire-theme';
const requeteSombre = '(prefers-color-scheme: dark)';

function lireChoix(): ChoixTheme {
  try {
    const valeur = localStorage.getItem(CLE);
    if (valeur === 'clair' || valeur === 'sombre') return valeur;
  } catch {
    // Stockage indisponible (navigation privée, données bloquées) : on suit le système.
  }
  return 'systeme';
}

function appliquer(choix: ChoixTheme) {
  const sombre =
    choix === 'sombre' || (choix === 'systeme' && window.matchMedia(requeteSombre).matches);
  // Même attribut que les applications de la suite (data-kind) ; index.html le pose aussi
  // avant le premier affichage pour éviter un éclair du mauvais thème.
  document.documentElement.dataset.kind = sombre ? 'dark' : 'light';
}

/** Thème du site, mémorisé dans le navigateur ; suit le système tant qu'on ne choisit rien. */
export function useTheme() {
  const [choix, setChoix] = useState<ChoixTheme>(lireChoix);

  useEffect(() => {
    appliquer(choix);
    if (choix !== 'systeme') return;
    // Astuce React : la fonction renvoyée par un effet est son « nettoyage », appelé avant
    // l'effet suivant ou au démontage ; on y retire l'écouteur posé ici.
    const media = window.matchMedia(requeteSombre);
    const suivre = () => appliquer('systeme');
    media.addEventListener('change', suivre);
    return () => media.removeEventListener('change', suivre);
  }, [choix]);

  const choisir = useCallback((suivant: ChoixTheme) => {
    setChoix(suivant);
    try {
      if (suivant === 'systeme') localStorage.removeItem(CLE);
      else localStorage.setItem(CLE, suivant);
    } catch {
      // Sans stockage, le choix vaut pour la visite en cours.
    }
  }, []);

  return { choix, choisir };
}
