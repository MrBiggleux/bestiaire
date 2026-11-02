import { describe, expect, it } from 'vitest';
import { compactIssue, findJiraKeys, jiraKeyFromUrl, parseJiraKey } from './jira';
import type { JiraIssue } from './types';

describe('références Jira', () => {
  it('clés', () => {
    expect(parseJiraKey(' hhh-1 ')).toBe('HHH-1');
    expect(parseJiraKey('ABC2-42')).toBe('ABC2-42');
    expect(parseJiraKey('MY_PROJ-7')).toBe('MY_PROJ-7');
    for (const invalid of ['', 'HHH', 'HHH-', '-1', '1A-2', '2FA-1', 'HHH-1a', 'HH H-1', 'über-1'])
      expect(parseJiraKey(invalid), invalid).toBeNull();
  });

  it('adresses de tickets', () => {
    const key = (u: string) => jiraKeyFromUrl(new URL(u));
    expect(key('https://acme.atlassian.net/browse/PROJ-12')).toBe('PROJ-12');
    expect(key('https://issues.apache.org/jira/browse/hadoop-1?focusedCommentId=3')).toBe(
      'HADOOP-1',
    );
    expect(
      key('https://acme.atlassian.net/jira/software/projects/PROJ/boards/1?selectedIssue=PROJ-7'),
    ).toBe('PROJ-7');
    expect(key('https://acme.atlassian.net/jira/software/c/projects/PROJ/issues/PROJ-9')).toBe(
      'PROJ-9',
    );
    expect(key('https://acme.atlassian.net/jira/your-work')).toBeNull();
  });

  it('clés citées dans un texte', () => {
    expect(
      findJiraKeys('PAY-12 : corrige PAY-7 (voir OPS-3, PAY-12) ; pas utf-8 ni lib-2.0 ni X-1y'),
    ).toEqual(['PAY-12', 'PAY-7', 'OPS-3']);
    expect(findJiraKeys('fichier ABC-1.txt, branche feature/ABC-2-titre')).toEqual([]);
  });

  it('ticket réduit pour les listes', () => {
    const issue: JiraIssue = {
      key: 'PAY-1',
      siteId: 'a',
      siteName: 'Acme',
      url: 'https://acme.atlassian.net/browse/PAY-1',
      summary: 'Bouton inactif',
      status: { name: 'En cours', category: 'indeterminate' },
      issueType: { name: 'Bug', iconUrl: 'https://x/bug.png' },
      priority: null,
      assignee: { name: 'Camille', avatarUrl: null },
      reporter: { name: 'Léa', avatarUrl: null },
      project: 'Paiement',
      created: '2026-10-01',
      updated: '2026-10-02',
      dueDate: null,
      resolution: null,
      labels: ['ui'],
      description: 'Long texte',
    };
    const compact = compactIssue(issue);
    expect(compact.issueType).toEqual({ name: 'Bug', iconUrl: null });
    expect(compact.description).toBeNull();
    expect(compact.labels).toEqual([]);
    expect(compact.status).toEqual(issue.status);
  });
});
