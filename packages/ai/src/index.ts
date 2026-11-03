// Couche IA de la suite Bestiaire côté interface (docs/KIT.md) : types du contrat du crate
// `bestiaire-ai` (fournisseurs, messages, flux, outils, erreurs, Copilot CLI), catalogue des
// modèles (copie générée de celui du crate), masquage des secrets avant l'envoi, lecture des
// réponses et conversation. Fonctions pures, sans React ni texte.

export {
  AI_PROVIDERS,
  COMPATIBLE_EXAMPLES,
  COPILOT_AUTO,
  COPILOT_INSTALL_URL,
  DEFAULT_LOCAL_URL,
  DEFAULT_MODELS,
  formatPrice,
  inputBudget,
  KEYED_PROVIDERS,
  knownModels,
  LOCAL_SERVERS,
  localServerOf,
  MODEL_TIERS,
  providerInfo,
} from './catalog';
export {
  applyEvent,
  emptyReply,
  messageText,
  pendingToolCalls,
  replyMessage,
  toolResultsMessage,
  userMessage,
} from './conversation';
export { createRedactor, MASK, maskValues, MIN_LENGTH, redact, urlCredentials } from './redact';
export { promptLanguage, withoutFence, withoutThinking } from './text';
export {
  AI_ERROR_CODES,
  type AiChunk,
  type AiError,
  type AiErrorCode,
  type AiKeyedService,
  type AiKeyHolder,
  type AiKeyStatus,
  type AiOptions,
  type AiPolicy,
  type AiProvider,
  type AiRequest,
  type AiStreamChunk,
  type AiTarget,
  type AiText,
  type CopilotAuth,
  type CopilotAuthSource,
  type CopilotStatus,
  type DeviceCode,
  type Effort,
  type KnownModel,
  type LocalServer,
  type Message,
  type ModelTier,
  type Part,
  type Prompt,
  type ProviderInfo,
  type Reply,
  type Role,
  type StopReason,
  type StreamEvent,
  type Tool,
  type ToolCall,
  type ToolResult,
  type Usage,
} from './types';
