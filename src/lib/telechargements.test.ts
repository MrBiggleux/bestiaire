import { describe, expect, it } from 'vitest';
import {
  derniereVersion,
  detecterSysteme,
  fichierRecommande,
  formaterTaille,
  libelleFichier,
  parSysteme,
  urlFichier,
  type Fichier,
  type VersionPubliee,
} from './telechargements';

function fichier(nom: string, partiel: Partial<Fichier>): Fichier {
  return {
    nom,
    chemin: `gitsune/0.3.0/${nom}`,
    os: null,
    arch: 'x64',
    format: nom.split('.').pop() ?? '',
    nature: 'archive',
    taille: 1,
    sha256: '0',
    ...partiel,
  };
}

const FICHIERS: Fichier[] = [
  fichier('Gitsune_0.3.0_x64-setup.exe', { os: 'windows', nature: 'installateur' }),
  fichier('Gitsune_0.3.0_x64_fr-FR.msi', { os: 'windows', nature: 'installateur' }),
  fichier('Gitsune_0.3.0_aarch64.dmg', { os: 'macos', arch: 'arm64', nature: 'image-disque' }),
  fichier('gitsune_0.3.0_amd64.deb', { os: 'linux', nature: 'paquet' }),
  fichier('Gitsune_0.3.0_amd64.AppImage', { os: 'linux', format: 'AppImage', nature: 'appimage' }),
  fichier('outils.zip', {}),
];

describe('detecterSysteme', () => {
  it('reconnaît les systèmes de bureau', () => {
    expect(
      detecterSysteme({
        platform: 'Win32',
        userAgent: 'Mozilla/5.0 (Windows NT 10.0; Win64; x64)',
      }),
    ).toBe('windows');
    expect(
      detecterSysteme({
        platform: 'MacIntel',
        userAgent: 'Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)',
      }),
    ).toBe('macos');
    expect(
      detecterSysteme({ platform: 'Linux x86_64', userAgent: 'Mozilla/5.0 (X11; Linux x86_64)' }),
    ).toBe('linux');
  });

  it('ne recommande rien sur un mobile', () => {
    expect(
      detecterSysteme({ platform: 'Linux armv8l', userAgent: 'Mozilla/5.0 (Linux; Android 14)' }),
    ).toBeNull();
    expect(
      detecterSysteme({ userAgent: 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X)' }),
    ).toBeNull();
  });
});

describe('fichierRecommande', () => {
  it('propose le format le plus simple de chaque système', () => {
    expect(fichierRecommande(FICHIERS, 'windows')?.nom).toBe('Gitsune_0.3.0_x64-setup.exe');
    expect(fichierRecommande(FICHIERS, 'macos')?.nom).toBe('Gitsune_0.3.0_aarch64.dmg');
    expect(fichierRecommande(FICHIERS, 'linux')?.nom).toBe('Gitsune_0.3.0_amd64.AppImage');
  });

  it('ne propose rien pour un système absent', () => {
    expect(fichierRecommande(FICHIERS.slice(0, 2), 'linux')).toBeUndefined();
  });
});

describe('derniereVersion', () => {
  const v = (version: string): VersionPubliee => ({ version, date: '2026-10-25', fichiers: [] });

  it('préfère la dernière version finale à une préversion plus récente', () => {
    expect(derniereVersion([v('1.0.0-beta.1'), v('0.9.0'), v('0.8.0')])?.version).toBe('0.9.0');
  });

  it('propose une préversion quand il n’y a qu’elle', () => {
    expect(derniereVersion([v('0.1.0-beta.2')])?.version).toBe('0.1.0-beta.2');
    expect(derniereVersion([])).toBeUndefined();
  });
});

describe('présentation', () => {
  it('regroupe par système', () => {
    const { groupes, autres } = parSysteme(FICHIERS);
    expect(groupes.map((g) => [g.systeme, g.fichiers.length])).toEqual([
      ['windows', 2],
      ['macos', 1],
      ['linux', 2],
    ]);
    expect(autres.map((f) => f.nom)).toEqual(['outils.zip']);
  });

  it('décrit un fichier', () => {
    expect(libelleFichier(FICHIERS[0])).toBe('Installateur · .exe · 64 bits');
    expect(libelleFichier(FICHIERS[2])).toBe('Image disque · .dmg · Apple Silicon');
    expect(libelleFichier(FICHIERS[4])).toBe('AppImage · 64 bits');
    expect(
      libelleFichier(fichier('Loggy_0.2.0_x64.dmg', { os: 'macos', nature: 'image-disque' })),
    ).toBe('Image disque · .dmg · Intel');
  });

  it('formate les tailles', () => {
    expect(formaterTaille(512)).toBe('512 octets');
    expect(formaterTaille(84_200_000)).toBe('84,2 Mo');
    expect(formaterTaille(1_500_000_000)).toBe('1,5 Go');
  });

  it('encode les chemins', () => {
    expect(urlFichier(fichier('Mon fichier#1.zip', {}))).toBe(
      'telechargements/gitsune/0.3.0/Mon%20fichier%231.zip',
    );
  });
});
