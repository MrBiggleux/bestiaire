// Export et couverture d'un diff, mêmes résultats que le crate `bestiaire-coverage`
// (`cobertura::write`, `diff::diff_coverage`) : une application les calcule sans repasser par
// son moteur (le rapport est déjà dans l'interface).

import { addTotals, EMPTY_TOTALS, fileTotals, findLine, lineStatus } from './summary';
import type { ChangedLines, CoverageReport, DiffCoverage, DiffFile, FileCoverage } from './types';

const ESCAPES: Record<string, string> = {
  '<': '&lt;',
  '>': '&gt;',
  '&': '&amp;',
  "'": '&apos;',
  '"': '&quot;',
};

/** Échappe un texte pour un attribut ou un contenu XML (comme `quick_xml::escape::escape`). */
export const escapeXml = (text: string) => text.replace(/[<>&'"]/g, (c) => ESCAPES[c]);

/** Taux à quatre décimales au plus, sans zéros inutiles (`0.5882`, `1`). */
export function formatRate(rate: number): string {
  const text = rate.toFixed(4).replace(/0+$/, '').replace(/\.$/, '');
  return text || '0';
}

const rate = (covered: number, total: number) => (total ? formatRate(covered / total) : '1');

/**
 * Rapport en Cobertura 1.9 (SonarQube, Azure DevOps, GitLab, ReportGenerator…) : un `package`
 * par paquet (`default` sans paquet), une `class` par fichier ; `source` : dossier des chemins
 * relatifs ; `timestamp` : secondes Unix. Même texte que `cobertura::write`.
 */
export function toCobertura(
  report: CoverageReport,
  source: string | null,
  timestamp: number,
): string {
  const totals = report.files.reduce((sum, f) => addTotals(sum, fileTotals(f)), {
    ...EMPTY_TOTALS,
  });
  const out: string[] = ['<?xml version="1.0" encoding="utf-8"?>\n'];
  out.push(
    `<coverage line-rate="${rate(totals.coveredLines, totals.lines)}" branch-rate="${rate(
      totals.coveredBranches,
      totals.branches,
    )}" version="1.9" timestamp="${timestamp}" lines-covered="${totals.coveredLines}" lines-valid="${
      totals.lines
    }" branches-covered="${totals.coveredBranches}" branches-valid="${totals.branches}">\n`,
  );
  out.push('  <sources>\n');
  if (source) out.push(`    <source>${escapeXml(source)}</source>\n`);
  out.push('  </sources>\n  <packages>\n');
  const packages = new Map<string, FileCoverage[]>();
  for (const file of report.files) {
    const name = file.package ?? 'default';
    const files = packages.get(name);
    if (files) files.push(file);
    else packages.set(name, [file]);
  }
  const names = [...packages.keys()].sort((a, b) => (a < b ? -1 : a > b ? 1 : 0));
  for (const name of names) {
    const files = packages.get(name) ?? [];
    const t = files.reduce((sum, f) => addTotals(sum, fileTotals(f)), { ...EMPTY_TOTALS });
    out.push(
      `    <package name="${escapeXml(name)}" line-rate="${rate(t.coveredLines, t.lines)}" branch-rate="${rate(
        t.coveredBranches,
        t.branches,
      )}" complexity="0">\n      <classes>\n`,
    );
    for (const file of files) {
      const ft = fileTotals(file);
      const base = file.path.split('/').pop() ?? file.path;
      const dot = base.lastIndexOf('.');
      const className = dot >= 0 ? base.slice(0, dot) : base;
      out.push(
        `        <class name="${escapeXml(className)}" filename="${escapeXml(file.path)}" line-rate="${rate(
          ft.coveredLines,
          ft.lines,
        )}" branch-rate="${rate(ft.coveredBranches, ft.branches)}" complexity="0">\n          <methods />\n          <lines>\n`,
      );
      for (const line of file.lines) {
        const branches = line.branches ?? 0;
        if (branches > 0) {
          const covered = line.coveredBranches ?? 0;
          const percent = Math.floor((covered * 100) / branches);
          out.push(
            `            <line number="${line.line}" hits="${line.hits}" branch="True" condition-coverage="${percent}% (${covered}/${branches})" />\n`,
          );
        } else {
          out.push(
            `            <line number="${line.line}" hits="${line.hits}" branch="False" />\n`,
          );
        }
      }
      out.push('          </lines>\n        </class>\n');
    }
    out.push('      </classes>\n    </package>\n');
  }
  out.push('  </packages>\n</coverage>\n');
  return out.join('');
}

/** Normalise un chemin comme `normalize_path` (séparateurs `/`, ni `.` ni `..`). */
export function normalizePath(path: string): string {
  const text = path.trim().replace(/\\/g, '/');
  const unc = text.startsWith('//');
  const absolute = text.startsWith('/');
  const parts: string[] = [];
  for (const part of text.split('/')) {
    if (part === '' || part === '.') continue;
    const last = parts[parts.length - 1];
    if (part === '..') {
      if (last !== undefined && last !== '..' && !last.endsWith(':')) {
        parts.pop();
        continue;
      }
      if (absolute || last?.endsWith(':')) continue;
    }
    parts.push(part);
  }
  const joined = parts.join('/');
  return unc ? `//${joined}` : absolute ? `/${joined}` : joined;
}

function findFile(report: CoverageReport, path: string): FileCoverage | undefined {
  const wanted = normalizePath(path);
  const exact = report.files.find((f) => f.path === wanted);
  if (exact) return exact;
  const suffix = `/${wanted.replace(/^\/+/, '')}`;
  return report.files.find((f) =>
    f.path[1] === ':'
      ? f.path.toLowerCase().endsWith(suffix.toLowerCase())
      : f.path.endsWith(suffix),
  );
}

/**
 * Lignes modifiées couvertes ou non, comme `diff::diff_coverage` : une ligne que le rapport
 * n'instrumente pas ne compte pas ; un chemin relatif se compare à la fin des chemins du
 * rapport.
 */
export function diffCoverage(
  report: CoverageReport,
  changes: readonly ChangedLines[],
): DiffCoverage {
  const result: DiffCoverage = { files: [], coverable: 0, covered: 0 };
  for (const change of changes) {
    const file = findFile(report, change.path);
    if (!file) continue;
    const entry: DiffFile = {
      path: change.path,
      coverable: 0,
      covered: 0,
      uncovered: [],
      partial: [],
    };
    for (const number of [...new Set(change.lines)].sort((a, b) => a - b)) {
      const line = findLine(file, number);
      if (!line) continue;
      entry.coverable += 1;
      const status = lineStatus(line);
      if (status === 'uncovered') entry.uncovered.push(number);
      else {
        entry.covered += 1;
        if (status === 'partial') entry.partial.push(number);
      }
    }
    if (entry.coverable > 0) {
      result.coverable += entry.coverable;
      result.covered += entry.covered;
      result.files.push(entry);
    }
  }
  return result;
}
