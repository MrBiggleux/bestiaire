// Lecture des réponses, repris de Gitsune `src/lib/assist.ts` (même code dans Loginu et
// Makeneko) : réflexion écrite en ligne, bloc de code autour de la réponse, langue de la
// consigne.

/**
 * Texte reçu sans la réflexion que certains modèles locaux écrivent en tête
 * (`<think>…</think>`, Qwen, DeepSeek…) ; tant qu'elle n'est pas finie, rien n'est affiché.
 */
export function withoutThinking(text: string): string {
  if (!/^\s*<think>/.test(text)) return text;
  const end = text.indexOf('</think>');
  return end < 0 ? '' : text.slice(end + '</think>'.length).replace(/^\s+/, '');
}

/** Texte reçu sans le bloc de code qui l'entoure parfois (« ```sh … ``` »), ni blancs en tête. */
export const withoutFence = (text: string): string =>
  text
    .replace(/^\s*```[^\n]*\n?/, '')
    .replace(/\n?```\s*$/, '')
    .replace(/^\s+/, '');

const PROMPT_LANGUAGES: Record<string, string> = {
  fr: 'French',
  en: 'English',
  sr: 'Serbian (Latin script)',
  de: 'German',
  es: 'Spanish',
  it: 'Italian',
};

/**
 * Langue de l'interface en toutes lettres, pour la consigne (`fr` → `French`) ; une langue
 * inconnue donne l'anglais. Même lecture que `prompt_language` du crate.
 */
export const promptLanguage = (language: string): string =>
  PROMPT_LANGUAGES[language.split(/[-_]/)[0].toLowerCase()] ?? 'English';
