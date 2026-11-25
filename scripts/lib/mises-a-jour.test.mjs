import { describe, expect, it } from 'vitest';
import {
  artefactsSignes,
  datePublication,
  estFichierMiseAJour,
  lireMisesAJour,
  manifesteDeVersion,
  manifestesDesCanaux,
  plateformesDe,
  urlArtefact,
  validerMisesAJour,
} from './mises-a-jour.mjs';

const SITE = 'https://bestiaire-apps.runasp.net';

/** Une version avec ses artefacts signés (signature : `sig-<nom>`, suivie d'un saut de ligne). */
const version = (numero, artefacts, options = {}) => ({
  version: numero,
  date: '2026-10-20',
  modifie: 0,
  notes: `Notes ${numero}`,
  artefacts: artefacts.map((chemin) => ({ chemin, signature: `sig-${chemin}\n` })),
  ...options,
});

describe('scripts/mises-a-jour.json', () => {
  it('se lit, avec Kagiryu', async () => {
    const config = await lireMisesAJour(undefined, {});
    expect(config.site).toBe(SITE);
    expect(config.applications).toContain('kagiryu');
  });

  it('prend l’adresse de BESTIAIRE_URL, sans barre oblique finale', () => {
    const contenu = { site: SITE, applications: [] };
    expect(validerMisesAJour(contenu, { BESTIAIRE_URL: 'https://nas.local/site/' }).site).toBe(
      'https://nas.local/site',
    );
    expect(validerMisesAJour(contenu, { BESTIAIRE_URL: ' ' }).site).toBe(SITE);
  });

  it('refuse une configuration invalide', () => {
    expect(() => validerMisesAJour({ site: SITE })).toThrow(/applications/);
    expect(() => validerMisesAJour({ site: 'ftp://x', applications: [] })).toThrow(/site/);
  });
});

describe('plateformesDe', () => {
  it('reconnaît les artefacts de Tauri', () => {
    expect(plateformesDe('Kagiryu_0.2.0_x64-setup.exe')?.plateformes).toEqual([
      'windows-x86_64-nsis',
      'windows-x86_64',
    ]);
    expect(plateformesDe('Kagiryu_0.2.0_x64_en-US.msi')?.plateformes).toEqual([
      'windows-x86_64-msi',
    ]);
    expect(plateformesDe('Kagiryu_0.2.0_aarch64.app.tar.gz')?.plateformes).toEqual([
      'darwin-aarch64-app',
      'darwin-aarch64',
    ]);
    expect(plateformesDe('Kagiryu_0.2.0_x64.app.tar.gz')?.plateformes).toEqual([
      'darwin-x86_64-app',
      'darwin-x86_64',
    ]);
    expect(plateformesDe('Kagiryu_0.2.0_universal.app.tar.gz')?.plateformes).toHaveLength(4);
    expect(plateformesDe('Kagiryu_0.2.0_amd64.AppImage')?.plateformes).toEqual([
      'linux-x86_64-appimage',
      'linux-x86_64',
    ]);
    expect(plateformesDe('Kagiryu_0.2.0_amd64.deb')?.plateformes).toEqual(['linux-x86_64-deb']);
    expect(plateformesDe('Kagiryu-0.2.0-1.x86_64.rpm')?.plateformes).toEqual(['linux-x86_64-rpm']);
  });

  it('ignore le reste', () => {
    expect(plateformesDe('Kagiryu_0.2.0_aarch64.dmg')).toBeNull();
    expect(plateformesDe('Kagiryu_0.2.0_x64-setup.exe.sig')).toBeNull();
    expect(plateformesDe('notes.md')).toBeNull();
  });
});

describe('artefactsSignes', () => {
  it('ne garde que les artefacts reconnus qui ont leur .sig à côté', () => {
    expect(
      artefactsSignes([
        'Kagiryu_0.2.0_x64-setup.exe',
        'Kagiryu_0.2.0_x64-setup.exe.sig',
        'Kagiryu_0.2.0_amd64.deb',
        'Kagiryu_0.2.0_aarch64.dmg',
        'Kagiryu_0.2.0_aarch64.dmg.sig',
        'notes.md',
      ]),
    ).toEqual(['Kagiryu_0.2.0_x64-setup.exe']);
  });
});

describe('urlArtefact', () => {
  it('encode chaque segment du chemin', () => {
    expect(
      urlArtefact(SITE, 'kagiryu', '0.2.0-beta.1', 'macos/Kagiryu 0.2.0_universal.app.tar.gz'),
    ).toBe(
      `${SITE}/telechargements/kagiryu/0.2.0-beta.1/macos/Kagiryu%200.2.0_universal.app.tar.gz`,
    );
  });
});

describe('datePublication', () => {
  it('prend la date de la release, sinon celle du dossier', () => {
    expect(datePublication('2026-10-28', 0)).toBe('2026-10-28T00:00:00Z');
    expect(datePublication('', Date.UTC(2026, 9, 27, 8, 30, 5, 123))).toBe('2026-10-27T08:30:05Z');
    expect(datePublication(undefined, Date.UTC(2026, 0, 2))).toBe('2026-01-02T00:00:00Z');
  });
});

describe('manifesteDeVersion', () => {
  it('donne chaque plateforme, signature épurée et URL absolue', () => {
    const manifeste = manifesteDeVersion(
      SITE,
      'kagiryu',
      version('0.2.0', ['Kagiryu_0.2.0_x64-setup.exe', 'Kagiryu_0.2.0_amd64.deb']),
    );
    expect(manifeste).toEqual({
      version: '0.2.0',
      notes: 'Notes 0.2.0',
      pub_date: '2026-10-20T00:00:00Z',
      platforms: {
        'linux-x86_64-deb': {
          signature: 'sig-Kagiryu_0.2.0_amd64.deb',
          url: `${SITE}/telechargements/kagiryu/0.2.0/Kagiryu_0.2.0_amd64.deb`,
        },
        'windows-x86_64': {
          signature: 'sig-Kagiryu_0.2.0_x64-setup.exe',
          url: `${SITE}/telechargements/kagiryu/0.2.0/Kagiryu_0.2.0_x64-setup.exe`,
        },
        'windows-x86_64-nsis': {
          signature: 'sig-Kagiryu_0.2.0_x64-setup.exe',
          url: `${SITE}/telechargements/kagiryu/0.2.0/Kagiryu_0.2.0_x64-setup.exe`,
        },
      },
    });
  });

  it('préfère l’archive propre à une architecture à l’archive universelle', () => {
    const { platforms } = manifesteDeVersion(
      SITE,
      'kagiryu',
      version('0.2.0', ['Kagiryu_0.2.0_aarch64.app.tar.gz', 'Kagiryu_0.2.0_universal.app.tar.gz']),
    );
    expect(platforms['darwin-aarch64'].url).toMatch(/_aarch64\.app\.tar\.gz$/);
    expect(platforms['darwin-aarch64-app'].url).toMatch(/_aarch64\.app\.tar\.gz$/);
    expect(platforms['darwin-x86_64'].url).toMatch(/_universal\.app\.tar\.gz$/);
    expect(platforms['darwin-x86_64-app'].url).toMatch(/_universal\.app\.tar\.gz$/);
  });

  it('renvoie null sans artefact signé', () => {
    expect(manifesteDeVersion(SITE, 'kagiryu', version('0.2.0', []))).toBeNull();
  });
});

describe('manifestesDesCanaux', () => {
  const exe = (v) => `Kagiryu_${v}_x64-setup.exe`;

  it('stable : dernière finale signée ; beta : dernière version signée', () => {
    const { stable, beta } = manifestesDesCanaux(SITE, 'kagiryu', [
      version('0.2.0', [exe('0.2.0')]),
      version('0.3.0-beta.1', [exe('0.3.0-beta.1')]),
      version('0.3.0-beta.2', []), // rien de signé
      version('0.1.0', [exe('0.1.0')]),
    ]);
    expect(stable?.version).toBe('0.2.0');
    expect(beta?.version).toBe('0.3.0-beta.1');
  });

  it('une finale plus récente que les préversions sert les deux canaux', () => {
    const { stable, beta } = manifestesDesCanaux(SITE, 'kagiryu', [
      version('1.0.0-beta.3', [exe('1.0.0-beta.3')]),
      version('1.0.0', [exe('1.0.0')]),
    ]);
    expect(stable?.version).toBe('1.0.0');
    expect(beta?.version).toBe('1.0.0');
  });

  it('une release marquée préversion ne va que sur beta', () => {
    const { stable, beta } = manifestesDesCanaux(SITE, 'kagiryu', [
      version('0.3.0', [exe('0.3.0')], { prerelease: true }),
      version('0.2.0', [exe('0.2.0')]),
    ]);
    expect(stable?.version).toBe('0.2.0');
    expect(beta?.version).toBe('0.3.0');
  });

  it('rien sans version signée', () => {
    expect(manifestesDesCanaux(SITE, 'kagiryu', [version('0.2.0', [])])).toEqual({
      stable: null,
      beta: null,
    });
    expect(
      manifestesDesCanaux(SITE, 'kagiryu', [version('0.2.0-beta.1', [exe('0.2.0-beta.1')])]),
    ).toMatchObject({ stable: null, beta: { version: '0.2.0-beta.1' } });
  });
});

describe('estFichierMiseAJour', () => {
  it('reconnaît manifestes, fraîcheur, signatures et archives .app', () => {
    expect(estFichierMiseAJour('telechargements/kagiryu/updates/stable.json')).toBe(true);
    expect(estFichierMiseAJour('telechargements/kagiryu/updates/beta.json')).toBe(true);
    expect(estFichierMiseAJour('telechargements/kagiryu/freshness.json')).toBe(true);
    expect(estFichierMiseAJour('telechargements/kagiryu/freshness.json.sig')).toBe(true);
    expect(
      estFichierMiseAJour('telechargements/kagiryu/0.2.0/Kagiryu_0.2.0_x64-setup.exe.sig'),
    ).toBe(true);
    expect(
      estFichierMiseAJour('telechargements/kagiryu/0.2.0/Kagiryu_0.2.0_universal.app.tar.gz'),
    ).toBe(true);
  });

  it('ignore le reste', () => {
    expect(estFichierMiseAJour('telechargements/manifeste.json')).toBe(false);
    expect(estFichierMiseAJour('telechargements/kagiryu/historique.json')).toBe(false);
    expect(estFichierMiseAJour('telechargements/kagiryu/0.2.0/notes.md')).toBe(false);
    expect(estFichierMiseAJour('telechargements/kagiryu/brouillon/x.sig')).toBe(false);
    expect(estFichierMiseAJour('assets/freshness.json')).toBe(false);
  });
});
