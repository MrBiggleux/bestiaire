// Surprises des saisons : le code Konami (rafale) et les clics rapprochés sur le logo (qui lui
// mettent ou lui ôtent son accessoire). Logique pure, testée (surprises.test.ts).
//
// Repris de Datanuki 6a39788 `src/lib/festive.ts` (`KONAMI`, `konamiNext`, `logoClick`) ; sans
// différence.

/** Le code Konami : ↑ ↑ ↓ ↓ ← → ← → B A. */
export const KONAMI = [
  'ArrowUp',
  'ArrowUp',
  'ArrowDown',
  'ArrowDown',
  'ArrowLeft',
  'ArrowRight',
  'ArrowLeft',
  'ArrowRight',
  'b',
  'a',
] as const;

/**
 * Avancée dans le code Konami après une touche : nouvelle position (la longueur du code :
 * code complet). Une erreur repart de zéro, ou de un si la touche ouvre le code.
 */
export function konamiNext(progress: number, key: string): number {
  const k = key.length === 1 ? key.toLowerCase() : key;
  if (k === KONAMI[progress]) return progress + 1;
  // ↑ ↑ ↑ : on reste sur le deuxième ↑.
  if (k === 'ArrowUp' && progress === 2) return 2;
  return k === KONAMI[0] ? 1 : 0;
}

/** Clics rapprochés sur le logo qui lui mettent ou lui ôtent son accessoire (5 en 2 s). */
export const LOGO_CLICKS = 5;
const LOGO_WINDOW_MS = 2_000;

/** Clics gardés (les plus récents dans la fenêtre de temps) et accessoire basculé ou non. */
export function logoClick(
  clicks: readonly number[],
  now: number,
): { clicks: number[]; toggle: boolean } {
  const recent = [...clicks.filter((at) => now - at < LOGO_WINDOW_MS), now];
  return recent.length >= LOGO_CLICKS
    ? { clicks: [], toggle: true }
    : { clicks: recent, toggle: false };
}
