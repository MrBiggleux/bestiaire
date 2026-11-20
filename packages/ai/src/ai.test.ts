import { describe, expect, it } from 'vitest';
import {
  AI_PROVIDERS,
  COPILOT_AUTO,
  DEFAULT_MODELS,
  formatPrice,
  inputBudget,
  knownModels,
  localServerOf,
  providerInfo,
  transcribes,
} from './catalog';
import {
  applyEvent,
  emptyReply,
  messageText,
  pendingToolCalls,
  replyMessage,
  toolResultsMessage,
  userMessage,
} from './conversation';
import { promptLanguage, withoutFence, withoutThinking } from './text';
import { AI_ERROR_CODES, type StreamEvent } from './types';

/** Espaces insécables (séparateur de la monnaie en français) ramenées à des espaces. */
const plain = (text: string) => text.replace(/[\u00a0\u202f]/g, ' ');

describe('catalogue', () => {
  it('fournisseurs et modèles par défaut', () => {
    expect(AI_PROVIDERS).toEqual([
      'anthropic',
      'openai',
      'gemini',
      'copilot',
      'local',
      'compatible',
    ]);
    expect(DEFAULT_MODELS.anthropic).toBe(knownModels('anthropic')[0].id);
    expect(DEFAULT_MODELS.copilot).toBe(COPILOT_AUTO);
    expect(DEFAULT_MODELS.local).toBe('');
    expect(knownModels('openai').map((m) => m.tier)).toEqual(['fast', 'balanced', 'capable']);
    expect(providerInfo('gemini').keyPlaceholder).toBe('AIza…');
    expect(providerInfo('local').brand).toBeNull();
    expect(inputBudget('local')).toBe(24_000);
    expect(inputBudget('compatible')).toBe(60_000);
    expect(localServerOf('http://localhost:11434/v1/')?.name).toBe('Ollama');
    expect(localServerOf('http://ailleurs/v1')).toBeUndefined();
  });

  it('prix dans la langue de l’interface', () => {
    const [fast] = knownModels('anthropic');
    expect(plain(formatPrice(fast, 'fr'))).toBe('0,10 $ / 0,50 $');
    expect(formatPrice(fast, 'en')).toBe('$0.10 / $0.50');
    expect(plain(formatPrice(knownModels('anthropic')[2], 'fr'))).toBe('4 $ / 20 $');
  });

  it('codes d’erreur', () => {
    expect(new Set(AI_ERROR_CODES).size).toBe(20);
  });
});

describe('lecture des réponses', () => {
  it('réflexion et bloc de code retirés', () => {
    expect(withoutThinking('<think>hmm')).toBe('');
    expect(withoutThinking(' <think>a</think>\n\nfeat: x')).toBe('feat: x');
    expect(withoutThinking('feat: <think>')).toBe('feat: <think>');
    expect(withoutFence('```sh\necho a\n```')).toBe('echo a');
  });

  it('langue de la consigne', () => {
    expect(promptLanguage('fr')).toBe('French');
    expect(promptLanguage('sr-Latn')).toBe('Serbian (Latin script)');
    expect(promptLanguage('xx')).toBe('English');
  });
});

describe('conversation', () => {
  it('réponse construite au fil du flux, puis renvoyée', () => {
    const events: StreamEvent[] = [
      { type: 'text', text: 'Je lis ' },
      { type: 'text', text: 'le fichier.' },
      { type: 'toolCallStart', id: 't1', name: 'read_file' },
    ];
    expect(pendingToolCalls(events)).toEqual([{ id: 't1', name: 'read_file' }]);
    events.push({ type: 'toolCall', id: 't1', name: 'read_file', arguments: { path: 'a.cs' } });
    expect(pendingToolCalls(events)).toEqual([]);
    const start = emptyReply();
    const reply = events.reduce(applyEvent, start);
    expect(start.text).toBe('');
    expect(reply.text).toBe('Je lis le fichier.');
    expect(reply.stop).toBe('tool-use');
    expect(reply.toolCalls).toEqual([{ id: 't1', name: 'read_file', arguments: { path: 'a.cs' } }]);
    const message = replyMessage(reply);
    expect(messageText(message)).toBe('Je lis le fichier.');
    expect(message.content[1]).toEqual({
      type: 'toolCall',
      id: 't1',
      name: 'read_file',
      arguments: { path: 'a.cs' },
    });
    expect(
      toolResultsMessage([{ id: 't1', name: 'read_file', content: '…' }]).content[0].type,
    ).toBe('toolResult');
    expect(userMessage('Bonjour')).toEqual({
      role: 'user',
      content: [{ type: 'text', text: 'Bonjour' }],
    });
  });
});

describe('transcription', () => {
  it('seuls OpenAI et les serveurs compatibles transcrivent', () => {
    expect(AI_PROVIDERS.filter(transcribes)).toEqual(['openai', 'local', 'compatible']);
  });
});
