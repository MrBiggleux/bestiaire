// @bestiaire/ef : Entity Framework côté interface, sur le modèle neutre du schéma (`schema.ts`).
// Repris de Datanuki (`src/lib/edmx/`, `src/lib/efcore/`) : EDMX d'EF 6 (génération, mise à
// jour gardant les renommages, diagrammes du concepteur, refactorisation, modèles T4) et code
// EF Core (comme `dotnet ef dbcontext scaffold`). Validés par EF lui-même : `tools/edmx-check`
// et `tools/efcore-check` (docs/KIT.md).

export type {
  DbColumn,
  DbParameterMode,
  DbProvider,
  DbRelation,
  DbRoutine,
  DbRoutineParameter,
  DbTable,
} from './schema';
export { DB_PROVIDERS } from './schema';
export { isReserved, qualifiedName, quoteIdent } from './sqlNames';

// EF 6 : EDMX.
export {
  EF_PROVIDERS,
  EdmxError,
  designerDiagrams,
  edmxDiagram,
  edmxOptions,
  edmxRoutines,
  edmxSummary,
  edmxTables,
  generateEdmx,
  updateEdmx,
  type DesignerDiagram,
  type EdmxChange,
  type EdmxChangeKind,
  type EdmxDiagramTable,
  type EdmxErrorCode,
  type EdmxOptions,
} from './edmx/edmx';
export {
  conceptualType,
  identifier,
  isIdentity,
  keyColumns,
  plural,
  singular,
  storeType,
  storeTypeFor,
  unique,
  type ConceptualType,
  type StoreType,
} from './edmx/model';
export { DESIGNER_SCALE } from './edmx/writer';
export {
  MODEL_CHANGE_KINDS,
  applyModelChanges,
  checkModelChange,
  parseModelChanges,
  type ModelChange,
  type ModelChangeError,
  type ModelChangeKind,
  type ModelChangeResult,
  type ProposedChange,
} from './edmx/refactor';
export { t4Templates } from './edmx/templates';

// EF Core.
export {
  EFCORE_PROVIDERS,
  scaffoldEfCore,
  type EfCoreFile,
  type EfCoreNote,
  type EfCoreNoteKind,
  type EfCoreOptions,
} from './efcore/scaffold';
export {
  clrType,
  csIdentifier,
  csString,
  pascal,
  propertyType,
  type ClrType,
} from './efcore/csharp';
