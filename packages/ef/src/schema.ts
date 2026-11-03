// Modèle neutre du schéma d'une base, lu par les bibliothèques Entity Framework du kit (EDMX,
// EF Core). Chaque application y ramène ses propres types : Datanuki ceux de son moteur
// (`ColumnInfo`, `Relation`, `Provider`…, mêmes formes), Baku le modèle lu par sa sonde.

/** Base de données (identifiants en kebab-case, comme les moteurs de la suite). */
export type DbProvider =
  'sqlite' | 'postgres' | 'sql-server' | 'oracle' | 'mysql' | 'mariadb' | 'duckdb' | 'salesforce';

export const DB_PROVIDERS: readonly DbProvider[] = [
  'sql-server',
  'postgres',
  'oracle',
  'mysql',
  'mariadb',
  'sqlite',
  'duckdb',
  'salesforce',
];

/** Colonne d'une table, d'une vue, ou des lignes renvoyées par une fonction. */
export interface DbColumn {
  name: string;
  /** Type tel que la base l'écrit (« nvarchar(50) », « numeric(12,2) », « integer »). */
  dataType: string;
  nullable: boolean;
  primaryKey: boolean;
  default?: string | null;
  /** Valeur attribuée par la base à l'insertion (IDENTITY, AUTO_INCREMENT, serial, rowid…). */
  autoIncrement?: boolean;
  comment?: string | null;
}

/** Table ou vue, avec ses colonnes dans l'ordre de la base. */
export interface DbTable {
  schema: string;
  name: string;
  kind: 'table' | 'view';
  columns: DbColumn[];
}

/** Clé étrangère : colonnes d'une table qui référencent celles d'une autre. */
export interface DbRelation {
  name: string;
  schema: string;
  table: string;
  columns: string[];
  refSchema: string;
  refTable: string;
  refColumns: string[];
}

export type DbParameterMode = 'in' | 'out' | 'in-out' | 'return';

/** Paramètre d'une fonction ou d'une procédure ; `return` : valeur renvoyée. */
export interface DbRoutineParameter {
  name: string;
  dataType: string;
  mode: DbParameterMode;
}

/** Fonction ou procédure stockée. */
export interface DbRoutine {
  schema: string;
  name: string;
  kind: 'function' | 'procedure';
  /** Paramètres, sans la valeur renvoyée. */
  parameters: DbRoutineParameter[];
  /** Type renvoyé par une fonction (« int », « SETOF … », « void »). */
  returns?: string;
  /** Colonnes des lignes renvoyées ; vide : aucune ligne, ou colonnes inconnues. */
  columns: DbColumn[];
}
