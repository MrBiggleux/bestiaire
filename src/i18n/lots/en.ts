/**
 * Lot des textes en anglais : interface et applications réunies, pour ne faire qu'un fichier à
 * charger par langue (`chargerTextes`, src/i18n/index.ts).
 */
import { applicationsEn } from '../applications/en';
import type { Textes } from '../index';
import { en } from '../locales/en';

export const textes: Textes = { messages: en, applications: applicationsEn };
