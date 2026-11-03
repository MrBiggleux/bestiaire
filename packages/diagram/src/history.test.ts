import { describe, expect, it } from 'vitest';
import { mapSteps, recordStep, redoStep, undoStep, type UndoStacks } from './history';

describe('pile annuler / rétablir', () => {
  it('annule et rétablit, une nouvelle modification efface ce qui était à rétablir', () => {
    let current = 'a@0';
    let stacks: UndoStacks<string> | undefined;
    const change = (next: string) => {
      stacks = recordStep(stacks, current);
      current = next;
    };
    const apply = (result: ReturnType<typeof undoStep<string>>) => {
      if (!result) return;
      current = result.state;
      stacks = result.stacks;
    };
    change('a@10');
    change('a@10,b');
    apply(undoStep(stacks, current));
    expect(current).toBe('a@10');
    apply(undoStep(stacks, current));
    expect(current).toBe('a@0');
    expect(undoStep(stacks, current)).toBeUndefined();
    apply(redoStep(stacks, current));
    expect(current).toBe('a@10');
    change('a@20');
    expect(redoStep(stacks, current)).toBeUndefined();
    expect(stacks?.future).toEqual([]);
  });

  it('nombre d’étapes borné, étapes transformées', () => {
    let stacks: UndoStacks<number[]> | undefined;
    for (let i = 0; i < 5; i++) stacks = recordStep(stacks, [i, 99], 3);
    expect(stacks?.past).toEqual([
      [2, 99],
      [3, 99],
      [4, 99],
    ]);
    const cleaned = mapSteps(stacks!, (s) => s.filter((n) => n !== 99));
    expect(cleaned.past).toEqual([[2], [3], [4]]);
  });
});
