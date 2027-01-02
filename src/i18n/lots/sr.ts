/**
 * Lot des textes en serbe (alphabet latin) : interface et applications réunies, pour ne faire qu'un fichier à
 * charger par langue (`chargerTextes`, src/i18n/index.ts).
 */
import { applicationsSr } from '../applications/sr';
import type { Textes } from '../index';
import { sr } from '../locales/sr';

export const textes: Textes = { messages: sr, applications: applicationsSr };
