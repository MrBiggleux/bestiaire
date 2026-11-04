import { describe, expect, it } from 'vitest';
import { BLOCKED_CATEGORIES, parseBlockedAddresses } from './blocked';

describe('adresses refusées', () => {
  it('détail lu en adresses et catégories', () => {
    expect(parseBlockedAddresses('198.18.0.12 benchmark; 10.1.2.3 private')).toEqual([
      { ip: '198.18.0.12', category: 'benchmark' },
      { ip: '10.1.2.3', category: 'private' },
    ]);
    expect(parseBlockedAddresses('fd00::1 unique-local; ::1 loopback')).toEqual([
      { ip: 'fd00::1', category: 'unique-local' },
      { ip: '::1', category: 'loopback' },
    ]);
    expect(parseBlockedAddresses(' 100.64.1.2 shared ')).toEqual([
      { ip: '100.64.1.2', category: 'shared' },
    ]);
    expect(parseBlockedAddresses('169.254.169.254 link-local')).toEqual([
      { ip: '169.254.169.254', category: 'link-local' },
    ]);
  });

  it('catégorie inconnue rendue comme réservée', () => {
    expect(parseBlockedAddresses('192.0.0.8 future-range')).toEqual([
      { ip: '192.0.0.8', category: 'reserved' },
    ]);
  });

  it('autre forme ou absence : aucune adresse', () => {
    expect(parseBlockedAddresses(undefined)).toEqual([]);
    expect(parseBlockedAddresses(null)).toEqual([]);
    expect(parseBlockedAddresses('  ')).toEqual([]);
    expect(
      parseBlockedAddresses(
        'error sending request for url (https://x/) : dns error : blocked address: x.atlassian.net',
      ),
    ).toEqual([]);
    expect(parseBlockedAddresses('10.1.2.3 private; n importe quoi')).toEqual([]);
    expect(parseBlockedAddresses('localhost loopback')).toEqual([]);
  });

  it('mêmes catégories que le Rust', () => {
    expect(BLOCKED_CATEGORIES).toEqual([
      'loopback',
      'private',
      'link-local',
      'shared',
      'benchmark',
      'unique-local',
      'reserved',
    ]);
  });
});
