import { describe, expect, it } from 'vitest';
import { packLanguage, suiteReference } from './codeql';
import { countBySeverity, groupFindings } from './findings';
import {
  compareSeverity,
  parseSeverity,
  severityFromScore,
  severityRank,
  sonarSeverity,
} from './severity';
import { ANALYSIS_ERROR_CODES, type Finding, type Severity } from './types';

// Mêmes cas que `crates/bestiaire-analysis/src/severity.rs` et `codeql.rs`.
describe('sévérités', () => {
  it('lectures', () => {
    expect(parseSeverity('Error')).toBe('high');
    expect(parseSeverity('moderate')).toBe('medium');
    expect(parseSeverity('none')).toBe('note');
    expect(severityFromScore(9.8)).toBe('critical');
    expect(severityFromScore(7.5)).toBe('high');
    expect(severityFromScore(6.1)).toBe('medium');
    expect(severityFromScore(0.5)).toBe('low');
    expect(severityFromScore(0)).toBe('note');
    expect(sonarSeverity('BLOCKER')).toBe('critical');
    expect(sonarSeverity('CRITICAL')).toBe('high');
    expect(sonarSeverity('info')).toBe('note');
    expect(severityRank('high')).toBe(3);
    const sorted: Severity[] = ['low', 'critical', 'medium'];
    expect(sorted.sort(compareSeverity)).toEqual(['critical', 'medium', 'low']);
  });

  it('codes d’erreur sans doublon', () => {
    expect(new Set(ANALYSIS_ERROR_CODES).size).toBe(ANALYSIS_ERROR_CODES.length);
    expect(ANALYSIS_ERROR_CODES).toContain('projectNotFound');
  });
});

describe('suites CodeQL', () => {
  it('références', () => {
    expect(suiteReference('csharp')).toBe(
      'codeql/csharp-queries:codeql-suites/csharp-code-scanning.qls',
    );
    expect(suiteReference('javascript-typescript', 'security-extended')).toBe(
      'codeql/javascript-queries:codeql-suites/javascript-security-extended.qls',
    );
    expect(suiteReference('C#', 'security-and-quality')).toBe(
      'codeql/csharp-queries:codeql-suites/csharp-security-and-quality.qls',
    );
    expect(packLanguage('Python')).toBe('python');
  });
});

const finding = (
  ruleId: string,
  severity: Severity,
  path: string | null,
  line: number,
  suppressed = false,
): Finding => ({
  key: `${ruleId}|${path}:${line}`,
  ruleId,
  tool: 'CodeQL',
  category: null,
  level: 'warning',
  severity,
  securitySeverity: null,
  message: '',
  location: path
    ? {
        id: null,
        path,
        startLine: line,
        startColumn: null,
        endLine: line,
        endColumn: null,
        message: null,
        snippet: null,
      }
    : null,
  related: [],
  flows: [],
  fingerprint: null,
  suppressed,
  suppressionJustification: null,
  baselineState: null,
  run: 0,
});

describe('regroupement des résultats', () => {
  const findings = [
    finding('cs/useless-assignment-to-local', 'medium', 'b.cs', 3),
    finding('cs/sql-injection', 'high', 'b.cs', 9),
    finding('cs/sql-injection', 'high', 'a.cs', 40),
    finding('cs/web/xss', 'medium', null, 0, true),
  ];

  it('par règle, les plus graves d’abord', () => {
    const groups = groupFindings(findings, 'rule');
    expect(groups.map((g) => g.key)).toEqual([
      'cs/sql-injection',
      'cs/useless-assignment-to-local',
      'cs/web/xss',
    ]);
    expect(groups[0]!.findings.map((f) => f.location?.path)).toEqual(['a.cs', 'b.cs']);
  });

  it('par fichier et par sévérité', () => {
    const files = groupFindings(findings, 'file');
    expect(files.map((g) => [g.key, g.severity])).toEqual([
      ['a.cs', 'high'],
      ['b.cs', 'high'],
      ['', 'medium'],
    ]);
    expect(groupFindings(findings, 'severity').map((g) => g.key)).toEqual(['high', 'medium']);
  });

  it('comptes sans les résultats supprimés', () => {
    expect(countBySeverity(findings)).toEqual({ note: 0, low: 0, medium: 1, high: 2, critical: 0 });
  });
});
