import { execFileSync } from 'node:child_process';
import { mkdir, mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';

const script = path.join(path.dirname(fileURLToPath(import.meta.url)), 'manifeste.mjs');

describe('manifeste.mjs', () => {
  let dossier;
  beforeEach(async () => {
    dossier = await mkdtemp(path.join(tmpdir(), 'bestiaire-manifeste-'));
  });
  afterEach(async () => {
    await rm(dossier, { recursive: true, force: true });
  });

  async function deposer(relatif, contenu) {
    const chemin = path.join(dossier, relatif);
    await mkdir(path.dirname(chemin), { recursive: true });
    await writeFile(chemin, contenu);
  }

  async function produire() {
    execFileSync(process.execPath, [script, dossier], { stdio: 'pipe' });
    return JSON.parse(await readFile(path.join(dossier, 'manifeste.json'), 'utf8'));
  }

  it('liste chaque signature à côté de son installateur', async () => {
    await deposer('gitsune/0.3.0/Gitsune_0.3.0_x64-setup.exe', 'installateur');
    await deposer('gitsune/0.3.0/Gitsune_0.3.0_x64-setup.exe.sig', 'c2lnbmF0dXJl');
    await deposer('gitsune/0.3.0/Gitsune_0.3.0_aarch64.dmg', 'image');
    await deposer('gitsune/0.3.0/Gitsune.app.tar.gz.sig', 'orpheline');

    const { fichiers } = (await produire()).applications.gitsune.versions[0];
    expect(fichiers.map((f) => [f.nom, f.nature])).toEqual([
      ['Gitsune_0.3.0_x64-setup.exe', 'installateur'],
      ['Gitsune_0.3.0_x64-setup.exe.sig', 'signature'],
      ['Gitsune_0.3.0_aarch64.dmg', 'image-disque'],
    ]);
    expect(fichiers[1]).toMatchObject({
      chemin: 'gitsune/0.3.0/Gitsune_0.3.0_x64-setup.exe.sig',
      os: 'windows',
      arch: 'x64',
      format: 'sig',
      taille: 12,
    });
  });
});
