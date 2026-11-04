// Suites de requêtes CodeQL, comme `bestiaire_analysis::codeql` (`pack_language`,
// `suite_reference`, `default_suite`). Modifier les deux ensemble (mêmes cas dans les tests).

import type { CodeqlSuite } from './types';

export const CODEQL_SUITES: readonly CodeqlSuite[] = [
  'code-scanning',
  'security-extended',
  'security-and-quality',
];

const ALIASES: Record<string, string> = {
  'javascript-typescript': 'javascript',
  typescript: 'javascript',
  js: 'javascript',
  ts: 'javascript',
  'java-kotlin': 'java',
  kotlin: 'java',
  'c-cpp': 'cpp',
  c: 'cpp',
  'c++': 'cpp',
  'c#': 'csharp',
  cs: 'csharp',
  py: 'python',
  rb: 'ruby',
};

/** Langage du pack de requêtes (`javascript-typescript` → `javascript`, `c#` → `csharp`). */
export function packLanguage(language: string): string {
  const lower = language.trim().toLowerCase();
  return ALIASES[lower] ?? lower;
}

/** `codeql/<langage>-queries:codeql-suites/<langage>-<suite>.qls`. */
export function suiteReference(language: string, suite: CodeqlSuite = 'code-scanning'): string {
  const pack = packLanguage(language);
  return `codeql/${pack}-queries:codeql-suites/${pack}-${suite}.qls`;
}
