import { describe, expect, it } from 'vitest';
import {
  hasTrackerMatch,
  hostedRules,
  linkify,
  TRACKER_PRESETS,
  trackerMatches,
  trackerRules,
  type HostedRepoRef,
  type IssueTracker,
} from './links';

// Repris de Gitsune `src/lib/links.test.ts` (ae9906a), sans les pages de branches et de PR.

const github: HostedRepoRef = {
  provider: 'github',
  host: 'github.com',
  owner: 'MrBiggleux',
  name: 'gitsune',
  project: null,
  webUrl: 'https://github.com/MrBiggleux/gitsune',
};
const links = (text: string, rules = hostedRules(github)) =>
  linkify(text, rules)
    .filter((s) => s.href)
    .map((s) => [s.text, s.href]);

describe('liens et tickets', () => {
  it('adresses web, sans ponctuation finale', () => {
    expect(links('Voir https://exemple.fr/doc?a=1, puis (https://x.io/y).', [])).toEqual([
      ['https://exemple.fr/doc?a=1', 'https://exemple.fr/doc?a=1'],
      ['https://x.io/y', 'https://x.io/y'],
    ]);
  });

  it('adresses électroniques, mais pas les adresses SSH ni celles d’une URL', () => {
    expect(
      links(
        'Co-authored-by: Léa <lea.martin+git@exemple.fr>. Écrire à support@gitsune.dev, ' +
          'pas git@github.com:moi/depot.git ni https://x.fr/?a=b@c.fr ni @mention',
        [],
      ),
    ).toEqual([
      ['lea.martin+git@exemple.fr', 'mailto:lea.martin+git@exemple.fr'],
      ['support@gitsune.dev', 'mailto:support@gitsune.dev'],
      ['https://x.fr/?a=b@c.fr', 'https://x.fr/?a=b@c.fr'],
    ]);
  });

  it('GitHub : #12, GH-3 et autre/dépôt#4, mais pas les ancres ni les entités', () => {
    expect(
      links('fix #12 et GH-3, voir loggy/core#4 ; pas a#1 ni &#38; ni https://x.fr/#5'),
    ).toEqual([
      ['#12', 'https://github.com/MrBiggleux/gitsune/issues/12'],
      ['GH-3', 'https://github.com/MrBiggleux/gitsune/issues/3'],
      ['loggy/core#4', 'https://github.com/loggy/core/issues/4'],
      ['https://x.fr/#5', 'https://x.fr/#5'],
    ]);
  });

  it('règles personnalisées : motif, modèle, portée et règle invalide', () => {
    const jira: IssueTracker = {
      id: 'j',
      name: 'Jira',
      pattern: '\\b([A-Z][A-Z0-9]+-\\d+)\\b',
      url: 'https://acme.atlassian.net/browse/$1',
      enabled: true,
      scope: 'contoso',
    };
    const broken = { ...jira, id: 'b', pattern: '([' };
    expect(trackerRules([jira, broken], ['/home/moi/perso/app'])).toEqual([]);
    const rules = trackerRules([jira, broken], ['https://dev.azure.com/contoso/x/_git/y']);
    expect(rules).toHaveLength(1);
    expect(links('PROJ-42 : corrige le calcul', rules)).toEqual([
      ['PROJ-42', 'https://acme.atlassian.net/browse/PROJ-42'],
    ]);
  });

  it('le texte est conservé à l’identique', () => {
    const text = 'feat: #1 et https://a.b/c — fin';
    expect(
      linkify(text, hostedRules(github))
        .map((s) => s.text)
        .join(''),
    ).toBe(text);
  });

  it('GitLab, Azure Boards et Bitbucket', () => {
    const gitlab = { ...github, provider: 'gitlab', webUrl: 'https://gitlab.com/a/b' };
    expect(links('voir #3 et !4', hostedRules(gitlab))).toEqual([
      ['#3', 'https://gitlab.com/a/b/-/issues/3'],
      ['!4', 'https://gitlab.com/a/b/-/merge_requests/4'],
    ]);
    const azure = {
      ...github,
      provider: 'azure',
      host: 'dev.azure.com',
      owner: 'org',
      project: 'Mon projet',
      webUrl: 'https://dev.azure.com/org/Mon%20projet/_git/depot',
    };
    expect(links('AB#45', hostedRules(azure))).toEqual([
      ['AB#45', 'https://dev.azure.com/org/Mon%20projet/_workitems/edit/45'],
    ]);
    expect(hostedRules({ ...github, provider: 'generic' })).toEqual([]);
    expect(hostedRules(null)).toEqual([]);
  });

  it('références des règles personnalisées, sans doublon', () => {
    const preset = TRACKER_PRESETS.find((p) => p.name === 'Jira')!;
    const rules = trackerRules(
      [
        {
          ...preset,
          id: 'j',
          url: 'https://acme.atlassian.net/browse/$1',
          enabled: true,
          scope: '',
        },
      ],
      [],
    );
    const text = 'PAY-1 corrige #2 et PAY-1, voir OPS-9';
    expect(hasTrackerMatch(text, rules)).toBe(true);
    expect(hasTrackerMatch('rien ici', rules)).toBe(false);
    expect(trackerMatches(text, [...hostedRules(github), ...rules])).toEqual([
      { text: 'PAY-1', url: 'https://acme.atlassian.net/browse/PAY-1', rule: 'Jira' },
      { text: 'OPS-9', url: 'https://acme.atlassian.net/browse/OPS-9', rule: 'Jira' },
    ]);
    expect(trackerMatches(text, hostedRules(github))).toEqual([]);
  });
});
