/**
 * Traductions du site (français, anglais, serbe en alphabet latin), sur le modèle des applications
 * de la suite :
 *
 * - `locales/fr.ts` est la référence : son type définit les clés (`Messages`). Une autre
 *   langue doit les fournir toutes, sinon TypeScript refuse de compiler.
 * - Les textes des applications sont dans `applications/<langue>.ts` (`TextesApplications`),
 *   réunis aux données de src/data/applications.ts par `useCatalogue()`.
 * - Variables : `{nom}` dans un texte, remplacées par `t('cle', { nom })`.
 *
 * La langue est celle du navigateur, jusqu'à ce que le visiteur en choisisse une (mémorisée).
 */
import { useCallback, useMemo, useSyncExternalStore } from 'react';
import { APPLICATIONS_VISIBLES, avecTextes, type Application } from '../data/applications';
import { infoLangue, langueDuNavigateur, LANGUES, type Langue } from './langues';
import { fr } from './locales/fr';

export { LANGUES, infoLangue, type Langue } from './langues';

/** Même forme que le français, avec des textes quelconques. */
export type Messages = { [Zone in keyof typeof fr]: Record<keyof (typeof fr)[Zone], string> };

/** Toutes les clés : 'accueil.surtitre', 'fichiers.mo'… (autocomplétées par l'éditeur). */
export type CleMessage = {
  [Zone in keyof typeof fr & string]: `${Zone}.${keyof (typeof fr)[Zone] & string}`;
}[keyof typeof fr & string];

export type Parametres = Record<string, string | number>;

/* ── Langue courante : petit « store » externe, comme la navigation ── */

const CLE = 'bestiaire-langue';
const abonnes = new Set<() => void>();

function lireLangue(): Langue {
  try {
    const choisie = localStorage.getItem(CLE);
    if (LANGUES.some((l) => l.code === choisie)) return choisie as Langue;
  } catch {
    // Stockage indisponible : langue du navigateur.
  }
  if (typeof navigator === 'undefined') return 'fr';
  return langueDuNavigateur(navigator.languages ?? [navigator.language]);
}

/** Attribut `lang` de la page : lecteurs d'écran, césure, polices. */
function poserLang(langue: Langue) {
  if (typeof document !== 'undefined') document.documentElement.lang = infoLangue(langue).locale;
}

let langueCourante: Langue = lireLangue();
poserLang(langueCourante);

export function choisirLangue(langue: Langue) {
  langueCourante = langue;
  poserLang(langue);
  try {
    localStorage.setItem(CLE, langue);
  } catch {
    // Sans stockage, le choix vaut pour la visite en cours.
  }
  abonnes.forEach((rappel) => rappel());
}

function abonner(rappel: () => void) {
  abonnes.add(rappel);
  return () => abonnes.delete(rappel);
}

export function traduire(langue: string, cle: CleMessage, parametres?: Parametres): string {
  const [zone, nom] = cle.split('.') as [keyof Messages, string];
  const zoneLangue = infoLangue(langue).messages[zone] as Record<string, string>;
  const texte = zoneLangue[nom] ?? (fr[zone] as Record<string, string>)[nom] ?? cle;
  if (!parametres) return texte;
  return texte.replace(/\{(\w+)\}/g, (motif, variable: string) =>
    variable in parametres ? String(parametres[variable]) : motif,
  );
}

/** La langue courante ; le composant se met à jour quand elle change. */
export function useLangue(): Langue {
  return useSyncExternalStore(abonner, () => langueCourante);
}

/**
 * La fonction de traduction de la langue courante.
 *
 * Astuce React : `useCallback` renvoie la même fonction tant que la langue ne change pas ;
 * un composant enfant mémorisé (`memo`) qui la reçoit en prop n'est donc pas rendu à nouveau
 * pour rien.
 */
export function useT() {
  const langue = useLangue();
  return useCallback(
    (cle: CleMessage, parametres?: Parametres) => traduire(langue, cle, parametres),
    [langue],
  );
}

/** Locale de la langue courante (`fr-FR`, `en-GB`, `sr-Latn-RS`), pour les nombres et les dates. */
export function useLocale(): string {
  return infoLangue(useLangue()).locale;
}

/** Le catalogue des applications avec leurs textes dans la langue courante. */
export function useCatalogue(): Application[] {
  const langue = useLangue();
  // Astuce React : `useMemo` ne refait la fusion que si la langue change, au lieu de recréer
  // les objets à chaque rendu. Seules les applications publiées (publication.json) sont présentées.
  return useMemo(() => {
    const textes = infoLangue(langue).applications;
    return APPLICATIONS_VISIBLES.map((app) => avecTextes(app, textes[app.id]));
  }, [langue]);
}
