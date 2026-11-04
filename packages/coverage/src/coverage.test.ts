import { describe, expect, it } from 'vitest';
import {
  branchRate,
  compareRows,
  fileTotals,
  findLine,
  lineRate,
  lineStatus,
  mergeReports,
  reportTotals,
  type CoverageRow,
} from './summary';
import type { CoverageReport } from './types';

// Mêmes cas que `crates/bestiaire-coverage/src/model.rs`.
describe('lignes et totaux', () => {
  it('état des lignes', () => {
    expect(lineStatus({ line: 1, hits: 0 })).toBe('uncovered');
    expect(lineStatus({ line: 1, hits: 3 })).toBe('covered');
    expect(lineStatus({ line: 1, hits: 3, branches: 2, coveredBranches: 1 })).toBe('partial');
    expect(lineStatus({ line: 1, hits: 3, branches: 2, coveredBranches: 2 })).toBe('covered');
  });

  it('fusion de deux exécutions', () => {
    const a: CoverageReport = {
      files: [
        {
          path: '/src/a.cs',
          package: 'App',
          lines: [
            { line: 1, hits: 1 },
            { line: 2, hits: 0, branches: 2 },
          ],
        },
      ],
    };
    const b: CoverageReport = {
      files: [
        {
          path: '/src/a.cs',
          lines: [
            { line: 2, hits: 3, branches: 2, coveredBranches: 1 },
            { line: 3, hits: 0 },
          ],
        },
        { path: '/src/b.cs', lines: [{ line: 7, hits: 1 }] },
      ],
    };
    const merged = mergeReports([a, b]);
    expect(merged.files.map((f) => f.path)).toEqual(['/src/a.cs', '/src/b.cs']);
    expect(merged.files[0]).toEqual({
      path: '/src/a.cs',
      package: 'App',
      lines: [
        { line: 1, hits: 1 },
        { line: 2, hits: 3, branches: 2, coveredBranches: 1 },
        { line: 3, hits: 0 },
      ],
    });
    const totals = reportTotals(merged);
    expect(totals).toEqual({ lines: 4, coveredLines: 3, branches: 2, coveredBranches: 1 });
    expect(lineRate(totals)).toBe(0.75);
    expect(branchRate({ lines: 1, coveredLines: 1, branches: 0, coveredBranches: 0 })).toBeNull();
    expect(mergeReports([a])).toBe(a);
    expect(findLine(merged.files[0], 2)?.hits).toBe(3);
    expect(findLine(merged.files[0], 4)).toBeUndefined();
    expect(fileTotals(merged.files[1]).coveredLines).toBe(1);
  });

  it('tri des lignes du panneau', () => {
    const row = (name: string, lines: number, covered: number, branches = 0): CoverageRow => ({
      name,
      totals: { lines, coveredLines: covered, branches, coveredBranches: 0 },
    });
    const rows = [row('b.cs', 10, 5, 2), row('a10.cs', 4, 4), row('a2.cs', 10, 1, 4)];
    const names = (key: Parameters<typeof compareRows>[0], descending?: boolean) =>
      [...rows].sort(compareRows(key, descending)).map((r) => r.name);
    expect(names('name')).toEqual(['a2.cs', 'a10.cs', 'b.cs']);
    expect(names('lines')).toEqual(['a2.cs', 'b.cs', 'a10.cs']);
    expect(names('lines', true)).toEqual(['a10.cs', 'b.cs', 'a2.cs']);
    // Sans branche : après les autres, dans les deux sens.
    expect(names('branches')).toEqual(['a2.cs', 'b.cs', 'a10.cs']);
    expect(names('uncovered', true)).toEqual(['a2.cs', 'b.cs', 'a10.cs']);
  });
});
