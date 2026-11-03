// Conversation côté interface : réponse construite au fil du flux (même accumulation que
// `read_stream` du crate) et messages à renvoyer au tour suivant (réponse, résultats d'outils).
//
// Astuce React : `applyEvent` rend un nouvel objet au lieu de modifier `reply` ; un store
// zustand (`set((s) => ({ reply: applyEvent(s.reply, event) }))`) voit alors le changement et
// ne redessine que les composants qui lisent la réponse.

import type { Message, Reply, StreamEvent, ToolCall, ToolResult } from './types';

/** Réponse vide, avant le premier évènement. */
export const emptyReply = (): Reply => ({ text: '', toolCalls: [], stop: 'end', cancelled: false });

/** Réponse après un évènement du flux. */
export function applyEvent(reply: Reply, event: StreamEvent): Reply {
  switch (event.type) {
    case 'text':
      return { ...reply, text: reply.text + event.text };
    case 'toolCall': {
      const call: ToolCall = { id: event.id, name: event.name, arguments: event.arguments };
      if (event.signature !== undefined) call.signature = event.signature;
      return { ...reply, toolCalls: [...reply.toolCalls, call], stop: 'tool-use' };
    }
    case 'toolCallStart':
      return reply;
  }
}

/** Message de l'utilisateur. */
export const userMessage = (text: string): Message => ({
  role: 'user',
  content: [{ type: 'text', text }],
});

/** Message de l'assistant pour la conversation : texte puis appels d'outils (`Reply::message`). */
export function replyMessage(reply: Reply): Message {
  return {
    role: 'assistant',
    content: [
      ...(reply.text === '' ? [] : [{ type: 'text' as const, text: reply.text }]),
      ...reply.toolCalls.map((call) => ({ type: 'toolCall' as const, ...call })),
    ],
  };
}

/** Résultats d'outils, à envoyer après la réponse qui les a demandés. */
export const toolResultsMessage = (results: readonly ToolResult[]): Message => ({
  role: 'user',
  content: results.map((result) => ({ type: 'toolResult' as const, ...result })),
});

/** Texte d'un message, morceaux mis bout à bout. */
export const messageText = (message: Message): string =>
  message.content.map((part) => (part.type === 'text' ? part.text : '')).join('');

/** Appel d'outil en cours d'écriture (annoncé, arguments pas encore reçus). */
export function pendingToolCalls(events: readonly StreamEvent[]): { id: string; name: string }[] {
  const done = new Set(events.flatMap((e) => (e.type === 'toolCall' ? [e.id] : [])));
  return events.flatMap((e) =>
    e.type === 'toolCallStart' && !done.has(e.id) ? [{ id: e.id, name: e.name }] : [],
  );
}
