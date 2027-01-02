import { describe, expect, it } from 'vitest';
import {
  derniereVersion,
  detecterSysteme,
  fichierRecommande,
  formaterDate,
  formaterTaille,
  historiqueDe,
  langueDesNotes,
  notesDans,
  libelleFichier,
  parSysteme,
  sansSignatures,
  urlFichier,
  type Fichier,
  type Manifeste,
  type VersionPubliee,
} from './telechargements';
import { traduire, type CleMessage } from '../i18n';
import { en } from '../i18n/locales/en';
import { fr } from '../i18n/locales/fr';
import { sr } from '../i18n/locales/sr';

const tFr = (cle: CleMessage) => traduire(fr, cle);
const tEn = (cle: CleMessage) => traduire(en, cle);
const tSr = (cle: CleMessage) => traduire(sr, cle);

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

  it('ne propose pas une release marquée préversion, même avec un numéro de version finale', () => {
    const marquee = { ...v('1.3.0'), prerelease: true };
    expect(derniereVersion([marquee, v('1.2.0')])?.version).toBe('1.2.0');
    expect(derniereVersion([marquee])?.version).toBe('1.3.0');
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
    expect(libelleFichier(FICHIERS[0], tFr)).toBe('Installateur · .exe · 64 bits');
    expect(libelleFichier(FICHIERS[2], tFr)).toBe('Image disque · .dmg · Apple Silicon');
    expect(libelleFichier(FICHIERS[4], tFr)).toBe('AppImage · 64 bits');
    expect(
      libelleFichier(fichier('Loggy_0.2.0_x64.dmg', { os: 'macos', nature: 'image-disque' }), tFr),
    ).toBe('Image disque · .dmg · Intel');
    expect(libelleFichier(FICHIERS[0], tEn)).toBe('Installer · .exe · 64-bit');
    expect(libelleFichier(FICHIERS[0], tSr)).toBe('Instalacioni program · .exe · 64-bitni');
  });

  it('nomme le nœud de synchronisation de Kagiryu, sans jamais le recommander', () => {
    const noeud = fichier('kagiryu-node_0.8.0_linux_aarch64.tar.gz', {
      os: 'linux',
      arch: 'arm64',
      format: 'tar.gz',
      nature: 'noeud',
    });
    expect(libelleFichier(noeud, tFr)).toBe('Nœud de synchronisation · .tar.gz · ARM64');
    expect(libelleFichier(noeud, tEn)).toBe('Sync node · .tar.gz · ARM64');
    expect(libelleFichier(noeud, tSr)).toBe('Čvor za sinhronizaciju · .tar.gz · ARM64');
    // Ce n'est pas l'application : rien à mettre en avant pour Linux s'il est seul.
    expect(fichierRecommande([noeud], 'linux')).toBeUndefined();
  });

  it('formate les dates', () => {
    expect(formaterDate('2026-10-20', 'fr-FR')).toBe('20 octobre 2026');
    expect(formaterDate('2026-10-20', 'en-GB')).toBe('20 October 2026');
    expect(formaterDate('2026-10-20', 'sr-Latn-RS')).toMatch(/^20\. oktobar 2026/);
  });

  it('formate les tailles', () => {
    expect(formaterTaille(512, 'fr-FR', tFr)).toBe('512 octets');
    expect(formaterTaille(84_200_000, 'fr-FR', tFr)).toBe('84,2 Mo');
    expect(formaterTaille(1_500_000_000, 'fr-FR', tFr)).toBe('1,5 Go');
    expect(formaterTaille(84_200_000, 'en-GB', tEn)).toBe('84.2 MB');
    expect(formaterTaille(84_200_000, 'sr-Latn-RS', tSr)).toBe('84,2 MB');
  });

  it('encode les chemins', () => {
    expect(urlFichier(fichier('Mon fichier#1.zip', {}))).toBe(
      'telechargements/gitsune/0.3.0/Mon%20fichier%231.zip',
    );
  });
});

describe('historiqueDe', () => {
  const publiee: VersionPubliee = {
    version: '0.2.0',
    date: '2026-10-20',
    notes: '- deux',
    fichiers: [],
  };

  it('lit l’historique du manifeste', () => {
    const historique = [{ version: '0.3.0', date: '2026-11-01', prerelease: false, notes: '' }];
    expect(
      historiqueDe(
        { genere: null, applications: { loginu: { versions: [publiee], historique } } },
        'loginu',
      ),
    ).toBe(historique);
  });

  it('se rabat sur les versions publiées', () => {
    expect(
      historiqueDe({ genere: null, applications: { loginu: { versions: [publiee] } } }, 'loginu'),
    ).toEqual([{ version: '0.2.0', date: '2026-10-20', prerelease: false, notes: '- deux' }]);
    expect(historiqueDe({ genere: null, applications: {} }, 'gitsune')).toEqual([]);
  });
});

describe('sansSignatures', () => {
  it('ne propose pas les signatures des installateurs', () => {
    const exe = fichier('Gitsune_0.3.0_x64-setup.exe', { os: 'windows', nature: 'installateur' });
    const sig = { ...exe, nom: `${exe.nom}.sig`, chemin: `${exe.chemin}.sig`, format: 'sig' };
    const manifeste = {
      genere: null,
      applications: {
        gitsune: {
          versions: [
            {
              version: '0.3.0',
              date: '2026-11-01',
              fichiers: [exe, { ...sig, nature: 'signature' as Fichier['nature'] }],
            },
          ],
        },
      },
    };
    expect(sansSignatures(manifeste).applications.gitsune?.versions[0].fichiers).toEqual([exe]);
  });
});

describe('notesDans', () => {
  const manifeste: Manifeste = {
    genere: null,
    applications: {
      baku: {
        langueNotes: 'en',
        versions: [],
        historique: [
          {
            version: '0.2.0',
            date: '2026-12-22',
            prerelease: false,
            notes: '* argument sets',
            traductions: { fr: '* jeux d’arguments' },
          },
          { version: '0.1.0', date: '2026-12-01', prerelease: false, notes: '' },
        ],
      },
      gitsune: {
        versions: [],
        historique: [{ version: '1.0.0', date: '2026-10-20', prerelease: false, notes: '* blame' }],
      },
    },
  };

  it('affiche la traduction dans la langue du visiteur', () => {
    expect(notesDans(manifeste, 'baku', '0.2.0', 'fr')).toEqual({
      texte: '* jeux d’arguments',
      langue: 'fr',
      nonTraduites: false,
    });
  });

  it('garde les notes d’origine dans leur langue, ou faute de traduction', () => {
    expect(notesDans(manifeste, 'baku', '0.2.0', 'en')).toEqual({
      texte: '* argument sets',
      langue: 'en',
      nonTraduites: false,
    });
    expect(notesDans(manifeste, 'baku', '0.2.0', 'sr')).toEqual({
      texte: '* argument sets',
      langue: 'en',
      nonTraduites: true,
    });
  });

  it('prend les notes d’une version publiée, et rien pour une version sans notes', () => {
    expect(notesDans(manifeste, 'baku', '0.3.0', 'sr', '* notes.md')?.texte).toBe('* notes.md');
    expect(notesDans(manifeste, 'baku', '0.2.0', 'fr', '* notes.md')?.texte).toBe(
      '* jeux d’arguments',
    );
    expect(notesDans(manifeste, 'baku', '0.1.0', 'fr')).toBeNull();
  });

  it('suppose des notes en français sans langue donnée', () => {
    expect(langueDesNotes(manifeste, 'gitsune')).toBe('fr');
    expect(notesDans(manifeste, 'gitsune', '1.0.0', 'en')?.nonTraduites).toBe(true);
    expect(notesDans(manifeste, 'gitsune', '1.0.0', 'fr')?.nonTraduites).toBe(false);
  });
});
