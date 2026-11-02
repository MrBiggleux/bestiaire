import { Fragment, type KeyboardEvent, type ReactNode } from 'react';
import { ansiClassAndStyle } from './ansi';
import type { PathLocation } from './locations';
import { groupByLocation, type Piece } from './segments';

/** Rendu d'un morceau : surlignage, couleur ANSI ou classe de syntaxe `syn-*`. */
function renderPiece(text: string, piece: Piece, key: number): ReactNode {
  const part = text.slice(piece.start, piece.end);
  // Résultat de recherche : couleurs du surlignage, lisibles sur tous les thèmes.
  if (piece.hit) return <mark key={key}>{part}</mark>;
  if (piece.ansi) {
    const { className, style } = ansiClassAndStyle(piece.ansi);
    return (
      <span key={key} className={className || undefined} style={style}>
        {part}
      </span>
    );
  }
  if (!piece.kind || piece.kind === 'text') return part;
  return (
    <span key={key} className={`syn-${piece.kind}`}>
      {part}
    </span>
  );
}

/**
 * Morceaux rendus ; ceux d'un emplacement `fichier:ligne` sont réunis dans un lien activable
 * à la souris et au clavier (Entrée), qui appelle `onPathClick`.
 */
export function renderPieces(
  text: string,
  pieces: readonly Piece[],
  onPathClick?: (location: PathLocation) => void,
): ReactNode[] {
  if (!onPathClick) return pieces.map((piece, i) => renderPiece(text, piece, i));
  return groupByLocation(pieces).map((group, g) => {
    const children = group.pieces.map((piece, i) => renderPiece(text, piece, i));
    const location = group.location;
    if (!location) return <Fragment key={g}>{children}</Fragment>;
    const open = () => onPathClick(location);
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === 'Enter') {
        e.preventDefault();
        open();
      }
    };
    return (
      <span
        key={g}
        className="log-path"
        role="link"
        tabIndex={0}
        title={`${location.path}:${location.line}${location.column ? `:${location.column}` : ''}`}
        onClick={open}
        onKeyDown={onKeyDown}
      >
        {children}
      </span>
    );
  });
}
