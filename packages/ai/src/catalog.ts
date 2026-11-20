// Catalogue des fournisseurs (`crates/bestiaire-ai/src/provider.rs`), copié dans `catalog.json` :
// `BESTIAIRE_BLESS=1 cargo test -p bestiaire-ai` la régénère, un test vérifie qu'elle est à
// jour. Ne jamais recopier un modèle ici. Remplace `KEYED_SERVICES`, `LOCAL_SERVERS`,
// `DEFAULT_MODELS`… de `src/lib/assist.ts` (Gitsune, Loginu, Makeneko) et `providers.ts` (Inkoi).

import catalog from './catalog.json';
import type {
  AiKeyedService,
  AiProvider,
  KnownModel,
  LocalServer,
  ModelTier,
  ProviderInfo,
} from './types';

interface Catalog {
  providers: ProviderInfo[];
  budgets: { local: number; default: number };
  localServers: LocalServer[];
  compatibleExamples: string[];
  copilotAuto: string;
  copilotInstallUrl: string;
}

const data = catalog as unknown as Catalog;

/** Fournisseurs, dans l'ordre des réglages. */
export const AI_PROVIDERS: readonly AiProvider[] = data.providers.map((p) => p.provider);

/** Fournisseurs qui savent transcrire un son (`Provider::transcribes`). */
export const TRANSCRIBING_PROVIDERS: readonly AiProvider[] = ['openai', 'local', 'compatible'];

/** Taille maximale d'un son envoyé au fournisseur (`MAX_AUDIO`, limite d'OpenAI). */
export const MAX_AUDIO = 25 * 1024 * 1024;

/** Modèle de transcription par défaut (`TRANSCRIPTION_MODEL`). */
export const TRANSCRIPTION_MODEL = 'whisper-1';

export function transcribes(provider: AiProvider): boolean {
  return TRANSCRIBING_PROVIDERS.includes(provider);
}

/** Fournisseurs à clé d'API dont on propose les modèles. */
export const KEYED_PROVIDERS: readonly AiKeyedService[] = ['anthropic', 'openai', 'gemini'];

/** Gammes, du plus rapide au plus capable. */
export const MODEL_TIERS: readonly ModelTier[] = ['fast', 'balanced', 'capable'];

/** Fiche d'un fournisseur : modèles proposés, page des clés, exemple de clé. */
export function providerInfo(provider: AiProvider): ProviderInfo {
  return data.providers.find((p) => p.provider === provider) ?? data.providers[0];
}

/** Modèles proposés (du plus rapide au plus capable ; vides pour Copilot et les serveurs). */
export const knownModels = (provider: AiProvider): readonly KnownModel[] =>
  providerInfo(provider).models;

/** Copilot : `auto` laisse Copilot choisir le modèle (selon l'abonnement). */
export const COPILOT_AUTO: string = data.copilotAuto;

/** Installation de GitHub Copilot CLI (documentation de GitHub). */
export const COPILOT_INSTALL_URL: string = data.copilotInstallUrl;

/** Modèle choisi par fournisseur, à défaut du réglage (vide : choisi dans la liste du serveur). */
export const DEFAULT_MODELS: Readonly<Record<AiProvider, string>> = Object.fromEntries(
  data.providers.map((p) => [p.provider, p.defaultModel]),
) as Record<AiProvider, string>;

/** Serveurs de modèles locaux courants (API compatible OpenAI) ; le premier par défaut. */
export const LOCAL_SERVERS: readonly LocalServer[] = data.localServers;

/** Adresse du modèle local par défaut (LM Studio). */
export const DEFAULT_LOCAL_URL: string = data.localServers[0].url;

/** Serveur connu dont c'est l'adresse (à la barre oblique finale près). */
export const localServerOf = (url: string): LocalServer | undefined =>
  LOCAL_SERVERS.find((s) => s.url === url.trim().replace(/\/+$/, ''));

/** Points d'accès compatibles OpenAI connus, proposés comme exemples d'adresse. */
export const COMPATIBLE_EXAMPLES: readonly string[] = data.compatibleExamples;

/**
 * Taille du contexte envoyé, en caractères : réduite pour un modèle local
 * (`Provider::input_budget`).
 */
export const inputBudget = (provider: AiProvider): number =>
  provider === 'local' ? data.budgets.local : data.budgets.default;

/**
 * Prix d'un modèle par million de jetons, entrée / sortie, dans la langue de l'interface
 * (`0,10 $ / 0,50 $` en français, `$0.10 / $0.50` en anglais).
 */
export function formatPrice(model: KnownModel, locale: string): string {
  const format = (price: number) =>
    new Intl.NumberFormat(locale, {
      style: 'currency',
      currency: 'USD',
      currencyDisplay: 'narrowSymbol',
      minimumFractionDigits: Number.isInteger(price) ? 0 : 2,
      maximumFractionDigits: 2,
    }).format(price);
  return `${format(model.inputPrice)} / ${format(model.outputPrice)}`;
}
