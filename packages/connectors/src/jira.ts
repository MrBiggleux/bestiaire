// Références Jira, comme `bestiaire_connectors::jira::refs` (clé, adresse d'un ticket).
// Repris d'Inkoi `src/lib/jira.ts` (d5ddf2a) et de Gitsune (branche `claude/jolly-turing-klsrc2`,
// « mes tickets ouverts »).

import type { JiraIssue } from './types';

const KEY = /^[A-Z][A-Z0-9_]*-\d+$/;

/** Clé de ticket (`PROJ-123`) en majuscules, ou `null`. Même règle que `parse_key`. */
export function parseJiraKey(input: string): string | null {
  const key = input.trim().toUpperCase();
  return KEY.test(key) ? key : null;
}

/** Clé désignée par une adresse Jira : `/browse/KEY`, `?selectedIssue=KEY`, `/issues/KEY`. */
export function jiraKeyFromUrl(url: URL): string | null {
  const selected = parseJiraKey(url.searchParams.get('selectedIssue') ?? '');
  if (selected) return selected;
  const segments = url.pathname.split('/');
  for (let i = 0; i < segments.length - 1; i++) {
    if (['browse', 'issues', 'issue'].includes(segments[i])) {
      const key = parseJiraKey(segments[i + 1]);
      if (key) return key;
    }
  }
  return null;
}

/**
 * Clés de tickets citées dans un texte (message de commit, titre de PR, note), sans doublon,
 * dans l'ordre. Une clé est entourée de séparateurs : `fichier-1.txt` ou `ABC-12x` n'en sont
 * pas ; les minuscules ne comptent pas (`utf-8`).
 */
export function findJiraKeys(text: string): string[] {
  const found: string[] = [];
  for (const match of text.matchAll(/(?<![\w-])([A-Z][A-Z0-9_]*-\d+)(?![\w-]|\.\w)/g)) {
    if (!found.includes(match[1])) found.push(match[1]);
  }
  return found;
}

/** JQL de « Mes tickets ouverts » (action `my_issues`) : assignés, pas terminés. */
export const MY_ISSUES_JQL =
  'assignee = currentUser() AND statusCategory != Done ORDER BY updated DESC';

/**
 * Ticket réduit à ce qu'affichent les listes et tableaux, pour garder léger un cache de
 * centaines de tickets (affichage hors ligne, exports).
 */
export function compactIssue(issue: JiraIssue): JiraIssue {
  return {
    ...issue,
    issueType: issue.issueType && { name: issue.issueType.name, iconUrl: null },
    priority: issue.priority && { name: issue.priority.name, iconUrl: null },
    reporter: null,
    created: null,
    resolution: null,
    labels: [],
    description: null,
  };
}
