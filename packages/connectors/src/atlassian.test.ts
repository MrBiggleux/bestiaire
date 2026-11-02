import { describe, expect, it } from 'vitest';
import {
  atlassianDate,
  looksLocal,
  normalizeBaseUrl,
  suggestDeployment,
  urlBelongsTo,
} from './atlassian';

describe('sites Atlassian', () => {
  it('adresses normalisées comme le moteur', () => {
    expect(normalizeBaseUrl('acme.atlassian.net/')).toBe('https://acme.atlassian.net');
    expect(normalizeBaseUrl('https://issues.apache.org/jira/')).toBe(
      'https://issues.apache.org/jira',
    );
    expect(normalizeBaseUrl('http://jira.local:8080')).toBe('http://jira.local:8080');
    expect(normalizeBaseUrl('file:///etc/passwd')).toBeNull();
    expect(normalizeBaseUrl('  ')).toBeNull();
  });

  it('une adresse appartient à son site (hôte, port, chemin)', () => {
    const url = new URL('https://issues.apache.org/jira/browse/X-1');
    expect(urlBelongsTo(url, 'https://issues.apache.org/jira')).toBe(true);
    expect(urlBelongsTo(url, 'https://ISSUES.apache.org/jira/')).toBe(true);
    expect(urlBelongsTo(url, 'https://issues.apache.org/other')).toBe(false);
    expect(urlBelongsTo(url, 'https://issues.apache.org:8443/jira')).toBe(false);
    expect(urlBelongsTo(url, 'pas une adresse')).toBe(false);
  });

  it('hébergement proposé, jamais imposé', () => {
    expect(suggestDeployment('acme.atlassian.net')).toBe('cloud');
    expect(suggestDeployment('https://x.jira.com')).toBe('cloud');
    expect(suggestDeployment('https://jira.entreprise.fr')).toBe('server');
  });

  it('adresses du réseau local', () => {
    for (const local of [
      'http://localhost:8080',
      '10.0.0.5',
      'https://192.168.1.10/jira',
      'http://172.20.0.1',
      'jira.local',
      'http://[::1]:8090',
    ])
      expect(looksLocal(local), local).toBe(true);
    for (const remote of ['acme.atlassian.net', 'https://8.8.8.8', 'http://172.32.0.1', '::'])
      expect(looksLocal(remote), remote).toBe(false);
  });

  it('dates Atlassian', () => {
    expect(new Date(atlassianDate('2015-09-17T06:00:01.025+0000')).toISOString()).toBe(
      '2015-09-17T06:00:01.025Z',
    );
  });
});
