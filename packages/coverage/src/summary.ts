// Mêmes lectures que le crate `bestiaire-coverage` (`model.rs`) : état d'une ligne, totaux,
// fusion de plusieurs exécutions ; et le tri des fichiers d'un panneau de couverture.

import type { CoverageReport, FileCoverage, LineCoverage, LineStatus, Totals } from './types';

export const EMPTY_TOTALS: Readonly<Totals> = Object.freeze({
  lines: 0,
  coveredLines: 0,
  branches: 0,
  coveredBranches: 0,
});

/** Jamais exécutée, exécutée avec une branche jamais prise, ou couverte. */
export function lineStatus(line: LineCoverage): LineStatus {
  if (line.hits === 0) return 'uncovered';
  if ((line.coveredBranches ?? 0) < (line.branches ?? 0)) return 'partial';
  return 'covered';
}

export function fileTotals(file: FileCoverage): Totals {
  const totals = { ...EMPTY_TOTALS };
  for (const line of file.lines) {
    totals.lines += 1;
    if (line.hits > 0) totals.coveredLines += 1;
    totals.branches += line.branches ?? 0;
    totals.coveredBranches += line.coveredBranches ?? 0;
  }
  return totals;
}

export function addTotals(a: Totals, b: Totals): Totals {
  return {
    lines: a.lines + b.lines,
    coveredLines: a.coveredLines + b.coveredLines,
    branches: a.branches + b.branches,
    coveredBranches: a.coveredBranches + b.coveredBranches,
  };
}

export function reportTotals(report: CoverageReport): Totals {
  return report.files.reduce((sum, file) => addTotals(sum, fileTotals(file)), { ...EMPTY_TOTALS });
}

/** Part des lignes couvertes (0 à 1) ; `null` sans ligne instrumentée. */
export const lineRate = (t: Totals): number | null => (t.lines ? t.coveredLines / t.lines : null);

/** Part des branches prises (0 à 1) ; `null` sans branche. */
export const branchRate = (t: Totals): number | null =>
  t.branches ? t.coveredBranches / t.branches : null;

/**
 * Réunit des rapports d'exécutions différentes (un projet de tests chacun) : les passages
 * s'additionnent, le plus grand nombre de branches prises est gardé (borne basse), comme
 * `CoverageReport::merge`.
 */
export function mergeReports(reports: readonly CoverageReport[]): CoverageReport {
  if (reports.length === 1) return reports[0];
  const files = new Map<string, { package?: string; lines: Map<number, LineCoverage> }>();
  for (const report of reports)
    for (const file of report.files) {
      let entry = files.get(file.path);
      if (!entry) {
        entry = { lines: new Map() };
        if (file.package) entry.package = file.package;
        files.set(file.path, entry);
      } else if (!entry.package && file.package) entry.package = file.package;
      for (const line of file.lines) {
        const known = entry.lines.get(line.line);
        if (!known) {
          entry.lines.set(line.line, line);
          continue;
        }
        const branches = Math.max(known.branches ?? 0, line.branches ?? 0);
        const merged: LineCoverage = { line: line.line, hits: known.hits + line.hits };
        if (branches) {
          merged.branches = branches;
          merged.coveredBranches = Math.min(
            branches,
            Math.max(known.coveredBranches ?? 0, line.coveredBranches ?? 0),
          );
        }
        entry.lines.set(line.line, merged);
      }
    }
  return {
    files: [...files.entries()]
      .sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0))
      .map(([path, entry]) => ({
        path,
        ...(entry.package ? { package: entry.package } : {}),
        lines: [...entry.lines.values()].sort((a, b) => a.line - b.line),
      })),
  };
}

/** La ligne `line` d'un fichier si elle est instrumentée (recherche dichotomique). */
export function findLine(file: FileCoverage, line: number): LineCoverage | undefined {
  let low = 0;
  let high = file.lines.length - 1;
  while (low <= high) {
    const middle = (low + high) >> 1;
    const current = file.lines[middle];
    if (current.line === line) return current;
    if (current.line < line) low = middle + 1;
    else high = middle - 1;
  }
  return undefined;
}

export type CoverageSortKey = 'name' | 'lines' | 'branches' | 'uncovered';

/** Un fichier (ou un groupe) d'un panneau de couverture, avec ses totaux. */
export interface CoverageRow {
  name: string;
  totals: Totals;
}

/**
 * Comparaison pour trier les lignes d'un panneau : par nom, par taux de lignes ou de branches
 * (sans branche : après les autres), ou par nombre de lignes non couvertes ; à égalité, par nom.
 */
export function compareRows(key: CoverageSortKey, descending = false) {
  const byName = (a: CoverageRow, b: CoverageRow) =>
    a.name.localeCompare(b.name, undefined, { numeric: true, sensitivity: 'base' });
  const value = (row: CoverageRow): number | null => {
    switch (key) {
      case 'lines':
        return lineRate(row.totals);
      case 'branches':
        return branchRate(row.totals);
      case 'uncovered':
        return row.totals.lines - row.totals.coveredLines;
      default:
        return null;
    }
  };
  return (a: CoverageRow, b: CoverageRow): number => {
    if (key === 'name') return descending ? byName(b, a) : byName(a, b);
    const va = value(a);
    const vb = value(b);
    if (va === null || vb === null) {
      if (va !== vb) return va === null ? 1 : -1;
      return byName(a, b);
    }
    const order = descending ? vb - va : va - vb;
    return order || byName(a, b);
  };
}
