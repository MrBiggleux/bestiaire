import { describe, expect, it } from 'vitest';
import {
  comparerFichiers,
  comparerVersions,
  decrireFichier,
  decrireFichiers,
  MOTIF_VERSION,
} from './fichiers.mjs';

describe('decrireFichier', () => {
  it('reconnaît les noms produits par Tauri', () => {
    expect(decrireFichier('Gitsune_0.3.0_x64-setup.exe')).toEqual({
      os: 'windows',
      arch: 'x64',
      format: 'exe',
      nature: 'installateur',
    });
    expect(decrireFichier('Gitsune_0.3.0_x64_fr-FR.msi')).toMatchObject({
      os: 'windows',
      format: 'msi',
      nature: 'installateur',
    });
    expect(decrireFichier('Loginu_0.2.0_aarch64.dmg')).toEqual({
      os: 'macos',
      arch: 'arm64',
      format: 'dmg',
      nature: 'image-disque',
    });
    expect(decrireFichier('Loginu_0.2.0_amd64.AppImage')).toMatchObject({
      os: 'linux',
      arch: 'x64',
      nature: 'appimage',
    });
    expect(decrireFichier('loginu_0.2.0_amd64.deb')).toMatchObject({ os: 'linux', format: 'deb' });
    expect(decrireFichier('Loginu-0.2.0-1.x86_64.rpm')).toMatchObject({
      os: 'linux',
      arch: 'x64',
      format: 'rpm',
    });
  });

  it('déduit le système d’une archive de son nom ou de son dossier', () => {
    expect(decrireFichier('Galerisu_0.3.0_windows_x64-portable.zip')).toEqual({
      os: 'windows',
      arch: 'x64',
      format: 'zip',
      nature: 'portable',
    });
    expect(decrireFichier('windows/Galerisu-portable.zip')).toMatchObject({
      os: 'windows',
      nature: 'portable',
    });
    expect(decrireFichier('loggy-server-0.2.0-linux-x64.tar.gz')).toMatchObject({
      os: 'linux',
      format: 'tar.gz',
      nature: 'serveur',
    });
    // « darwin » ne doit pas être pris pour « win ».
    expect(decrireFichier('outil-darwin-arm64.zip')).toMatchObject({ os: 'macos', arch: 'arm64' });
    expect(decrireFichier('archive.zip')).toMatchObject({ os: null, nature: 'archive' });
  });

  it('distingue un exécutable portable d’un installateur', () => {
    expect(decrireFichier('Makeneko.exe')).toMatchObject({ nature: 'executable' });
  });

  it('ignore les signatures (seules), notes et formats inconnus', () => {
    expect(decrireFichier('Gitsune_0.3.0_x64-setup.exe.sig')).toBeNull();
    expect(decrireFichier('Gitsune.app.tar.gz')).toBeNull();
    expect(decrireFichier('notes.md')).toBeNull();
    expect(decrireFichier('.DS_Store')).toBeNull();
    expect(decrireFichier('photo.png')).toBeNull();
  });
});

describe('decrireFichiers', () => {
  it('attache chaque signature à son installateur', () => {
    expect(
      decrireFichiers([
        'Gitsune_0.3.0_x64-setup.exe',
        'Gitsune_0.3.0_x64-setup.exe.sig',
        'Gitsune_0.3.0_amd64.AppImage.SIG',
        'Gitsune_0.3.0_amd64.AppImage',
        'linux/outil.tar.gz',
        'linux/outil.tar.gz.sig',
      ]),
    ).toEqual([
      {
        chemin: 'Gitsune_0.3.0_x64-setup.exe',
        description: { os: 'windows', arch: 'x64', format: 'exe', nature: 'installateur' },
      },
      {
        chemin: 'Gitsune_0.3.0_x64-setup.exe.sig',
        description: { os: 'windows', arch: 'x64', format: 'sig', nature: 'signature' },
      },
      {
        chemin: 'Gitsune_0.3.0_amd64.AppImage.SIG',
        description: { os: 'linux', arch: 'x64', format: 'sig', nature: 'signature' },
      },
      {
        chemin: 'Gitsune_0.3.0_amd64.AppImage',
        description: { os: 'linux', arch: 'x64', format: 'AppImage', nature: 'appimage' },
      },
      {
        chemin: 'linux/outil.tar.gz',
        description: { os: 'linux', arch: null, format: 'tar.gz', nature: 'archive' },
      },
      {
        chemin: 'linux/outil.tar.gz.sig',
        description: { os: 'linux', arch: null, format: 'sig', nature: 'signature' },
      },
    ]);
  });

  it('ignore une signature orpheline', () => {
    expect(
      decrireFichiers([
        'Gitsune.app.tar.gz',
        'Gitsune.app.tar.gz.sig',
        'Gitsune_0.3.0_x64-setup.exe.sig',
        'notes.md.sig',
        'windows/Gitsune_0.3.0_x64-setup.exe',
      ]).map((f) => f.chemin),
    ).toEqual(['windows/Gitsune_0.3.0_x64-setup.exe']);
  });
});

describe('comparerVersions', () => {
  it('suit l’ordre semver', () => {
    const versions = ['0.9.2', '0.10.0', '1.0.0-beta.2', '1.0.0', '1.0.0-beta.10', '0.10.0-rc.1'];
    expect(versions.sort(comparerVersions)).toEqual([
      '0.9.2',
      '0.10.0-rc.1',
      '0.10.0',
      '1.0.0-beta.2',
      '1.0.0-beta.10',
      '1.0.0',
    ]);
  });

  it('compare les préversions identifiant par identifiant (semver, § 11)', () => {
    // L'exemple de la spécification, dans l'ordre.
    const ordre = [
      '1.0.0-alpha',
      '1.0.0-alpha.1',
      '1.0.0-alpha.beta',
      '1.0.0-beta',
      '1.0.0-beta.2',
      '1.0.0-beta.11',
      '1.0.0-rc.1',
      '1.0.0',
    ];
    expect([...ordre].reverse().sort(comparerVersions)).toEqual(ordre);
    // Un nombre passe avant un texte, deux textes se comparent dans l'ordre ASCII.
    expect(comparerVersions('1.0.0-1', '1.0.0-alpha')).toBeLessThan(0);
    expect(comparerVersions('1.0.0-Beta', '1.0.0-alpha')).toBeLessThan(0);
  });

  it('distingue deux préversions qui contiennent un tiret', () => {
    expect(comparerVersions('1.0.0-rc-1', '1.0.0-rc-2')).toBeLessThan(0);
    expect(comparerVersions('1.0.0-rc-2', '1.0.0-rc-1')).toBeGreaterThan(0);
    expect(comparerVersions('1.0.0-rc-1', '1.0.0-rc-1')).toBe(0);
    expect(comparerVersions('1.0.0-rc-1', '1.0.0')).toBeLessThan(0);
    expect(['1.0.0-rc-2', '1.0.0', '1.0.0-rc-1'].sort(comparerVersions)).toEqual([
      '1.0.0-rc-1',
      '1.0.0-rc-2',
      '1.0.0',
    ]);
  });

  it('ignore les métadonnées de construction', () => {
    expect(comparerVersions('1.0.0+build.5', '1.0.0')).toBe(0);
    expect(comparerVersions('1.0.0-rc.1+a-b', '1.0.0-rc.1')).toBe(0);
  });

  it('reconnaît les noms de dossier de version', () => {
    expect(MOTIF_VERSION.test('0.3.0')).toBe(true);
    expect(MOTIF_VERSION.test('1.0.0-beta.1')).toBe(true);
    expect(MOTIF_VERSION.test('v0.3.0')).toBe(false);
    expect(MOTIF_VERSION.test('latest')).toBe(false);
  });
});

describe('comparerFichiers', () => {
  it('range par système puis met l’installateur en premier', () => {
    const noms = [
      'Gitsune-0.3.0-1.x86_64.rpm',
      'gitsune_0.3.0_amd64.deb',
      'Gitsune_0.3.0_amd64.AppImage',
      'Gitsune_0.3.0_aarch64.dmg',
      'Gitsune_0.3.0_x64_fr-FR.msi',
      'Gitsune_0.3.0_x64-setup.exe',
    ];
    const fichiers = noms.map((nom) => ({ nom, ...decrireFichier(nom) }));
    expect(fichiers.sort(comparerFichiers).map((f) => f.nom)).toEqual([
      'Gitsune_0.3.0_x64-setup.exe',
      'Gitsune_0.3.0_x64_fr-FR.msi',
      'Gitsune_0.3.0_aarch64.dmg',
      'Gitsune_0.3.0_amd64.AppImage',
      'gitsune_0.3.0_amd64.deb',
      'Gitsune-0.3.0-1.x86_64.rpm',
    ]);
  });
});

describe('noms réels des releases de la suite', () => {
  it('reconnaît les fichiers de Loginu 0.2.0', () => {
    expect(decrireFichier('loggy-server-aarch64-apple-darwin.tar.gz')).toEqual({
      os: 'macos',
      arch: 'arm64',
      format: 'tar.gz',
      nature: 'serveur',
    });
    expect(decrireFichier('loggy-server-x86_64-pc-windows-msvc.zip')).toMatchObject({
      os: 'windows',
      arch: 'x64',
      nature: 'serveur',
    });
    expect(decrireFichier('loggy-server-x86_64-unknown-linux-gnu.tar.gz')).toMatchObject({
      os: 'linux',
      nature: 'serveur',
    });
    expect(decrireFichier('Loggy_aarch64.app.tar.gz')).toBeNull();
  });

  it('reconnaît les fichiers de Galerisu 0.3.0', () => {
    expect(decrireFichier('PixManager-0.3.0-setup.exe')).toMatchObject({
      os: 'windows',
      nature: 'installateur',
    });
    // Version portable sans système dans le nom : Windows.
    expect(decrireFichier('PixManager-0.3.0-portable.zip')).toMatchObject({
      os: 'windows',
      nature: 'portable',
    });
  });

  it('reconnaît le nœud de synchronisation de Kagiryu', () => {
    expect(decrireFichier('kagiryu-node_0.8.0_linux_x86_64.tar.gz')).toEqual({
      os: 'linux',
      arch: 'x64',
      format: 'tar.gz',
      nature: 'noeud',
    });
    expect(decrireFichier('kagiryu-node_0.8.0-beta.1_linux_aarch64.tar.gz')).toMatchObject({
      os: 'linux',
      arch: 'arm64',
      nature: 'noeud',
    });
    // « node » passe avant « server » dans le nom.
    expect(decrireFichier('kagiryu-node-server_0.8.0_linux_x86_64.tar.gz')).toMatchObject({
      nature: 'noeud',
    });
    // Un mot qui contient « node » n'en fait pas un nœud.
    expect(decrireFichier('nodejs-tools-linux-x64.tar.gz')).toMatchObject({ nature: 'archive' });
  });

  it('range le nœud après les installateurs de son système', () => {
    const noms = [
      'kagiryu-node_0.8.0_linux_aarch64.tar.gz',
      'kagiryu-node_0.8.0_linux_x86_64.tar.gz',
      'kagiryu_0.8.0_amd64.deb',
      'Kagiryu_0.8.0_amd64.AppImage',
    ];
    const fichiers = noms.map((nom) => ({ nom, ...decrireFichier(nom) }));
    expect(fichiers.sort(comparerFichiers).map((f) => f.nom)).toEqual([
      'Kagiryu_0.8.0_amd64.AppImage',
      'kagiryu_0.8.0_amd64.deb',
      'kagiryu-node_0.8.0_linux_x86_64.tar.gz',
      'kagiryu-node_0.8.0_linux_aarch64.tar.gz',
    ]);
  });

  it('propose Apple Silicon avant Intel sur Mac, puis le serveur en dernier', () => {
    const noms = [
      'loggy-server-aarch64-apple-darwin.tar.gz',
      'Loggy_0.2.0_x64.dmg',
      'Loggy_0.2.0_aarch64.dmg',
    ];
    const fichiers = noms.map((nom) => ({ nom, ...decrireFichier(nom) }));
    expect(fichiers.sort(comparerFichiers).map((f) => f.nom)).toEqual([
      'Loggy_0.2.0_aarch64.dmg',
      'Loggy_0.2.0_x64.dmg',
      'loggy-server-aarch64-apple-darwin.tar.gz',
    ]);
  });
});
