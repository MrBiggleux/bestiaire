import { describe, expect, it } from 'vitest';
import { diffCoverage, escapeXml, formatRate, normalizePath, toCobertura } from './export';
import type { CoverageReport } from './types';

// Même rapport et même texte attendu que `crates/bestiaire-coverage/src/cobertura.rs`
// (`texte_exact_partage_avec_le_paquet`).
const SAMPLE: CoverageReport = {
  files: [
    {
      path: '/src/App/A.cs',
      package: 'App',
      lines: [
        { line: 1, hits: 1 },
        { line: 2, hits: 3, branches: 2, coveredBranches: 1 },
        { line: 3, hits: 0 },
      ],
    },
    { path: '/web/b&c.ts', lines: [{ line: 7, hits: 2 }] },
  ],
};

const SAMPLE_COBERTURA = `<?xml version="1.0" encoding="utf-8"?>
<coverage line-rate="0.75" branch-rate="0.5" version="1.9" timestamp="1793731429" lines-covered="3" lines-valid="4" branches-covered="1" branches-valid="2">
  <sources>
    <source>/</source>
  </sources>
  <packages>
    <package name="App" line-rate="0.6667" branch-rate="0.5" complexity="0">
      <classes>
        <class name="A" filename="/src/App/A.cs" line-rate="0.6667" branch-rate="0.5" complexity="0">
          <methods />
          <lines>
            <line number="1" hits="1" branch="False" />
            <line number="2" hits="3" branch="True" condition-coverage="50% (1/2)" />
            <line number="3" hits="0" branch="False" />
          </lines>
        </class>
      </classes>
    </package>
    <package name="default" line-rate="1" branch-rate="1" complexity="0">
      <classes>
        <class name="b&amp;c" filename="/web/b&amp;c.ts" line-rate="1" branch-rate="1" complexity="0">
          <methods />
          <lines>
            <line number="7" hits="2" branch="False" />
          </lines>
        </class>
      </classes>
    </package>
  </packages>
</coverage>
`;

describe('export et diff', () => {
  it('Cobertura comme le Rust', () => {
    expect(toCobertura(SAMPLE, '/', 1793731429)).toBe(SAMPLE_COBERTURA);
    expect(formatRate(10 / 17)).toBe('0.5882');
    expect(formatRate(1)).toBe('1');
    expect(formatRate(0)).toBe('0');
    expect(escapeXml(`a<b>&'"`)).toBe('a&lt;b&gt;&amp;&apos;&quot;');
  });

  it('chemins', () => {
    expect(normalizePath('C:\\src\\app\\.\\Calc\\..\\Calc.cs')).toBe('C:/src/app/Calc.cs');
    expect(normalizePath('/home/dev/./a/../b.cs')).toBe('/home/dev/b.cs');
    expect(normalizePath('\\\\serveur\\partage\\a.cs')).toBe('//serveur/partage/a.cs');
  });

  it('lignes modifiées', () => {
    const diff = diffCoverage(SAMPLE, [
      { path: 'App/A.cs', lines: [3, 2, 1, 9, 2] },
      { path: 'README.md', lines: [1] },
    ]);
    expect(diff).toEqual({
      files: [{ path: 'App/A.cs', coverable: 3, covered: 2, uncovered: [3], partial: [2] }],
      coverable: 3,
      covered: 2,
    });
    expect(diffCoverage(SAMPLE, [{ path: '/web/b&c.ts', lines: [7] }]).covered).toBe(1);
  });
});
