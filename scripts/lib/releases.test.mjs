import { describe, expect, it } from 'vitest';
import { choisirReleases, fichiersUtiles, versionDepuisTag } from './releases.mjs';

const asset = (name) => ({ id: name.length, name, size: 10 });
const release = (tag_name, options = {}) => ({
  tag_name,
  draft: false,
  assets: [asset(`App_${tag_name}_x64-setup.exe`), asset('latest.json')],
  ...options,
});

describe('versionDepuisTag', () => {
  it('lit les tags de la suite', () => {
    expect(versionDepuisTag('v0.3.0')).toBe('0.3.0');
    expect(versionDepuisTag('0.3.0')).toBe('0.3.0');
    expect(versionDepuisTag('loggy-v0.1.0')).toBe('0.1.0');
    expect(versionDepuisTag('gitsune-v1.0.0-beta.1')).toBe('1.0.0-beta.1');
  });

  it('refuse un tag sans version', () => {
    expect(versionDepuisTag('nightly')).toBeNull();
    expect(versionDepuisTag('v1.2')).toBeNull();
    expect(versionDepuisTag(undefined)).toBeNull();
  });
});

describe('fichiersUtiles', () => {
  it('ne garde que les installateurs', () => {
    const r = {
      assets: [
        asset('Gitsune_0.3.0_x64-setup.exe'),
        asset('Gitsune_0.3.0_x64-setup.exe.sig'),
        asset('Gitsune.app.tar.gz'),
        asset('latest.json'),
        asset('Gitsune_0.3.0_aarch64.dmg'),
      ],
    };
    expect(fichiersUtiles(r).map((a) => a.name)).toEqual([
      'Gitsune_0.3.0_x64-setup.exe',
      'Gitsune_0.3.0_aarch64.dmg',
    ]);
  });
});

describe('choisirReleases', () => {
  it('ignore brouillons, tags sans version et releases sans installateur', () => {
    const choisies = choisirReleases(
      [
        release('v0.4.0', { draft: true }),
        release('nightly'),
        release('v0.3.1', { assets: [asset('latest.json')] }),
        release('v0.3.0'),
        release('loggy-v0.1.0'),
      ],
      5,
    );
    expect(choisies.map((r) => r.version)).toEqual(['0.3.0', '0.1.0']);
  });

  it('trie par version et limite le nombre', () => {
    const choisies = choisirReleases([release('v0.9.0'), release('v0.10.0'), release('v0.8.0')], 2);
    expect(choisies.map((r) => r.version)).toEqual(['0.10.0', '0.9.0']);
  });

  it('garde la dernière version finale derrière des préversions', () => {
    const choisies = choisirReleases(
      [release('v1.0.0-rc.2'), release('v1.0.0-rc.1'), release('v0.9.0'), release('v0.8.0')],
      2,
    );
    expect(choisies.map((r) => r.version)).toEqual(['1.0.0-rc.2', '0.9.0']);
  });

  it('ne garde qu’une release par version (la première, la plus récente)', () => {
    const a = release('v0.2.0');
    const choisies = choisirReleases([a, release('loggy-v0.2.0')], 3);
    expect(choisies).toHaveLength(1);
    expect(choisies[0].release).toBe(a);
  });
});
