// Adresses des sites Atlassian, comme `bestiaire_connectors::atlassian` (normalisation,
// rattachement d'une adresse à un site). Repris d'Inkoi `src/lib/jira.ts` (d5ddf2a).

import type { Deployment } from './types';

/**
 * `acme.atlassian.net/` → `https://acme.atlassian.net` (chemin de base gardé, sans `/` final) ;
 * `null` si ce n'est pas une adresse http(s). Même règle que `normalize_base_url`.
 */
export function normalizeBaseUrl(input: string): string | null {
  const trimmed = input.trim();
  if (!trimmed) return null;
  try {
    const url = new URL(trimmed.includes('://') ? trimmed : `https://${trimmed}`);
    if (!['http:', 'https:'].includes(url.protocol) || !url.hostname) return null;
    return `${url.origin}${url.pathname.replace(/\/+$/, '')}`;
  } catch {
    return null;
  }
}

/** L'adresse appartient au site : même hôte (et port) et même début de chemin. */
export function urlBelongsTo(url: URL, baseUrl: string): boolean {
  try {
    const base = new URL(baseUrl);
    return (
      url.host.toLowerCase() === base.host.toLowerCase() &&
      url.pathname.startsWith(base.pathname.replace(/\/$/, ''))
    );
  } catch {
    return false;
  }
}

/**
 * Hébergement **proposé** dans un formulaire d'après l'adresse saisie (`*.atlassian.net` et
 * `*.jira.com` : Cloud). Le moteur ne devine jamais : l'utilisateur garde le choix, enregistré
 * dans le site (`deployment`).
 */
export function suggestDeployment(baseUrl: string): Deployment {
  try {
    const host = new URL(/:\/\//.test(baseUrl) ? baseUrl : `https://${baseUrl}`).hostname;
    return /\.(atlassian\.net|jira\.com)$/i.test(host) ? 'cloud' : 'server';
  } catch {
    return 'cloud';
  }
}

/**
 * Adresse d'un réseau local écrite en clair (`localhost`, `10.…`, `192.168.…`, `*.local`…) :
 * indice pour proposer l'option « réseau local » d'un site. Le moteur décide seul.
 */
export function looksLocal(baseUrl: string): boolean {
  let host: string;
  try {
    host = new URL(/:\/\//.test(baseUrl) ? baseUrl : `https://${baseUrl}`).hostname.toLowerCase();
  } catch {
    return false;
  }
  if (host === 'localhost' || host.endsWith('.local') || host.endsWith('.lan')) return true;
  if (host === '[::1]' || /^\[f[cd]/.test(host) || host.startsWith('[fe80')) return true;
  const parts = host.split('.').map(Number);
  if (parts.length !== 4 || parts.some((p) => !Number.isInteger(p) || p < 0 || p > 255))
    return false;
  const [a, b] = parts;
  return (
    a === 10 ||
    a === 127 ||
    (a === 172 && b >= 16 && b < 32) ||
    (a === 192 && b === 168) ||
    (a === 169 && b === 254) ||
    (a === 100 && b >= 64 && b < 128)
  );
}

/** Date Jira (`2015-09-17T06:00:01.025+0000`) en ISO standard, lisible par tous les moteurs. */
export const atlassianDate = (value: string) => value.replace(/([+-]\d\d)(\d\d)$/, '$1:$2');
