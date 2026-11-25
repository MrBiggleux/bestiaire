import { describe, expect, it } from 'vitest';
import { affectedServices, statusSourceOf, worstHealth } from './status';

describe('état des hébergeurs', () => {
  it('page de statut d’un hôte, comme en Rust', () => {
    expect(statusSourceOf('github.com')).toBe('github');
    expect(statusSourceOf('WWW.GitHub.com')).toBe('github');
    expect(statusSourceOf('dev.azure.com')).toBe('azure-devops');
    expect(statusSourceOf('contoso.visualstudio.com')).toBe('azure-devops');
    expect(statusSourceOf('bitbucket.org')).toBe('bitbucket');
    expect(statusSourceOf('gitlab.com')).toBe('gitlab');
    expect(statusSourceOf('github.contoso.com')).toBeNull();
  });

  it('santés ordonnées', () => {
    expect(worstHealth('degraded', 'maintenance')).toBe('degraded');
    expect(worstHealth('operational', 'major-outage')).toBe('major-outage');
    const services = [
      { name: 'Git', health: 'operational' as const, regions: [] },
      { name: 'Actions', health: 'partial-outage' as const, regions: [] },
      { name: 'Issues', health: 'major-outage' as const, regions: [] },
      { name: 'Webhooks', health: 'degraded' as const, regions: [] },
    ];
    expect(affectedServices(services).map((s) => s.name)).toEqual([
      'Issues',
      'Actions',
      'Webhooks',
    ]);
  });
});
