import { describe, expect, it } from 'vitest';
import { pendingPermissions, threadItems, type AgentEvent, type ThreadEntry } from './agents';

const event = (e: AgentEvent): ThreadEntry => ({ kind: 'event', event: e, at: 0 });
const tool = (id: string, patch: Partial<Extract<AgentEvent, { type: 'tool' }>>): AgentEvent => ({
  type: 'tool',
  id,
  title: null,
  kind: null,
  status: null,
  detail: null,
  diffs: null,
  output: null,
  ...patch,
});

describe('fil de discussion d’un agent', () => {
  it('textes réunis, outil mis à jour à sa place, plan unique, autorisation répondue', () => {
    const items = threadItems([
      { kind: 'user', text: 'Ajoute une extension', at: 0 },
      event({ type: 'message', text: 'Je ' }),
      event({ type: 'message', text: 'regarde.' }),
      event({ type: 'plan', entries: [{ content: 'A', status: 'in_progress' }] }),
      event(tool('t1', { title: 'Modifier', kind: 'edit', status: 'pending' })),
      event({
        type: 'permission',
        requestId: '7',
        toolCallId: 't1',
        title: 'Modifier',
        detail: 'app.json',
        diffs: [],
        options: [],
      }),
      event({ type: 'plan', entries: [{ content: 'A', status: 'completed' }] }),
      { kind: 'answer', requestId: '7', optionId: 'ok', at: 0 },
      event(tool('t1', { status: 'completed' })),
      event({ type: 'turn-ended', stopReason: 'end_turn', costUsd: null }),
    ]);
    expect(items.map((i) => i.kind)).toEqual([
      'user',
      'message',
      'plan',
      'tool',
      'permission',
      'turn',
    ]);
    expect(items[1]).toMatchObject({ text: 'Je regarde.' });
    expect(items[2]).toMatchObject({ entries: [{ status: 'completed' }] });
    expect(items[3]).toMatchObject({
      tool: { title: 'Modifier', kind: 'edit', status: 'completed' },
    });
    expect(items[4]).toMatchObject({ answer: 'ok' });
    expect(pendingPermissions(items)).toEqual([]);
  });

  it('autorisation retirée par l’agent : marquée annulée', () => {
    const items = threadItems([
      event({
        type: 'permission',
        requestId: 'r',
        toolCallId: null,
        title: 'Bash',
        detail: 'npm ci',
        diffs: [],
        options: [],
      }),
    ]);
    expect(pendingPermissions(items)).toHaveLength(1);
    const cancelled = threadItems([
      event({
        type: 'permission',
        requestId: 'r',
        toolCallId: null,
        title: 'Bash',
        detail: null,
        diffs: [],
        options: [],
      }),
      event({ type: 'permission-cancelled', requestId: 'r' }),
    ]);
    expect(cancelled[0]).toMatchObject({ answer: 'cancelled' });
  });
});
