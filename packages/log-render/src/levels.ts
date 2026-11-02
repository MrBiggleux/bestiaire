// Niveaux communs et teintes des badges, repris de Loginu (`src/lib/rules.ts`, 0239938). La
// table des noms est celle du moteur (`LEVEL_NAMES` de `crates/bestiaire-logparse/src/level.rs`),
// copiée dans `builtin.json` : une seule table pour le moteur et les interfaces.

import builtin from './builtin.json';

/** Niveaux communs, du plus détaillé au plus grave. */
export type Level = 'TRACE' | 'DEBUG' | 'INFO' | 'WARN' | 'ERROR' | 'FATAL';

/** Teinte d'un niveau : classes `tone-*` et variables `--error`, `--warn`, `--info`… */
export type LevelTone = 'error' | 'warn' | 'info' | 'debug' | 'trace';

export const LEVELS: Level[] = ['TRACE', 'DEBUG', 'INFO', 'WARN', 'ERROR', 'FATAL'];

/**
 * Noms de niveau de chaque format → niveau commun. TRCE, DBUG, FAIL, CRIT : console .NET ;
 * VRB, DBG, INF, WRN, ERR, FTL : Serilog ; FINE, FINER, FINEST, SEVERE : java.util.logging ;
 * LOG, DEBUG1 à 5 : PostgreSQL ; NOTE, SYSTEM : MySQL ; TRACE1 à 8 : Apache ; FAILED :
 * résumés de build ; une lettre : Android, glog…
 */
export const LEVEL_NAMES = builtin.levels as Record<Level, string[]>;

const LEVEL_INDEX = new Map(
  Object.entries(LEVEL_NAMES).flatMap(([level, names]) => names.map((n) => [n, level as Level])),
);

/** Niveau commun d'un nom de niveau (sans tenir compte de la casse), ou `null` s'il est inconnu. */
export const normalizeLevel = (value: string): Level | null =>
  LEVEL_INDEX.get(value.trim().toUpperCase()) ?? null;

const LEVEL_TONES: Record<Level, LevelTone> = {
  TRACE: 'trace',
  DEBUG: 'debug',
  INFO: 'info',
  WARN: 'warn',
  ERROR: 'error',
  FATAL: 'error',
};

/** Teinte du badge de niveau, quel que soit le format (ERROR, ERR, Error, fail…). */
export function levelTone(value: string): LevelTone | null {
  const level = normalizeLevel(value);
  return level && LEVEL_TONES[level];
}
