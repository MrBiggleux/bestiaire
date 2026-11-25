// État des hébergeurs côté interface (types de `bestiaire_connectors::status`) : page de
// statut d'un hôte, ordre des santés. Fonctions pures, sans texte.

import type { HostHealth, ServiceStatus, StatusSource } from './types';

/** Santés de la meilleure à la pire. */
export const HEALTH_ORDER: HostHealth[] = [
  'operational',
  'maintenance',
  'degraded',
  'partial-outage',
  'major-outage',
];

/** La pire de deux santés. */
export const worstHealth = (a: HostHealth, b: HostHealth): HostHealth =>
  HEALTH_ORDER.indexOf(a) >= HEALTH_ORDER.indexOf(b) ? a : b;

/**
 * Page de statut d'un hôte (même règle que `StatusSource::of_host` en Rust) ; `null` pour un
 * serveur auto-hébergé (GitHub Enterprise Server, GitLab, Bitbucket Data Center…).
 */
export function statusSourceOf(host: string): StatusSource | null {
  const h = host
    .trim()
    .replace(/\.$/, '')
    .toLowerCase()
    .replace(/^www\./, '');
  if (h === 'github.com' || h === 'api.github.com' || h === 'ssh.github.com') return 'github';
  if (h === 'bitbucket.org' || h === 'api.bitbucket.org') return 'bitbucket';
  if (h === 'dev.azure.com' || h === 'ssh.dev.azure.com' || h.endsWith('.visualstudio.com'))
    return 'azure-devops';
  if (h === 'gitlab.com') return 'gitlab';
  return null;
}

/** Services touchés (pas opérationnels), du plus touché au moins touché. */
export const affectedServices = (services: ServiceStatus[]) =>
  services
    .filter((s) => s.health !== 'operational')
    .sort((a, b) => HEALTH_ORDER.indexOf(b.health) - HEALTH_ORDER.indexOf(a.health));
