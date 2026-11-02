import { describe, expect, it } from 'vitest';
import { findLocations } from './locations';
import { ansiPieces, groupByLocation, syntaxPieces } from './segments';
import { highlightSyntax, syntaxSegments } from './syntax';

describe('morceaux à afficher', () => {
  it('découpent la syntaxe comme `syntaxSegments` sans emplacement', () => {
    const text = 'ERROR {"id": 42} in /src/app/x.ts:12:5';
    const tokens = highlightSyntax(text);
    const pieces = syntaxPieces(tokens, [[7, 11]]);
    expect(
      pieces.map((p) => ({ kind: p.kind, text: text.slice(p.start, p.end), hit: p.hit })),
    ).toEqual(syntaxSegments(text, tokens, [[7, 11]]));
  });

  it('réunissent les morceaux d’un emplacement', () => {
    const text = 'voir src/a.ts:3:1 ici';
    const pieces = syntaxPieces(highlightSyntax(text), [], findLocations(text));
    const groups = groupByLocation(pieces);
    const linked = groups.find((g) => g.location);
    expect(linked?.location).toMatchObject({ path: 'src/a.ts', line: 3, column: 1 });
    expect(linked?.pieces.map((p) => text.slice(p.start, p.end)).join('')).toBe('src/a.ts:3:1');
  });

  it('superposent couleurs ANSI, résultats et emplacements', () => {
    const text = 'error src/a.ts:3';
    const pieces = ansiPieces(text, [{ start: 0, end: 5, fg: 1 }], [[3, 8]], findLocations(text));
    expect(
      pieces.map((p) => [text.slice(p.start, p.end), p.ansi?.fg ?? null, p.hit, !!p.location]),
    ).toEqual([
      ['err', 1, false, false],
      ['or', 1, true, false],
      [' ', null, true, false],
      ['sr', null, true, true],
      ['c/a.ts:3', null, false, true],
    ]);
  });
});
