// Agents de code locaux (`bestiaire-agents`) : GitHub Copilot CLI (ACP) et Claude Code (flux
// JSON). Types des événements, tels que le crate les sérialise, et lecture d'une suite
// d'événements en fil de discussion (`threadItems`). Fonctions pures, sans texte.

/** Agent pris en charge. */
export type AgentKind = 'copilot' | 'claude';

/** CLI installée ou non, et sa version. */
export interface AgentStatus {
  kind: AgentKind;
  installed: boolean;
  version: string | null;
}

export type AgentErrorCode =
  'notInstalled' | 'spawnFailed' | 'authRequired' | 'protocol' | 'agent' | 'exited';

export type ToolKind =
  'read' | 'edit' | 'delete' | 'move' | 'search' | 'execute' | 'think' | 'fetch' | 'other';

export type ToolStatus = 'pending' | 'in_progress' | 'completed' | 'failed';

/** Modification d'un fichier : `oldText` nul pour un fichier nouveau. */
export interface FileDiff {
  path: string;
  oldText: string | null;
  newText: string;
}

/** Appel d'outil ; dans une mise à jour, les champs nuls ne changent pas. */
export interface AgentToolCall {
  id: string;
  title: string | null;
  kind: ToolKind | null;
  status: ToolStatus | null;
  detail: string | null;
  diffs: FileDiff[] | null;
  output: string | null;
}

export type PlanStatus = 'pending' | 'in_progress' | 'completed';

export interface PlanEntry {
  content: string;
  status: PlanStatus;
}

export type PermissionKind = 'allow_once' | 'allow_always' | 'reject_once' | 'reject_always';

export interface PermissionOption {
  id: string;
  kind: PermissionKind;
  /** Libellé de l'agent (en anglais) ; l'application traduit d'après `kind`. */
  name: string;
}

/** Événement d'un agent. */
export type AgentEvent =
  | { type: 'ready'; sessionId: string; resumed: boolean }
  | { type: 'message'; text: string }
  | { type: 'thought'; text: string }
  | ({ type: 'tool' } & AgentToolCall)
  | { type: 'plan'; entries: PlanEntry[] }
  | {
      type: 'permission';
      requestId: string;
      toolCallId: string | null;
      title: string;
      detail: string | null;
      diffs: FileDiff[];
      options: PermissionOption[];
    }
  | { type: 'permission-cancelled'; requestId: string }
  | { type: 'turn-ended'; stopReason: string; costUsd: number | null }
  | { type: 'error'; code: AgentErrorCode; detail: string | null }
  | { type: 'exited'; code: number | null };

/** Élément d'un fil de discussion, reconstitué depuis les événements. */
export type ThreadItem =
  | { kind: 'user'; key: string; text: string }
  | { kind: 'message'; key: string; text: string }
  | { kind: 'thought'; key: string; text: string }
  | { kind: 'tool'; key: string; tool: AgentToolCall }
  | { kind: 'plan'; key: string; entries: PlanEntry[] }
  | {
      kind: 'permission';
      key: string;
      request: Extract<AgentEvent, { type: 'permission' }>;
      /** Choix fait (`null` : en attente), ou `cancelled`. */
      answer: string | null;
    }
  | { kind: 'turn'; key: string; stopReason: string; costUsd: number | null }
  | { kind: 'error'; key: string; code: AgentErrorCode; detail: string | null };

/** Entrée d'un fil enregistré : demande de l'utilisateur, événement de l'agent, réponse. */
export type ThreadEntry =
  | { kind: 'user'; text: string; at: number }
  | { kind: 'event'; event: AgentEvent; at: number }
  | { kind: 'answer'; requestId: string; optionId: string; at: number };

/**
 * Fil affichable depuis ses entrées : morceaux de texte réunis, appels d'outils mis à jour
 * à leur place, plan unique (le dernier, à la place du premier), autorisations avec leur
 * réponse. Fonction pure : appelée à chaque entrée nouvelle, mais en temps linéaire.
 */
export function threadItems(entries: ThreadEntry[]): ThreadItem[] {
  const items: ThreadItem[] = [];
  const tools = new Map<string, number>();
  const permissions = new Map<string, number>();
  let plan = -1;
  entries.forEach((entry, i) => {
    const key = `e${i}`;
    if (entry.kind === 'user') {
      items.push({ kind: 'user', key, text: entry.text });
      return;
    }
    if (entry.kind === 'answer') {
      const at = permissions.get(entry.requestId);
      if (at !== undefined) {
        const item = items[at] as Extract<ThreadItem, { kind: 'permission' }>;
        items[at] = { ...item, answer: entry.optionId };
      }
      return;
    }
    const event = entry.event;
    const last = items[items.length - 1];
    switch (event.type) {
      case 'message':
      case 'thought':
        if (last?.kind === event.type)
          items[items.length - 1] = { ...last, text: last.text + event.text };
        else items.push({ kind: event.type, key, text: event.text });
        return;
      case 'tool': {
        const { type: _type, ...call } = event;
        const at = tools.get(call.id);
        if (at === undefined) {
          tools.set(call.id, items.length);
          items.push({ kind: 'tool', key, tool: call });
        } else {
          const item = items[at] as Extract<ThreadItem, { kind: 'tool' }>;
          items[at] = { ...item, tool: mergeTool(item.tool, call) };
        }
        return;
      }
      case 'plan':
        if (plan >= 0) items[plan] = { kind: 'plan', key: items[plan].key, entries: event.entries };
        else {
          plan = items.length;
          items.push({ kind: 'plan', key, entries: event.entries });
        }
        return;
      case 'permission':
        permissions.set(event.requestId, items.length);
        items.push({ kind: 'permission', key, request: event, answer: null });
        return;
      case 'permission-cancelled': {
        const at = permissions.get(event.requestId);
        if (at !== undefined) {
          const item = items[at] as Extract<ThreadItem, { kind: 'permission' }>;
          if (item.answer === null) items[at] = { ...item, answer: 'cancelled' };
        }
        return;
      }
      case 'turn-ended':
        items.push({ kind: 'turn', key, stopReason: event.stopReason, costUsd: event.costUsd });
        return;
      case 'error':
        items.push({ kind: 'error', key, code: event.code, detail: event.detail });
        return;
      default:
        return;
    }
  });
  return items;
}

/** Mise à jour d'un appel d'outil : seuls les champs donnés changent. */
export function mergeTool(current: AgentToolCall, update: AgentToolCall): AgentToolCall {
  return {
    id: current.id,
    title: update.title ?? current.title,
    kind: update.kind ?? current.kind,
    status: update.status ?? current.status,
    detail: update.detail ?? current.detail,
    diffs: update.diffs ?? current.diffs,
    output: update.output ?? current.output,
  };
}

/** Autorisations encore en attente d'un fil (les plus anciennes d'abord). */
export const pendingPermissions = (items: ThreadItem[]) =>
  items.filter(
    (i): i is Extract<ThreadItem, { kind: 'permission' }> =>
      i.kind === 'permission' && i.answer === null,
  );
