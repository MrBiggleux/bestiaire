// Défilement gardé par `<LogLines>` quand des lignes disparaissent au début d'une sortie bornée.

/**
 * Nouvel index de `row`, que des lignes retirées au début ont fait remonter : cherché depuis son
 * ancien index `from` vers le début (le coût est celui des lignes retirées) ; `-1` s'il n'est
 * plus là.
 */
export function shiftedIndex<T>(rows: readonly T[], row: T, from: number): number {
  for (let i = Math.min(from, rows.length - 1); i >= 0; i--) if (rows[i] === row) return i;
  return -1;
}
