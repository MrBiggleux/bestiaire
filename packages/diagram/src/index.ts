// @bestiaire/diagram : diagrammes entité-relation, fonctions pures (repris de Datanuki
// `src/lib/diagram/` et de la pile de `src/store/diagramHistory.ts`). Le canevas sans store
// viendra ensuite (docs/KIT.md).

export type { DiagramNode } from './types';
export {
  HEADER_HEIGHT,
  MAX_ROWS,
  NODE_WIDTH,
  ROW_HEIGHT,
  autoLayout,
  bounds,
  nodeHeight,
  relationPath,
  rowCenter,
  shownHeight,
  type Box,
  type LayoutNode,
} from './layout';
export { ALIGNMENTS, align, canAlign, type AlignBox, type Alignment } from './align';
export {
  diagramSvg,
  ellipsize,
  type ExportIcons,
  type ExportNode,
  type ExportPalette,
  type ExportRow,
  type Measure,
} from './svg';
export {
  centeredView,
  validationIssues,
  type ComparedTable,
  type ValidationIssue,
  type View,
} from './validation';
export { diagramEntries, mergeEdmxNodes, type DiagramEntry, type ModelTable } from './edmxSync';
export {
  HISTORY_LIMIT,
  emptyStacks,
  mapSteps,
  recordStep,
  redoStep,
  undoStep,
  type UndoStacks,
} from './history';
