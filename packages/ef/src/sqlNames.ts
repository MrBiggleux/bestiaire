// Noms d'objets SQL tels qu'on les écrit dans une requête (repris de Datanuki
// `src/lib/sql/ident.ts`) : délimités seulement si nécessaire.

import type { DbProvider } from './schema';

/**
 * Mots réservés (union de SQL Server, Oracle, PostgreSQL, MySQL / MariaDB, SQLite) : un
 * nom qui en est un est toujours entre délimiteurs (une colonne `Exists` donnerait sinon
 * « Incorrect syntax near the keyword 'Exists' »).
 */
const RESERVED = new Set(
  (
    'ACCESS ADD ALL ALTER ANALYSE ANALYZE AND ANY ARRAY AS ASC ASYMMETRIC AUDIT AUTHORIZATION ' +
    'BACKUP BEGIN BETWEEN BOTH BREAK BROWSE BULK BY CALL CASCADE CASE CAST CHAR CHECK ' +
    'CHECKPOINT CLOSE CLUSTER CLUSTERED COALESCE COLLATE COLUMN COMMENT COMMIT COMPRESS ' +
    'COMPUTE CONNECT CONSTRAINT CONTAINS CONTAINSTABLE CONTINUE CONVERT CREATE CROSS CURRENT ' +
    'CURRENT_DATE CURRENT_TIME CURRENT_TIMESTAMP CURRENT_USER CURSOR DATABASE DATABASES DATE ' +
    'DBCC DEALLOCATE DECIMAL DECLARE DEFAULT DELETE DENY DESC DESCRIBE DISK DISTINCT ' +
    'DISTRIBUTED DIV DO DOUBLE DROP DUMP ELSE ELSEIF END ERRLVL ESCAPE EXCEPT EXCLUSIVE EXEC ' +
    'EXECUTE EXISTS EXIT EXPLAIN EXTERNAL FALSE FETCH FILE FILLFACTOR FLOAT FOR FOREIGN ' +
    'FREETEXT FREETEXTTABLE FROM FULL FUNCTION GLOB GOTO GRANT GROUP HAVING HOLDLOCK IDENTITY ' +
    'IDENTITYCOL IDENTITY_INSERT IF IMMEDIATE IN INCREMENT INDEX INITIAL INNER INSERT INTEGER ' +
    'INTERSECT INTERVAL INTO IS ITERATE JOIN KEY KEYS KILL LATERAL LEADING LEAVE LEFT LEVEL ' +
    'LIKE LIMIT LINENO LOAD LOCALTIME LOCALTIMESTAMP LOCK LONG LOOP MATCH MAXEXTENTS MERGE ' +
    'MINUS MLSLABEL MOD MODE MODIFY NATIONAL NATURAL NOAUDIT NOCHECK NOCOMPRESS NONCLUSTERED ' +
    'NOT NOWAIT NULL NULLIF NUMBER OF OFF OFFLINE OFFSET OFFSETS ON ONLINE ONLY OPEN ' +
    'OPENDATASOURCE OPENQUERY OPENROWSET OPENXML OPTION OR ORDER OUTER OVER PCTFREE PERCENT ' +
    'PIVOT PLACING PLAN PRECISION PRIMARY PRINT PRIOR PRIVILEGES PROC PROCEDURE PUBLIC ' +
    'RAISERROR RANGE RAW READ READTEXT RECONFIGURE REFERENCES REGEXP RENAME REPEAT REPLACE ' +
    'REPLICATION REQUIRE RESOURCE RESTORE RESTRICT RETURN RETURNING REVERT REVOKE RIGHT RLIKE ' +
    'ROLLBACK ROW ROWCOUNT ROWGUIDCOL ROWID ROWNUM ROWS RULE SAVE SCHEMA SECURITYAUDIT SELECT ' +
    'SESSION SESSION_USER SET SETUSER SHARE SHOW SHUTDOWN SIZE SMALLINT SOME START STATISTICS ' +
    'SUCCESSFUL SYMMETRIC SYNONYM SYSDATE SYSTEM_USER TABLE TABLESAMPLE TEXTSIZE THEN TO TOP ' +
    'TRAILING TRAN TRANSACTION TRIGGER TRUE TRUNCATE TRY_CONVERT TSEQUAL UID UNION UNIQUE ' +
    'UNPIVOT UNTIL UPDATE UPDATETEXT USAGE USE USER USING VALIDATE VALUES VARCHAR VARCHAR2 ' +
    'VARIADIC VARYING VIEW WAITFOR WHEN WHENEVER WHERE WHILE WINDOW WITH WITHIN WRITETEXT XOR'
  ).split(' '),
);

/** Mots de la liste que la base accepte comme noms (schéma `public` de PostgreSQL…). */
const ALLOWED: Partial<Record<DbProvider, Set<string>>> = {
  postgres: new Set(['PUBLIC', 'COMMENT', 'DATE', 'LEVEL', 'SIZE', 'MODE', 'NUMBER', 'FILE']),
  duckdb: new Set(['PUBLIC', 'COMMENT', 'DATE', 'LEVEL', 'SIZE', 'MODE', 'NUMBER', 'FILE']),
  sqlite: new Set(['PUBLIC', 'COMMENT', 'DATE', 'LEVEL', 'SIZE', 'MODE', 'NUMBER', 'FILE']),
  mysql: new Set(['PUBLIC', 'COMMENT', 'DATE', 'LEVEL', 'SIZE', 'MODE', 'NUMBER', 'FILE']),
  mariadb: new Set(['PUBLIC', 'COMMENT', 'DATE', 'LEVEL', 'SIZE', 'MODE', 'NUMBER', 'FILE']),
};

/** Le nom est-il un mot réservé pour cette base (casse indifférente) ? */
export const isReserved = (provider: DbProvider, name: string) => {
  const upper = name.toUpperCase();
  return RESERVED.has(upper) && !ALLOWED[provider]?.has(upper);
};

/**
 * Nom d'objet tel qu'on l'écrit dans une requête : entre guillemets (ou crochets pour
 * SQL Server) seulement si nécessaire — caractères spéciaux, ou casse que la base ne garderait
 * pas sans guillemets (minuscules pour PostgreSQL, majuscules pour Oracle).
 */
export function quoteIdent(provider: DbProvider, name: string): string {
  // SOQL : noms d'API (lettres, chiffres, _), jamais délimités.
  if (provider === 'salesforce') return name;
  const simple = /^[A-Za-z_][A-Za-z0-9_$#]*$/.test(name) && !isReserved(provider, name);
  const keepsCase =
    provider === 'postgres'
      ? name === name.toLowerCase()
      : provider === 'oracle'
        ? name === name.toUpperCase()
        : true;
  if (simple && keepsCase) return name;
  if (provider === 'sql-server') return `[${name.replace(/]/g, ']]')}]`;
  if (provider === 'mysql' || provider === 'mariadb') return `\`${name.replace(/`/g, '``')}\``;
  return `"${name.replace(/"/g, '""')}"`;
}

/** Nom qualifié par le schéma (sauf schéma `main` de SQLite et DuckDB). */
export function qualifiedName(provider: DbProvider, object: { schema: string; name: string }) {
  const name = quoteIdent(provider, object.name);
  // Salesforce : objets sans schéma (`FROM Account`).
  if (provider === 'salesforce') return name;
  if ((provider === 'sqlite' || provider === 'duckdb') && object.schema === 'main') return name;
  return `${quoteIdent(provider, object.schema)}.${name}`;
}
