/**
 * Traductions du site (français, anglais, serbe en alphabet latin), sur le modèle des applications
 * de la suite :
 *
 * - `locales/fr.ts` est la référence : son type définit les clés (`Messages`). Une autre
 *   langue doit les fournir toutes, sinon TypeScript refuse de compiler.
 * - Les textes des applications sont dans `applications/<langue>.ts` (`TextesApplications`),
 *   réunis aux données de src/data/applications.ts par `useCatalogue()`.
 * - Variables : `{nom}` dans un texte, remplacées par `t('cle', { nom })`.
 * - Une seule langue est chargée : chaque langue est un lot à part (`lots/<langue>.ts`,
 *   interface et applications), demandé par `chargerTextes` quand il sert. Le navigateur ne
 *   télécharge pas les deux langues que le visiteur ne lit pas.
 *
 * La langue est celle du navigateur, jusqu'à ce que le visiteur en choisisse une (mémorisée).
 */
import { use, useCallback, useMemo, useSyncExternalStore } from 'react';
import {
  APPLICATIONS_VISIBLES,
  avecTextes,
  type Application,
  type TextesApplications,
} from '../data/applications';
import { infoLangue, langueDuNavigateur, LANGUES, type Langue } from './langues';
// Le type seulement : le français n'est pas importé ici, il se charge comme les autres langues.
import type { fr } from './locales/fr';

export { LANGUES, infoLangue, type Langue } from './langues';

/** Même forme que le français, avec des textes quelconques. */
export type Messages = { [Zone in keyof typeof fr]: Record<keyof (typeof fr)[Zone], string> };

/** Toutes les clés : 'accueil.surtitre', 'fichiers.mo'… (autocomplétées par l'éditeur). */
export type CleMessage = {
  [Zone in keyof typeof fr & string]: `${Zone}.${keyof (typeof fr)[Zone] & string}`;
}[keyof typeof fr & string];

export type Parametres = Record<string, string | number>;

/** Les textes d'une langue : ceux de l'interface et ceux des applications. */
export interface Textes {
  messages: Messages;
  applications: TextesApplications;
}

/* ── Lots de textes : un par langue, chargé à la demande ── */

/**
 * `import()` d'un chemin écrit en toutes lettres : Vite en fait un fichier à part par langue
 * (`assets/fr-….js`), que le navigateur ne demande que si la fonction est appelée.
 */
const LOTS: Record<Langue, () => Promise<{ textes: Textes }>> = {
  fr: () => import('./lots/fr'),
  en: () => import('./lots/en'),
  sr: () => import('./lots/sr'),
};

/** Chargements en cours ou terminés, et textes déjà arrivés. */
const chargements = new Map<Langue, Promise<Textes>>();
const charges = new Map<Langue, Textes>();

/**
 * Les textes d'une langue, chargés une seule fois : la promesse est gardée, comme celle du
 * manifeste (src/lib/telechargements.ts), et les textes arrivés restent dans `charges`.
 */
export function chargerTextes(langue: Langue): Promise<Textes> {
  let chargement = chargements.get(langue);
  if (!chargement) {
    chargement = LOTS[langue]().then(({ textes }) => {
      charges.set(langue, textes);
      return textes;
    });
    // Lot introuvable (réseau coupé) : on l'oublie, pour qu'un nouvel essai soit possible.
    chargement.catch(() => chargements.delete(langue));
    chargements.set(langue, chargement);
  }
  return chargement;
}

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
/** Dernière langue demandée : deux choix rapprochés ne se doublent pas à l'arrivée des lots. */
let langueDemandee: Langue = langueCourante;

let premierChargement: Promise<Textes> | null = null;

/**
 * Les textes de la langue du premier affichage. main.tsx l'appelle avant le premier rendu, pour
 * que la demande parte au plus tôt ; `useTextes` lit ensuite la même promesse avec `use()`.
 */
export function chargerLangueInitiale(): Promise<Textes> {
  premierChargement ??= chargerTextes(langueCourante);
  return premierChargement;
}

/**
 * Change de langue. Le lot de la nouvelle langue est d'abord chargé, et la page ne bascule
 * qu'à son arrivée : elle reste lisible dans la langue en cours, sans passage à vide ni texte
 * dans une autre langue. Si le lot n'arrive pas (réseau coupé), rien ne change.
 */
export function choisirLangue(langue: Langue): Promise<void> {
  langueDemandee = langue;
  return chargerTextes(langue).then(
    () => {
      if (langueDemandee !== langue || langueCourante === langue) return;
      langueCourante = langue;
      poserLang(langue);
      try {
        localStorage.setItem(CLE, langue);
      } catch {
        // Sans stockage, le choix vaut pour la visite en cours.
      }
      abonnes.forEach((rappel) => rappel());
    },
    () => {
      // Lot introuvable : la langue affichée reste la même.
    },
  );
}

function abonner(rappel: () => void) {
  abonnes.add(rappel);
  return () => abonnes.delete(rappel);
}

/**
 * Le texte d'une clé dans les messages d'une langue (`(await chargerTextes('fr')).messages`),
 * variables remplacées. TypeScript garantit que chaque langue a toutes les clés ; une clé
 * malgré tout absente s'affiche telle quelle.
 */
export function traduire(messages: Messages, cle: CleMessage, parametres?: Parametres): string {
  const [zone, nom] = cle.split('.') as [keyof Messages, string];
  const texte = (messages[zone] as Record<string, string> | undefined)?.[nom] ?? cle;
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
 * Les textes de la langue courante.
 *
 * Astuce React : `use()` (React 19) lit une promesse. Tant que le lot de la langue du premier
 * affichage n'est pas arrivé, le composant est « suspendu » et React affiche le `fallback` du
 * <Suspense> le plus proche (celui de main.tsx) ; le lot étant demandé avant le premier rendu,
 * l'attente est brève. `use()` reçoit toujours cette même promesse : une fois résolue, elle ne
 * suspend plus rien. Les langues choisies ensuite ne passent pas par `use()` : `choisirLangue`
 * attend leur lot avant de prévenir React, elles sont donc déjà dans `charges`. (Appeler `use()`
 * seulement quand les textes manquent ne marche pas : React exige qu'un composant suspendu par
 * `use()` le rappelle à l'identique quand il reprend.)
 */
function useTextes(): Textes {
  const langue = useLangue();
  const initiaux = use(chargerLangueInitiale());
  return charges.get(langue) ?? initiaux;
}

/**
 * La fonction de traduction de la langue courante.
 *
 * Astuce React : `useCallback` renvoie la même fonction tant que la langue ne change pas ;
 * un composant enfant mémorisé (`memo`) qui la reçoit en prop n'est donc pas rendu à nouveau
 * pour rien.
 */
export function useT() {
  const { messages } = useTextes();
  return useCallback(
    (cle: CleMessage, parametres?: Parametres) => traduire(messages, cle, parametres),
    [messages],
  );
}

/** Locale de la langue courante (`fr-FR`, `en-GB`, `sr-Latn-RS`), pour les nombres et les dates. */
export function useLocale(): string {
  return infoLangue(useLangue()).locale;
}

/** Le catalogue des applications avec leurs textes dans la langue courante. */
export function useCatalogue(): Application[] {
  const { applications } = useTextes();
  // Astuce React : `useMemo` ne refait la fusion que si la langue change, au lieu de recréer
  // les objets à chaque rendu. Seules les applications publiées (publication.json) sont présentées.
  return useMemo(
    () => APPLICATIONS_VISIBLES.map((app) => avecTextes(app, applications[app.id])),
    [applications],
  );
}
