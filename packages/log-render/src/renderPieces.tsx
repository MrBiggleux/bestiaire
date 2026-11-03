import { Fragment, type KeyboardEvent, type ReactNode } from 'react';
import { ansiClassAndStyle } from './ansi';
import type { PathLocation } from './locations';
import { groupByLocation, type Piece } from './segments';
import type { TextLink } from './types';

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
 * Morceaux rendus ; ceux d'un emplacement `fichier:ligne` (ou d'un autre lien, `TextLink`) sont
 * réunis dans un lien activable à la souris et au clavier (Entrée), qui appelle `onPathClick`
 * (ou `onLinkClick`).
 */
export function renderPieces(
  text: string,
  pieces: readonly Piece[],
  onPathClick?: (location: PathLocation) => void,
  onLinkClick?: (link: TextLink) => void,
): ReactNode[] {
  if (!onPathClick && !onLinkClick) return pieces.map((piece, i) => renderPiece(text, piece, i));
  return groupByLocation(pieces).map((group, g) => {
    const children = group.pieces.map((piece, i) => renderPiece(text, piece, i));
    const { location, link } = group;
    let open: (() => void) | null = null;
    let className = 'log-path';
    let title = '';
    if (location && onPathClick) {
      open = () => onPathClick(location);
      title = `${location.path}:${location.line}${location.column ? `:${location.column}` : ''}`;
    } else if (link && onLinkClick) {
      open = () => onLinkClick(link);
      className = 'log-path log-link';
      title = link.title ?? text.slice(link.start, link.end);
    }
    if (!open) return <Fragment key={g}>{children}</Fragment>;
    const activate = open;
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === 'Enter') {
        e.preventDefault();
        activate();
      }
    };
    return (
      <span
        key={g}
        className={className}
        role="link"
        tabIndex={0}
        title={title}
        onClick={activate}
        onKeyDown={onKeyDown}
      >
        {children}
      </span>
    );
  });
}
