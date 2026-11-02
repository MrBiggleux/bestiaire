// Découpage d'un texte en morceaux à afficher : couleurs (syntaxe ou ANSI), résultats de
// recherche et emplacements cliquables. Fonctions pures, testées à part (`segments.test.ts`).

import type { AnsiSpan } from './ansi';
import type { PathLocation } from './locations';
import type { SyntaxKind, SyntaxToken } from './syntax';
import type { Range16 } from './types';

/** Morceau `[start, end)` du texte (UTF-16). */
export interface Piece {
  start: number;
  end: number;
  /** Dans un résultat de recherche. */
  hit: boolean;
  /** Coloration syntaxique (`text` : aucune). */
  kind?: SyntaxKind;
  /** Couleurs ANSI de la sortie d'origine. */
  ansi?: AnsiSpan;
  /** Emplacement `fichier:ligne` qui contient ce morceau. */
  location?: PathLocation;
}

/**
 * Coupe des intervalles triés et contigus aux bornes d'autres intervalles triés, sans
 * chevauchement (`layer`) ; `apply` complète chaque morceau couvert par l'un d'eux.
 */
function overlay<L extends { start: number; end: number }>(
  pieces: Piece[],
  layer: readonly L[],
  apply: (piece: Piece, item: L) => Piece,
): Piece[] {
  if (layer.length === 0) return pieces;
  const out: Piece[] = [];
  let r = 0;
  for (const piece of pieces) {
    let pos = piece.start;
    while (pos < piece.end) {
      while (r < layer.length && layer[r].end <= pos) r++;
      const item = layer[r];
      const inside = item !== undefined && item.start <= pos;
      const end = Math.min(
        piece.end,
        item === undefined ? piece.end : inside ? item.end : item.start,
      );
      const part = { ...piece, start: pos, end };
      out.push(inside ? apply(part, item) : part);
      pos = end;
    }
  }
  return out;
}

const ranges = (list: readonly Range16[] = []) => list.map(([start, end]) => ({ start, end }));

/** Morceaux d'un texte coloré par la syntaxe (jetons de `highlightSyntax`). */
export function syntaxPieces(
  tokens: readonly SyntaxToken[],
  hits?: readonly Range16[],
  locations: readonly PathLocation[] = [],
): Piece[] {
  const base: Piece[] = tokens.map((t) => ({
    start: t.start,
    end: t.end,
    hit: false,
    kind: t.kind,
  }));
  const withHits = overlay(base, ranges(hits), (p) => ({ ...p, hit: true }));
  return overlay(withHits, locations, (p, location) => ({ ...p, location }));
}

/** Morceaux d'un texte aux couleurs ANSI (plages en UTF-16, triées). */
export function ansiPieces(
  text: string,
  spans: readonly AnsiSpan[] = [],
  hits?: readonly Range16[],
  locations: readonly PathLocation[] = [],
): Piece[] {
  const base: Piece[] = text ? [{ start: 0, end: text.length, hit: false }] : [];
  const coloured = overlay(base, spans, (p, ansi) => ({ ...p, ansi }));
  const withHits = overlay(coloured, ranges(hits), (p) => ({ ...p, hit: true }));
  return overlay(withHits, locations, (p, location) => ({ ...p, location }));
}

/** Morceaux consécutifs regroupés par emplacement (un lien par emplacement). */
export function groupByLocation(
  pieces: readonly Piece[],
): { location?: PathLocation; pieces: Piece[] }[] {
  const groups: { location?: PathLocation; pieces: Piece[] }[] = [];
  for (const piece of pieces) {
    const last = groups[groups.length - 1];
    if (last && last.location === piece.location) last.pieces.push(piece);
    else groups.push({ location: piece.location, pieces: [piece] });
  }
  return groups;
}
