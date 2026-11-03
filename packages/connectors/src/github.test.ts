import { describe, expect, it } from 'vitest';
import {
  findGitHubReferences,
  formatGitHubReference,
  gitHubReferenceFromUrl,
  gitHubReferenceUrl,
  isCommitSha,
  parseGitHubReference,
  parseGitRemote,
  parseRepoRef,
} from './github';
import { CONNECTOR_ERROR_CODES } from './types';

const repo = (owner: string, name: string) => ({ owner, name });

// Mêmes cas que `crates/bestiaire-connectors/src/github/refs.rs`.
describe('références GitHub', () => {
  it('empreintes', () => {
    expect(isCommitSha('ae9906a')).toBe(true);
    expect(isCommitSha('a'.repeat(40))).toBe(true);
    expect(isCommitSha('ae990')).toBe(false);
    expect(isCommitSha('ae9906g')).toBe(false);
  });

  it('dépôts', () => {
    expect(parseRepoRef(' MrBiggleux/bestiaire.git ')).toEqual(repo('MrBiggleux', 'bestiaire'));
    for (const bad of ['bestiaire', 'a/b/c', 'a/..', '../b', 'a/b") { x }', 'a/', '/b'])
      expect(parseRepoRef(bad), bad).toBeNull();
  });

  it('adresses distantes Git', () => {
    const remote = (host: string, owner: string, name: string) => ({ host, owner, name });
    expect(parseGitRemote('https://github.com/contoso/shop.git')).toEqual(
      remote('github.com', 'contoso', 'shop'),
    );
    expect(parseGitRemote(' https://lea:ghp_secret@GitHub.com/contoso/shop/ ')).toEqual(
      remote('github.com', 'contoso', 'shop'),
    );
    expect(parseGitRemote('git@github.com:contoso/shop.git')).toEqual(
      remote('github.com', 'contoso', 'shop'),
    );
    expect(parseGitRemote('ssh://git@ghe.acme.fr:2222/plateforme/api.git')).toEqual(
      remote('ghe.acme.fr', 'plateforme', 'api'),
    );
    expect(parseGitRemote('https://ghe.acme.fr:8443/plateforme/api')).toEqual(
      remote('ghe.acme.fr:8443', 'plateforme', 'api'),
    );
    expect(parseGitRemote('ssh://git@ssh.github.com:443/contoso/shop.git')).toEqual(
      remote('github.com', 'contoso', 'shop'),
    );
    expect(parseGitRemote('git+ssh://git@github.com/contoso/my.repo.git')).toEqual(
      remote('github.com', 'contoso', 'my.repo'),
    );
    expect(parseGitRemote('git://github.com/contoso/shop')).toEqual(
      remote('github.com', 'contoso', 'shop'),
    );
    for (const bad of [
      '',
      'C:\\depots\\shop',
      'C:/depots/shop',
      '/srv/git/shop.git',
      '../shop',
      'file:///srv/git/o/r.git',
      'https://github.com/contoso',
      'https://gitlab.com/groupe/sous-groupe/projet.git',
      'ftp://github.com/o/r',
    ])
      expect(parseGitRemote(bad), bad).toBeNull();
  });

  it('références écrites', () => {
    expect(parseGitHubReference('#42')).toEqual({ kind: 'issue', repo: null, number: 42 });
    expect(parseGitHubReference(' GH-7 ')).toEqual({ kind: 'issue', repo: null, number: 7 });
    expect(parseGitHubReference('MrBiggleux/gitsune#51')).toEqual({
      kind: 'issue',
      repo: repo('MrBiggleux', 'gitsune'),
      number: 51,
    });
    expect(parseGitHubReference('o/r@AE9906A')).toEqual({
      kind: 'commit',
      repo: repo('o', 'r'),
      sha: 'ae9906a',
    });
    expect(parseGitHubReference('ae9906a')).toEqual({ kind: 'commit', repo: null, sha: 'ae9906a' });
    for (const bad of ['#', '#0', '#4x', 'o#1', 'o/r#', 'abc', 'o/r@xyz', '', '#99999999999'])
      expect(parseGitHubReference(bad), bad).toBeNull();
  });

  it('adresses', () => {
    const ref = (u: string, hosts?: string[]) => gitHubReferenceFromUrl(new URL(u), hosts);
    expect(ref('https://github.com/o/r/issues/42#issuecomment-1')).toEqual({
      kind: 'issue',
      repo: repo('o', 'r'),
      number: 42,
    });
    expect(ref('https://ghe.acme.fr/o/r/pull/7/files', ['github.com', 'ghe.acme.fr'])).toEqual({
      kind: 'pullRequest',
      repo: repo('o', 'r'),
      number: 7,
    });
    const commit = { kind: 'commit', repo: repo('o', 'r'), sha: 'ae9906a' };
    expect(ref('https://github.com/o/r/commit/ae9906a')).toEqual(commit);
    expect(ref('https://www.github.com/o/r/pull/7/commits/ae9906a')).toEqual(commit);
    expect(ref('https://github.com/o/r/actions/runs/123/job/456')).toEqual({
      kind: 'run',
      repo: repo('o', 'r'),
      runId: 123,
      jobId: 456,
    });
    expect(ref('https://github.com/o/r/actions/runs/1')).toEqual({
      kind: 'run',
      repo: repo('o', 'r'),
      runId: 1,
      jobId: null,
    });
    expect(ref('https://github.com/o/r/tree/main')).toBeNull();
    expect(ref('https://github.com/o/r')).toBeNull();
    // Hôte d'un compte inconnu.
    expect(ref('https://ghe.acme.fr/o/r/issues/1')).toBeNull();
  });

  it('références citées dans un texte', () => {
    const found = findGitHubReferences(
      'fix: pagination (#12, GH-3), voir MrBiggleux/gitsune#51 et o/r@ae9906a ; pas a#1, &#39;, gh-pages, x/y#z',
    );
    expect(found.map((f) => f.text)).toEqual([
      '#12',
      'GH-3',
      'MrBiggleux/gitsune#51',
      'o/r@ae9906a',
    ]);
    expect(found[2].index).toBe(34);
    expect(found[3].ref).toEqual({ kind: 'commit', repo: repo('o', 'r'), sha: 'ae9906a' });
    expect(findGitHubReferences('rien ici, ni deadbeef1')).toEqual([]);
  });

  it('formes courtes et adresses', () => {
    const current = repo('MrBiggleux', 'Bestiaire');
    const issue = parseGitHubReference('mrbiggleux/bestiaire#6')!;
    expect(formatGitHubReference(issue, current)).toBe('#6');
    expect(formatGitHubReference(issue)).toBe('mrbiggleux/bestiaire#6');
    expect(formatGitHubReference(parseGitHubReference('o/r@ae9906a1234')!, current)).toBe(
      'o/r@ae9906a',
    );
    expect(gitHubReferenceUrl(parseGitHubReference('#6')!, 'https://github.com/', current)).toBe(
      'https://github.com/MrBiggleux/Bestiaire/issues/6',
    );
    expect(gitHubReferenceUrl(parseGitHubReference('#6')!, 'https://github.com')).toBeNull();
    const job = gitHubReferenceFromUrl(new URL('https://github.com/o/r/actions/runs/7/job/8'))!;
    expect(gitHubReferenceUrl(job, 'https://ghe.acme.fr')).toBe(
      'https://ghe.acme.fr/o/r/actions/runs/7/job/8',
    );
    expect(formatGitHubReference(job)).toBe('o/r run 7/8');
  });

  it('codes d’erreur de GitHub déclarés une fois', () => {
    for (const code of ['missingScope', 'ssoRequired', 'deviceCodeExpired', 'pullRequestNotFound'])
      expect(CONNECTOR_ERROR_CODES).toContain(code);
    expect(new Set(CONNECTOR_ERROR_CODES).size).toBe(CONNECTOR_ERROR_CODES.length);
  });
});
