import { describe, expect, it } from 'vitest';
import { findLocations } from './locations';
import { ansiPieces, freeLinks, groupByLocation, syntaxPieces } from './segments';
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

  it('réunissent les morceaux d’un autre lien, sans chevaucher un emplacement', () => {
    const text = 'SHOP-142 dans src/SHOP-1.ts:3 et #12';
    const links = [
      { start: 33, end: 36, target: 'github:12' },
      { start: 0, end: 8, target: 'jira:SHOP-142' },
      { start: 18, end: 24, target: 'jira:SHOP-1' },
      { start: 2, end: 6, target: 'chevauche' },
    ];
    const locations = findLocations(text);
    expect(freeLinks(links, locations).map((l) => l.target)).toEqual([
      'jira:SHOP-142',
      'github:12',
    ]);
    const groups = groupByLocation(syntaxPieces(highlightSyntax(text), [], locations, links));
    const linked = groups.filter((g) => g.link);
    expect(linked.map((g) => g.pieces.map((p) => text.slice(p.start, p.end)).join(''))).toEqual([
      'SHOP-142',
      '#12',
    ]);
    expect(groups.some((g) => g.location && g.link)).toBe(false);
    const ansi = groupByLocation(ansiPieces(text, [], [], [], links));
    expect(ansi.filter((g) => g.link)).toHaveLength(3);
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
