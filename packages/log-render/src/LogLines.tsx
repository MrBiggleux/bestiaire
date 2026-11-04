import { useVirtualizer } from '@tanstack/react-virtual';
import { memo, useCallback, useEffect, useLayoutEffect, useMemo, useRef } from 'react';
import type { AnsiSpan } from './ansi';
import { levelTone } from './levels';
import { findLocations, type PathLocation } from './locations';
import { ansiPieces, syntaxPieces } from './segments';
import { highlightSyntax } from './syntax';
import { renderPieces } from './renderPieces';
import { shiftedIndex } from './anchor';
import type { Range16, TextLink } from './types';

/** Une ligne de sortie (build, tâche, console de débogage) ou un évènement de log. */
export interface LogLine {
  /** Texte affiché, sans séquences ANSI (voir `ansiToSpans`, ou `Entry::ansi` du moteur). */
  text: string;
  /** Couleurs ANSI de la sortie d'origine (UTF-16) : affichées à la place de la syntaxe. */
  ansi?: AnsiSpan[];
  /** Niveau (nom d'origine ou commun) : teinte de la ligne (`tone-error`…). */
  level?: string;
  /** Résultats de recherche (UTF-16, triés). */
  highlights?: Range16[];
}

export interface LogLinesProps {
  rows: readonly LogLine[];
  /** Emplacements `fichier:ligne[:colonne]` cliquables : emplacement et index de la ligne. */
  onPathClick?: (location: PathLocation, row: number) => void;
  /**
   * Autres liens d'une ligne (clés de tickets, références `#12`) trouvés par l'application ;
   * une nouvelle fonction redessine les lignes visibles (liens confirmés plus tard).
   */
  findLinks?: (text: string) => TextLink[];
  /** Clic (ou Entrée) sur un lien de `findLinks` : le lien et l'index de la ligne. */
  onLinkClick?: (link: TextLink, row: number) => void;
  /** Hauteur d'une ligne en pixels (une seule ligne de texte, coupée au-delà). */
  rowHeight?: number;
  /** Coloration syntaxique des lignes sans couleurs ANSI. */
  syntax?: boolean;
  /**
   * Reste en bas quand des lignes arrivent (sortie en cours). Sinon, la ligne en haut de l'écran
   * y reste quand des lignes disparaissent au début (sortie bornée) : les lignes gardent leur
   * identité d'un rendu à l'autre (`rows` est une nouvelle liste des mêmes objets).
   */
  follow?: boolean;
  /** Lignes rendues au-delà de la zone visible, de chaque côté. */
  overscan?: number;
  className?: string;
  /** Nom accessible de la liste (texte traduit par l'application). */
  label?: string;
  /** Taille de départ (rendu serveur, tests) avant la première mesure. */
  initialSize?: { width: number; height: number };
}

interface RowProps {
  row: LogLine;
  index: number;
  top: number;
  height: number;
  syntax: boolean;
  onPathClick?: (location: PathLocation, row: number) => void;
  findLinks?: (text: string) => TextLink[];
  onLinkClick?: (link: TextLink, row: number) => void;
}

/**
 * Une ligne. Astuce React : `memo` ne la redessine que si ses props changent ; d'où des props
 * stables (la ligne elle-même, l'index, la même fonction `onPathClick`).
 */
const Row = memo(function Row({
  row,
  index,
  top,
  height,
  syntax,
  onPathClick,
  findLinks,
  onLinkClick,
}: RowProps) {
  const click = useMemo(
    () => (onPathClick ? (location: PathLocation) => onPathClick(location, index) : undefined),
    [onPathClick, index],
  );
  const linkClick = useMemo(
    () => (onLinkClick ? (link: TextLink) => onLinkClick(link, index) : undefined),
    [onLinkClick, index],
  );
  const pieces = useMemo(() => {
    const locations = click ? findLocations(row.text) : [];
    const links = linkClick && findLinks ? findLinks(row.text) : [];
    if (row.ansi?.length || !syntax)
      return ansiPieces(row.text, row.ansi, row.highlights, locations, links);
    return syntaxPieces(highlightSyntax(row.text), row.highlights, locations, links);
  }, [row, syntax, click, linkClick, findLinks]);
  const tone = row.level ? levelTone(row.level) : null;
  return (
    <div
      role="listitem"
      className={tone ? `log-line tone-${tone}` : 'log-line'}
      style={{ transform: `translateY(${top}px)`, height }}
    >
      {renderPieces(row.text, pieces, click, linkClick)}
    </div>
  );
});

/**
 * Lignes de log sans état, virtualisées (seules les lignes visibles sont dans le DOM) : sortie
 * d'un build ou d'une tâche, console de débogage. Couleurs ANSI ou syntaxe, teinte par niveau,
 * emplacements cliquables. Mise en forme : `log-render.css` (variables du thème seulement).
 */
export function LogLines({
  rows,
  onPathClick,
  findLinks,
  onLinkClick,
  rowHeight = 20,
  syntax = true,
  follow = false,
  overscan = 12,
  className,
  label,
  initialSize,
}: LogLinesProps) {
  const scroller = useRef<HTMLDivElement>(null);
  const getScrollElement = useCallback(() => scroller.current, []);
  const estimateSize = useCallback(() => rowHeight, [rowHeight]);
  // Astuce React : le virtualiseur garde sa position entre deux rendus ; il ne calcule que
  // les lignes de la fenêtre visible (plus `overscan`).
  // eslint-disable-next-line react-hooks/incompatible-library
  const virtualizer = useVirtualizer({
    count: rows.length,
    getScrollElement,
    estimateSize,
    overscan,
    initialRect: initialSize,
  });

  // Suivi de la fin : à chaque nouvelle ligne, la dernière est rendue visible.
  useEffect(() => {
    if (follow && rows.length > 0) virtualizer.scrollToIndex(rows.length - 1, { align: 'end' });
  }, [follow, rows.length, virtualizer]);

  // Sans suivi, la ligne en haut de l'écran (l'ancre) y reste quand des lignes disparaissent
  // au début. Astuce React : `useLayoutEffect` corrige le défilement avant que le navigateur ne
  // peigne, donc sans saut visible.
  const anchor = useRef<{ row: LogLine; index: number } | null>(null);
  const remember = useCallback(() => {
    const element = scroller.current;
    if (!element) return;
    const index = Math.floor(element.scrollTop / rowHeight);
    anchor.current = rows[index] ? { row: rows[index], index } : null;
  }, [rows, rowHeight]);
  useLayoutEffect(() => {
    const element = scroller.current;
    const kept = anchor.current;
    if (!follow && element && kept && rows[kept.index] !== kept.row) {
      const index = shiftedIndex(rows, kept.row, kept.index);
      if (index >= 0) element.scrollTop += (index - kept.index) * rowHeight;
    }
    remember();
  }, [rows, follow, rowHeight, remember]);

  return (
    <div
      ref={scroller}
      onScroll={remember}
      className={className ? `bl-log log-lines ${className}` : 'bl-log log-lines'}
    >
      <div
        role="list"
        aria-label={label}
        style={{ height: virtualizer.getTotalSize(), position: 'relative' }}
      >
        {virtualizer.getVirtualItems().map((item) => (
          <Row
            key={item.key}
            row={rows[item.index]}
            index={item.index}
            top={item.start}
            height={rowHeight}
            syntax={syntax}
            onPathClick={onPathClick}
            findLinks={findLinks}
            onLinkClick={onLinkClick}
          />
        ))}
      </div>
    </div>
  );
}
