// Rendu des logs de la suite Bestiaire (docs/KIT.md) : fonctions pures et composants sans
// état repris de Loginu (0239938), pour la grille de Loginu et les panneaux de sortie de Baku.
// Mise en forme : `log-render.css` (à importer par l'application, variables du thème).

export {
  ansiClassAndStyle,
  ansiToSpans,
  paletteColor,
  stripAnsi,
  type AnsiColor,
  type AnsiSpan,
} from './ansi';
export {
  LEVEL_NAMES,
  LEVELS,
  levelTone,
  normalizeLevel,
  type Level,
  type LevelTone,
} from './levels';
export { findLocations, type PathLocation } from './locations';
export { shiftedIndex } from './anchor';
export { LogLines, type LogLine, type LogLinesProps } from './LogLines';
export {
  BUILD_PROFILES,
  BUILTIN_PROFILES,
  RAW_PROFILE_ID,
  type BuiltinProfile,
  type CustomColumn,
  type FormatKind,
} from './profiles';
export { ansiPieces, freeLinks, groupByLocation, syntaxPieces, type Piece } from './segments';
export {
  durationRatio,
  durationTone,
  formatSpanDuration,
  SPAN_COLUMNS,
  SPAN_WIDTHS,
} from './spans';
export {
  highlightSyntax,
  SYNTAX_LIMIT,
  syntaxSegments,
  type SyntaxKind,
  type SyntaxSegment,
  type SyntaxToken,
} from './syntax';
export { renderPieces } from './renderPieces';
export { Highlighted, SyntaxText, type SyntaxTextProps } from './SyntaxText';
export {
  formatBytes,
  formatCount,
  formatDuration,
  formatOffset,
  formatPercent,
  splitHighlights,
  type Segment,
} from './text';
export type { Range16, TextLink } from './types';
