// Types du contrat du crate `bestiaire-coverage` (sérialisation serde : camelCase, énumérations
// en kebab-case, champs à zéro ou absents omis). Modifier les deux ensemble.

/* --- Erreurs -------------------------------------------------------------------------- */

export type CoverageErrorCode = 'invalidReport' | 'unknownFormat' | 'io';

/** Tous les codes (`ErrorCode::ALL`), pour vérifier que l'application les traduit tous. */
export const COVERAGE_ERROR_CODES: readonly CoverageErrorCode[] = [
  'invalidReport',
  'unknownFormat',
  'io',
];

export interface CoverageError {
  code: CoverageErrorCode;
  subject?: string;
  detail?: string;
}

/* --- Rapports ------------------------------------------------------------------------- */

export type CoverageFormat = 'cobertura' | 'open-cover' | 'lcov' | 'istanbul';

/** Une ligne instrumentée. */
export interface LineCoverage {
  /** 1 pour la première ligne. */
  line: number;
  /** Nombre de passages (0 : jamais exécutée). */
  hits: number;
  /** Branches de la condition de la ligne (absent : aucune). */
  branches?: number;
  /** Branches prises au moins une fois. */
  coveredBranches?: number;
}

/** État d'une ligne, pour la gouttière d'un éditeur. */
export type LineStatus = 'covered' | 'partial' | 'uncovered';

export interface FileCoverage {
  /** Séparateurs `/`, absolu une fois résolu par le moteur. */
  path: string;
  /** Assembly (Cobertura `package`, OpenCover `ModuleName`) ; absent pour LCOV et Istanbul. */
  package?: string;
  /** Lignes instrumentées, dans l'ordre, chacune une fois. */
  lines: LineCoverage[];
}

/** Fichiers dans l'ordre des chemins, chacun une fois. */
export interface CoverageReport {
  files: FileCoverage[];
}

export interface Totals {
  lines: number;
  coveredLines: number;
  branches: number;
  coveredBranches: number;
}

/* --- Diff ----------------------------------------------------------------------------- */

export interface ChangedLines {
  path: string;
  lines: number[];
}

export interface DiffFile {
  path: string;
  coverable: number;
  covered: number;
  uncovered: number[];
  partial: number[];
}

export interface DiffCoverage {
  files: DiffFile[];
  coverable: number;
  covered: number;
}
