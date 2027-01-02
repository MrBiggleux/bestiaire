import { FR, GB, RS } from 'country-flag-icons/react/3x2';

export interface InfoLangue {
  code: string;
  /** Nom de la langue dans cette langue. */
  nom: string;
  /** Pour l'attribut `lang` de la page, les nombres et les dates. */
  locale: string;
  /** Drapeau en SVG, comme dans Datanuki (les drapeaux emoji ne s'affichent pas sous Windows). */
  drapeau: typeof FR;
}

/**
 * Mêmes langues, mêmes locales et même ordre que les applications de la suite. Ici, ce qui
 * sert à les présenter (nom, drapeau, locale) ; leurs textes sont dans un lot par langue
 * (`lots/<langue>.ts`), chargé à la demande par `chargerTextes` (index.ts).
 */
export const LANGUES = [
  { code: 'fr', nom: 'Français', locale: 'fr-FR', drapeau: FR },
  { code: 'en', nom: 'English', locale: 'en-GB', drapeau: GB },
  { code: 'sr', nom: 'Srpski', locale: 'sr-Latn-RS', drapeau: RS },
] as const satisfies readonly InfoLangue[];

export type Langue = (typeof LANGUES)[number]['code'];

export const infoLangue = (code: string): InfoLangue =>
  LANGUES.find((l) => l.code === code) ?? LANGUES[0];

/**
 * Langue préférée du navigateur parmi celles du site, sinon l'anglais. Le serbe couvre aussi
 * les variantes proches écrites en alphabet latin (`sh`, `sr-Latn`…).
 */
export function langueDuNavigateur(preferees: readonly string[]): Langue {
  for (const etiquette of preferees) {
    const code = etiquette.toLowerCase();
    if (code.startsWith('fr')) return 'fr';
    if (code.startsWith('en')) return 'en';
    if (code.startsWith('sr') || code.startsWith('sh')) return 'sr';
  }
  return 'en';
}
