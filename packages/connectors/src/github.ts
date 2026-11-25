// Références GitHub, comme `bestiaire_connectors::github::refs` : `#42`, `GH-42`,
// `owner/repo#42`, `owner/repo@sha`, empreinte seule, adresses d'issue, de PR, de commit,
// d'exécution et de job Actions. Modifier les deux ensemble (mêmes cas dans les tests).

import type { GitRemote, GitHubRef, RepoRef } from './types';

/** Empreinte de commit : 7 caractères hexadécimaux au moins (abrégée), 64 au plus. */
const SHA = /^[0-9a-f]{7,64}$/i;
/** Nom de propriétaire ou de dépôt : lettres, chiffres, `.`, `_`, `-` (100 au plus). */
const NAME = /^[\w.-]{1,100}$/;

export function isCommitSha(text: string): boolean {
  return SHA.test(text);
}

/** `propriétaire/nom` (`.git` final toléré), ou `null`. Même règle que `RepoRef::parse`. */
export function parseRepoRef(text: string): RepoRef | null {
  const slash = text.trim().indexOf('/');
  if (slash < 0) return null;
  const owner = text.trim().slice(0, slash);
  const name = text
    .trim()
    .slice(slash + 1)
    .replace(/\.git$/, '');
  const valid = (part: string) => NAME.test(part) && part !== '.' && part !== '..';
  return valid(owner) && valid(name) ? { owner, name } : null;
}

/**
 * Hôte, propriétaire et nom du dépôt d'une adresse distante Git : `https://github.com/o/r(.git)`
 * (identifiants retirés), `git@github.com:o/r.git`, `ssh://git@ghe.acme.fr:2222/o/r.git`,
 * `git://`, `git+ssh://`. L'hôte est en minuscules ; il garde le port d'une adresse web
 * (GitHub Enterprise sur `:8443`), jamais celui de SSH ; `ssh.github.com` (SSH sur le port
 * 443) donne `github.com`. `null` pour un chemin local ou une adresse qui ne désigne pas
 * `propriétaire/nom`.
 */
export function parseGitRemote(url: string): GitRemote | null {
  const text = url.trim();
  let host: string;
  let path: string;
  const scp = /^(?:[^@/\s]+@)?([\w.-]+):(?!\/)(.+)$/.exec(text);
  if (scp && !/^[a-z][a-z0-9+.-]*:\/\//i.test(text)) {
    // `C:\dépôt` ou `C:/dépôt` : un chemin Windows, pas un hôte.
    if (scp[1].length < 2) return null;
    host = scp[1].toLowerCase();
    path = scp[2];
  } else {
    let parsed: URL;
    try {
      parsed = new URL(text);
    } catch {
      return null;
    }
    const scheme = parsed.protocol.replace(/:$/, '').toLowerCase();
    const web = scheme === 'https' || scheme === 'http';
    if (!web && !['ssh', 'git', 'git+ssh', 'ssh+git'].includes(scheme)) return null;
    if (!parsed.hostname) return null;
    host = (web ? parsed.host : parsed.hostname).toLowerCase();
    path = decodeURIComponent(parsed.pathname);
  }
  if (host === 'ssh.github.com' || host === 'www.github.com') host = 'github.com';
  const repo = parseRepoRef(path.replace(/^\/+|\/+$/g, ''));
  return repo && host ? { host, owner: repo.owner, name: repo.name } : null;
}

/** Numéro d'issue ou de PR (1 à 10 chiffres, pas 0), ou `null`. */
function issueNumber(text: string | undefined): number | null {
  if (!text || !/^\d{1,10}$/.test(text)) return null;
  const n = Number(text);
  return n > 0 ? n : null;
}

/** Référence écrite dans un texte (sans adresse), ou `null`. */
export function parseGitHubReference(input: string): GitHubRef | null {
  const text = input.trim();
  const short = /^(?:#|GH-)(.*)$/.exec(text);
  if (short) {
    const number = issueNumber(short[1]);
    return number ? { kind: 'issue', repo: null, number } : null;
  }
  const hash = text.indexOf('#');
  if (hash >= 0) {
    const repo = parseRepoRef(text.slice(0, hash));
    const number = issueNumber(text.slice(hash + 1));
    return repo && number ? { kind: 'issue', repo, number } : null;
  }
  const at = text.indexOf('@');
  if (at >= 0) {
    const repo = parseRepoRef(text.slice(0, at));
    const sha = text.slice(at + 1);
    return repo && isCommitSha(sha) ? { kind: 'commit', repo, sha: sha.toLowerCase() } : null;
  }
  return isCommitSha(text) ? { kind: 'commit', repo: null, sha: text.toLowerCase() } : null;
}

/**
 * Référence désignée par une adresse GitHub : `/o/r/issues/42`, `/o/r/pull/42[/files…]`,
 * `/o/r/commit/<sha>`, `/o/r/pull/42/commits/<sha>`, `/o/r/actions/runs/7[/job/8]`.
 * `hosts` : hôtes acceptés (github.com et les GitHub Enterprise Server des comptes).
 */
export function gitHubReferenceFromUrl(
  url: URL,
  hosts: readonly string[] = ['github.com'],
): GitHubRef | null {
  const host = url.host.toLowerCase().replace(/^www\.github\.com$/, 'github.com');
  if (!hosts.some((h) => h.toLowerCase() === host)) return null;
  const [owner, name, kind, ...rest] = url.pathname.split('/').filter(Boolean);
  const repo = owner && name ? parseRepoRef(`${owner}/${name}`) : null;
  if (!repo) return null;
  if (kind === 'issues') {
    const number = issueNumber(rest[0]);
    return number ? { kind: 'issue', repo, number } : null;
  }
  const sha = kind === 'commit' ? rest[0] : kind === 'pull' && rest[1] === 'commits' ? rest[2] : '';
  if (sha && isCommitSha(sha)) return { kind: 'commit', repo, sha: sha.toLowerCase() };
  if (kind === 'pull') {
    const number = issueNumber(rest[0]);
    return number ? { kind: 'pullRequest', repo, number } : null;
  }
  if (kind === 'actions' && rest[0] === 'runs') {
    const runId = issueNumber(rest[1]);
    if (!runId) return null;
    if (rest[2] !== 'job') return { kind: 'run', repo, runId, jobId: null };
    const jobId = issueNumber(rest[3]);
    return jobId ? { kind: 'run', repo, runId, jobId } : null;
  }
  return null;
}

/** Référence trouvée dans un texte, avec sa place (pour en faire un lien). */
export interface GitHubTextRef {
  text: string;
  index: number;
  ref: GitHubRef;
}

/**
 * Références citées dans un texte (message de commit, titre de PR, note), dans l'ordre :
 * `owner/repo#42`, `owner/repo@sha`, `#42`, `GH-42`. Les empreintes seules ne sont pas
 * cherchées (trop de mots hexadécimaux) ; `#42` collé à un mot ou à `&` (entité HTML) non
 * plus, comme les règles de liens de Gitsune.
 */
export function findGitHubReferences(text: string): GitHubTextRef[] {
  const found: GitHubTextRef[] = [];
  const pattern =
    /(?<![\w/&.-])(?:([\w.-]+\/[\w.-]+)(?:#(\d+)|@([0-9a-f]{7,64}))|#(\d+)|GH-(\d+))(?![\w-])/gi;
  for (const match of text.matchAll(pattern)) {
    const ref = parseGitHubReference(match[0]);
    // `GH-` en majuscules seulement (`gh-pages` n'en est pas une).
    if (!ref || (match[5] && !match[0].startsWith('GH-'))) continue;
    found.push({ text: match[0], index: match.index, ref });
  }
  return found;
}

/** Forme courte d'une référence, relative au dépôt courant (`#42`, `o/r#42`, `o/r@ae9906a`). */
export function formatGitHubReference(ref: GitHubRef, current?: RepoRef | null): string {
  const same =
    !ref.repo ||
    (current &&
      ref.repo.owner.toLowerCase() === current.owner.toLowerCase() &&
      ref.repo.name.toLowerCase() === current.name.toLowerCase());
  const prefix = same || !ref.repo ? '' : `${ref.repo.owner}/${ref.repo.name}`;
  switch (ref.kind) {
    case 'issue':
    case 'pullRequest':
      return `${prefix}#${ref.number}`;
    case 'commit':
      return `${prefix}${prefix ? '@' : ''}${ref.sha.slice(0, 7)}`;
    case 'run':
      return `${prefix ? `${prefix} ` : ''}run ${ref.runId}${ref.jobId ? `/${ref.jobId}` : ''}`;
  }
}

/**
 * Adresse web d'une référence. `webUrl` : site du compte (`https://github.com`, celui d'un
 * GHES) ; `current` : dépôt des références sans dépôt (`null` sans dépôt connu). Une issue
 * et une PR partagent leur numérotation : `/issues/42` redirige vers la PR s'il le faut.
 */
export function gitHubReferenceUrl(
  ref: GitHubRef,
  webUrl: string,
  current?: RepoRef | null,
): string | null {
  const repo = ref.repo ?? current;
  if (!repo) return null;
  const base = `${webUrl.replace(/\/+$/, '')}/${repo.owner}/${repo.name}`;
  switch (ref.kind) {
    case 'issue':
      return `${base}/issues/${ref.number}`;
    case 'pullRequest':
      return `${base}/pull/${ref.number}`;
    case 'commit':
      return `${base}/commit/${ref.sha}`;
    case 'run':
      return `${base}/actions/runs/${ref.runId}${ref.jobId ? `/job/${ref.jobId}` : ''}`;
  }
}

/** Plafond de la recherche d'issues de GitHub (`github::MAX_SEARCH` du crate). */
export const MAX_ISSUE_SEARCH = 1000;

/** Propriétaires des « dépôts suivis » d'une recherche de PR (`MAX_PR_OWNERS` du kit). */
export const MAX_PR_OWNERS = 5;

/** Période par défaut et la plus longue des statistiques d'une personne (`contributor_stats`), en semaines. */
export const STATS_WEEKS = 12;
export const MAX_STATS_WEEKS = 52;

/** Dépôts lus au plus par la vue d'ensemble (`repository_overview`, `MAX_OVERVIEW` du kit). */
export const MAX_REPOSITORY_OVERVIEW = 1000;
