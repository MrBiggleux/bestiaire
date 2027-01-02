/**
 * Lot des textes en français : interface et applications réunies, pour ne faire qu'un fichier à
 * charger par langue (`chargerTextes`, src/i18n/index.ts).
 */
import { applicationsFr } from '../applications/fr';
import type { Textes } from '../index';
import { fr } from '../locales/fr';

export const textes: Textes = { messages: fr, applications: applicationsFr };
