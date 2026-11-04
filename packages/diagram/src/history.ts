// Annuler / rétablir les modifications d'un diagramme : piles des états précédents (repris de
// Datanuki `src/store/diagramHistory.ts`, sans son store). Fonctions pures : l'application
// garde les piles où elle veut (store zustand par diagramme dans Datanuki) et applique l'état
// rendu par `undoStep` / `redoStep`.

/** Étapes gardées par défaut. */
export const HISTORY_LIMIT = 100;

export interface UndoStacks<T> {
  /** États avant chaque modification, le plus récent à la fin. */
  past: T[];
  /** Étapes annulées, à rétablir (la prochaine à la fin). */
  future: T[];
}

export const emptyStacks = <T>(): UndoStacks<T> => ({ past: [], future: [] });

/** Modification à venir : `before` est l'état à retrouver en l'annulant ; plus rien à rétablir. */
export function recordStep<T>(
  stacks: UndoStacks<T> | undefined,
  before: T,
  limit = HISTORY_LIMIT,
): UndoStacks<T> {
  return { past: [...(stacks?.past ?? []), before].slice(-limit), future: [] };
}

/**
 * Annuler (`past`) ou rétablir (`future`) : l'état à appliquer, et les piles où l'état courant
 * est passé de l'autre côté ; `undefined` s'il n'y a rien à faire.
 */
function step<T>(
  stacks: UndoStacks<T> | undefined,
  current: T,
  from: 'past' | 'future',
): { state: T; stacks: UndoStacks<T> } | undefined {
  const target = stacks?.[from].at(-1);
  if (!stacks || target === undefined) return undefined;
  return {
    state: target,
    stacks:
      from === 'past'
        ? { past: stacks.past.slice(0, -1), future: [...stacks.future, current] }
        : { past: [...stacks.past, current], future: stacks.future.slice(0, -1) },
  };
}

export const undoStep = <T>(stacks: UndoStacks<T> | undefined, current: T) =>
  step(stacks, current, 'past');

export const redoStep = <T>(stacks: UndoStacks<T> | undefined, current: T) =>
  step(stacks, current, 'future');

/** Chaque étape transformée (une table supprimée de la base retirée de toutes les étapes). */
export function mapSteps<T>(stacks: UndoStacks<T>, change: (state: T) => T): UndoStacks<T> {
  return { past: stacks.past.map(change), future: stacks.future.map(change) };
}
