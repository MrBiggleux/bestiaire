// Types du contrat du crate `bestiaire-ai` (sérialisation serde : camelCase, énumérations en
// kebab-case ou en minuscules, `Option` absente ou `null`). Modifier les deux ensemble.

/* --- Fournisseurs ---------------------------------------------------------------------- */

/** Fournisseurs, dans l'ordre des réglages (`Provider`). */
export type AiProvider = 'anthropic' | 'openai' | 'gemini' | 'copilot' | 'local' | 'compatible';

/** Fournisseurs à clé d'API dont le catalogue propose les modèles. */
export type AiKeyedService = 'anthropic' | 'openai' | 'gemini';

/** Fournisseurs dont la clé est au trousseau (`Provider::key_name`). */
export type AiKeyHolder = AiKeyedService | 'compatible';

/** Fournisseur, modèle et adresse d'une demande (`Target`). */
export interface AiTarget {
  provider: AiProvider;
  /** Vide : le modèle par défaut du catalogue. */
  model: string;
  /** Adresse d'un modèle local ou d'un point d'accès compatible OpenAI. */
  endpoint?: string | null;
}

/** `AiTarget` et langue de la réponse en toutes lettres (`AiOptions`, « French »). */
export interface AiOptions extends AiTarget {
  language: string;
}

/** Clés présentes au trousseau (`KeyStatus`) ; jamais les clés elles-mêmes. */
export interface AiKeyStatus {
  anthropicKey: boolean;
  openaiKey: boolean;
  geminiKey: boolean;
  compatibleKey: boolean;
}

/** Règle du poste (`Policy`, variable `LOGINU_AI`…). */
export interface AiPolicy {
  disabled: boolean;
  localOnly: boolean;
}

/* --- Erreurs --------------------------------------------------------------------------- */

export type AiErrorCode =
  | 'aiDisabled'
  | 'aiKeyMissing'
  | 'aiKeyRejected'
  | 'aiKeystore'
  | 'aiBusy'
  | 'aiContextExceeded'
  | 'aiModelMissing'
  | 'aiServerUnreachable'
  | 'aiRefused'
  | 'aiProvider'
  | 'invalidInput'
  | 'copilotMissing'
  | 'copilotLogin'
  | 'processFailed'
  | 'io'
  | 'internal'
  | 'invalidUrl'
  | 'blocked'
  | 'timeout'
  | 'network';

/** Tous les codes (`ErrorCode::ALL`), pour vérifier que l'application les traduit tous. */
export const AI_ERROR_CODES: readonly AiErrorCode[] = [
  'aiDisabled',
  'aiKeyMissing',
  'aiKeyRejected',
  'aiKeystore',
  'aiBusy',
  'aiContextExceeded',
  'aiModelMissing',
  'aiServerUnreachable',
  'aiRefused',
  'aiProvider',
  'invalidInput',
  'copilotMissing',
  'copilotLogin',
  'processFailed',
  'io',
  'internal',
  'invalidUrl',
  'blocked',
  'timeout',
  'network',
];

export interface AiError {
  code: AiErrorCode;
  subject?: string;
  detail?: string;
}

/* --- Demandes -------------------------------------------------------------------------- */

export type Effort = 'low' | 'medium' | 'high';

export type Role = 'user' | 'assistant';

/** Appel d'outil demandé par le modèle. */
export interface ToolCall {
  id: string;
  name: string;
  /** Objet JSON (`{}` sans argument ; la chaîne reçue si elle est illisible). */
  arguments: unknown;
  /** Signature opaque de Gemini, à renvoyer telle quelle. */
  signature?: string;
}

/** Résultat d'un outil, rendu au modèle. */
export interface ToolResult {
  /** Identifiant de l'appel (`ToolCall.id`). */
  id: string;
  name: string;
  content: string;
  isError?: boolean;
}

export type Part =
  | { type: 'text'; text: string }
  | ({ type: 'toolCall' } & ToolCall)
  | ({ type: 'toolResult' } & ToolResult);

/** Message de la conversation ; les résultats d'outils sont dans un message `user`. */
export interface Message {
  role: Role;
  content: Part[];
}

/** Outil proposé au modèle : paramètres en JSON Schema. */
export interface Tool {
  name: string;
  description: string;
  inputSchema: Record<string, unknown>;
}

/** Demande complète (`Request`). */
export interface AiRequest {
  system?: string;
  messages: Message[];
  tools?: Tool[];
  maxTokens: number;
  effort?: Effort;
}

/** Forme courte : une consigne et un message (`Prompt`). */
export interface Prompt {
  system: string;
  user: string;
  maxTokens: number;
  effort?: Effort;
}

/* --- Réponses -------------------------------------------------------------------------- */

/** Évènement du flux (`StreamEvent`). */
export type StreamEvent =
  | { type: 'text'; text: string }
  | { type: 'toolCallStart'; id: string; name: string }
  | ({ type: 'toolCall' } & ToolCall);

export type StopReason = 'end' | 'max-tokens' | 'tool-use' | 'cancelled';

export interface Usage {
  inputTokens: number;
  outputTokens: number;
}

/** Réponse complète, ou son début si elle a été interrompue (`Reply`). */
export interface Reply {
  text: string;
  toolCalls: ToolCall[];
  stop: StopReason;
  usage?: Usage;
  cancelled: boolean;
}

/** Texte reçu et s'il a été interrompu (`AiText`, réponse des aides des applications). */
export interface AiText {
  text: string;
  cancelled: boolean;
}

/** Évènement des applications : morceau de texte de la demande `opId`. */
export interface AiChunk {
  opId: string;
  text: string;
}

/** Évènement complet de la demande `opId` (texte et appels d'outils). */
export interface AiStreamChunk {
  opId: string;
  event: StreamEvent;
}

/* --- GitHub Copilot CLI ---------------------------------------------------------------- */

export type CopilotAuthSource = 'env' | 'login' | 'gh';

export interface CopilotAuth {
  source: CopilotAuthSource;
  login: string | null;
  /** Hôte (`https://github.com`) ou nom de la variable d'environnement. */
  detail: string | null;
}

/** Installée ou non, sa version et d'où vient sa connexion (`CopilotStatus`). */
export interface CopilotStatus {
  installed: boolean;
  version: string | null;
  auth: CopilotAuth | null;
}

/** Code à saisir sur GitHub pour connecter la CLI (`DeviceCode`). */
export interface DeviceCode {
  url: string;
  code: string;
}

/* --- Catalogue (`catalog.json`, copie de `provider.rs`) ------------------------------- */

/** Gamme d'un modèle (texte d'aide traduit par l'application). */
export type ModelTier = 'fast' | 'balanced' | 'capable';

export interface KnownModel {
  id: string;
  name: string;
  tier: ModelTier;
  /** Dollars par million de jetons envoyés. */
  inputPrice: number;
  /** Dollars par million de jetons reçus. */
  outputPrice: number;
}

export interface ProviderInfo {
  provider: AiProvider;
  /** Nom de marque ; `null` : à traduire par l'application (modèle local, compatible). */
  brand: string | null;
  models: KnownModel[];
  defaultModel: string;
  keysUrl: string | null;
  keyPlaceholder: string | null;
}

export interface LocalServer {
  id: string;
  name: string;
  url: string;
  site: string;
}

/* --- Transcription ------------------------------------------------------------------- */

/** Phrase transcrite (`Segment`) : début et fin en millisecondes. */
export interface TranscriptionSegment {
  start: number;
  end: number;
  text: string;
}

/** Transcription d'un son par le fournisseur (`Transcription`). */
export interface Transcription {
  /** Code ISO 639-1 quand le service le donne (`fr`). */
  language: string;
  text: string;
  segments: TranscriptionSegment[];
}
