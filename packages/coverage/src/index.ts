// Couverture de code de la suite Bestiaire côté interface (docs/KIT.md) : types du contrat du
// crate `bestiaire-coverage` (rapports, lignes, branches, diff), état des lignes, totaux, fusion
// et tri des fichiers. Fonctions pures, sans React ni texte.

export { diffCoverage, escapeXml, formatRate, normalizePath, toCobertura } from './export';
export {
  addTotals,
  branchRate,
  compareRows,
  EMPTY_TOTALS,
  fileTotals,
  findLine,
  lineRate,
  lineStatus,
  mergeReports,
  reportTotals,
  type CoverageRow,
  type CoverageSortKey,
} from './summary';
export {
  COVERAGE_ERROR_CODES,
  type ChangedLines,
  type CoverageError,
  type CoverageErrorCode,
  type CoverageFormat,
  type CoverageReport,
  type DiffCoverage,
  type DiffFile,
  type FileCoverage,
  type LineCoverage,
  type LineStatus,
  type Totals,
} from './types';
