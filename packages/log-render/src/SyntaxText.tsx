import { useMemo } from 'react';
import { findLocations, type PathLocation } from './locations';
import { renderPieces } from './renderPieces';
import { syntaxPieces } from './segments';
import { highlightSyntax } from './syntax';
import { splitHighlights } from './text';
import type { Range16 } from './types';

/** Texte avec les résultats de recherche surlignés (`<mark>`), sans autre couleur. */
export function Highlighted({ text, ranges }: { text: string; ranges?: Range16[] }) {
  if (!ranges?.length) return <>{text}</>;
  return (
    <>
      {splitHighlights(text, ranges).map((s, i) =>
        s.hit ? <mark key={i}>{s.text}</mark> : s.text,
      )}
    </>
  );
}

export interface SyntaxTextProps {
  text: string;
  /** Résultats de recherche (UTF-16, triés, sans chevauchement). */
  ranges?: Range16[];
  /** Coloration syntaxique (réglage de l'application) ; sinon seulement les résultats. */
  enabled?: boolean;
  /** Emplacements `fichier:ligne[:colonne]` cliquables : appelé avec l'emplacement choisi. */
  onPathClick?: (location: PathLocation) => void;
}

/**
 * Texte coloré (JSON, piles d'appels, niveaux, valeurs) avec les résultats de recherche
 * surlignés par-dessus. Sans état : les réglages viennent des props. Classes `syn-*` (couleurs
 * de l'application, ou `log-render.css` sous `.bl-log`), `<mark>` pour les résultats.
 * Astuce React : `useMemo` évite de recolorer à chaque rendu tant que le texte ne change pas.
 */
export function SyntaxText({ text, ranges, enabled = true, onPathClick }: SyntaxTextProps) {
  // `onPathClick` ne compte que par sa présence : une nouvelle fonction ne recolore rien.
  const linkable = onPathClick !== undefined;
  const pieces = useMemo(
    () =>
      enabled
        ? syntaxPieces(highlightSyntax(text), ranges, linkable ? findLocations(text) : [])
        : null,
    [enabled, text, ranges, linkable],
  );
  if (!pieces) return <Highlighted text={text} ranges={ranges} />;
  return <>{renderPieces(text, pieces, onPathClick)}</>;
}
