import { describe, expect, it } from 'vitest';
import { formatBytes, formatDuration, formatOffset, splitHighlights } from './text';
import { levelTone, normalizeLevel } from './levels';

describe('textes', () => {
  it('formate un décalage signé', () => {
    expect(formatOffset(0, 'fr-FR')).toBe('0');
    expect(formatOffset(350, 'fr-FR')).toBe('+350 ms');
    expect(formatOffset(-2_400, 'fr-FR')).toBe('−2,4 s');
    expect(formatOffset(12_345, 'en-US')).toBe('+12.3 s');
    expect(formatOffset(185_000, 'en-US', ['d', 'h', 'min', 's'])).toBe('+3 min 5 s');
  });

  it('formate tailles et durées avec les unités de l’application', () => {
    expect(formatBytes(1536, ['o', 'Kio', 'Mio'], 'fr-FR')).toBe('1,5 Kio');
    expect(formatDuration(11_520_000, ['j', 'h', 'min', 's'], 'fr-FR')).toBe('3 h 12 min');
  });

  it('découpe les résultats de recherche', () => {
    expect(splitHighlights('abcdef', [[1, 3]])).toEqual([
      { text: 'a', hit: false },
      { text: 'bc', hit: true },
      { text: 'def', hit: false },
    ]);
  });
});

describe('niveaux', () => {
  it('harmonisent les noms de tous les formats, avec la table du moteur', () => {
    const cases: [string, string][] = [
      ['Verbose', 'TRACE'],
      ['dbug', 'DEBUG'],
      ['Information', 'INFO'],
      ['warning', 'WARN'],
      ['fail', 'ERROR'],
      ['FAILED', 'ERROR'],
      ['crit', 'FATAL'],
      [' W ', 'WARN'],
    ];
    for (const [name, level] of cases) expect(normalizeLevel(name), name).toBe(level);
    expect(normalizeLevel('AUDIT')).toBeNull();
    expect(levelTone('Critical')).toBe('error');
    expect(levelTone('trce')).toBe('trace');
  });
});
