import { mkdtemp, mkdir, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { afterAll, describe, expect, it } from 'vitest';
import {
  cheminsSurs,
  dossiersVides,
  ecrireEtat,
  estAGarder,
  estCheminSur,
  estInstallateur,
  etatApres,
  inventaire,
  lireEtat,
  listerFichiers,
  planifier,
} from './deploiement.mjs';

describe('planifier', () => {
  it('envoie tout quand l’état distant est inconnu, les pages en dernier', () => {
    const local = { 'index.html': 'a', 'assets/index-1.js': 'b', 'apps/kodama.svg': 'c' };
    expect(planifier(local, null)).toEqual({
      envois: ['apps/kodama.svg', 'assets/index-1.js', 'index.html'],
      suppressions: [],
      gardes: [],
    });
  });

  it('n’envoie que le nouveau et le modifié, et supprime ce qui a disparu', () => {
    const distant = { 'index.html': 'a', 'assets/index-1.js': 'b', 'gitsune/0.2.0/setup.exe': 'x' };
    const local = { 'index.html': 'a2', 'assets/index-2.js': 'c', 'gitsune/0.3.0/setup.exe': 'y' };
    expect(planifier(local, distant)).toEqual({
      envois: ['assets/index-2.js', 'gitsune/0.3.0/setup.exe', 'index.html'],
      suppressions: ['assets/index-1.js', 'gitsune/0.2.0/setup.exe'],
      gardes: [],
    });
  });

  it('ne fait rien quand rien n’a changé', () => {
    const fichiers = { 'index.html': 'a', 'assets/index-1.js': 'b' };
    expect(planifier(fichiers, { ...fichiers })).toEqual({
      envois: [],
      suppressions: [],
      gardes: [],
    });
  });

  it('garde les installateurs disparus, sauf avec `elaguer`', () => {
    const installateur = 'telechargements/gitsune/0.2.0/Gitsune_0.2.0_x64-setup.exe';
    const distant = {
      'index.html': 'a',
      [installateur]: 'x',
      'telechargements/gitsune/0.2.0/notes.md': 'n',
      'telechargements/manifeste.json': 'm',
    };
    const local = { 'index.html': 'a', 'telechargements/manifeste.json': 'm2' };
    expect(planifier(local, distant)).toEqual({
      envois: ['telechargements/manifeste.json'],
      suppressions: ['telechargements/gitsune/0.2.0/notes.md'],
      gardes: [installateur],
    });
    expect(planifier(local, distant, { elaguer: true })).toMatchObject({
      suppressions: [installateur, 'telechargements/gitsune/0.2.0/notes.md'],
      gardes: [],
    });
    // Gardés, ils restent dans l'état : un prochain `elaguer` pourra les supprimer.
    expect(etatApres(local, distant, [installateur])).toEqual({ ...local, [installateur]: 'x' });
  });
});

describe('estInstallateur', () => {
  it('ne reconnaît que les installateurs d’une version', () => {
    expect(estInstallateur('telechargements/gitsune/0.3.0/Gitsune_0.3.0_aarch64.dmg')).toBe(true);
    expect(estInstallateur('telechargements/galerisu/0.4.0/windows/Galerisu-portable.zip')).toBe(
      true,
    );
    expect(estInstallateur('telechargements/gitsune/0.3.0/notes.md')).toBe(false);
    expect(estInstallateur('telechargements/gitsune/historique.json')).toBe(false);
    expect(estInstallateur('assets/Gitsune_0.3.0_x64-setup.exe')).toBe(false);
  });
});

describe('estAGarder', () => {
  it('garde en ligne installateurs et fichiers de mise à jour, sans --elaguer', () => {
    const distant = {
      'index.html': 'a',
      'telechargements/kagiryu/updates/stable.json': 'b',
      'telechargements/kagiryu/freshness.json': 'c',
      'telechargements/kagiryu/freshness.json.sig': 'd',
      'telechargements/kagiryu/0.2.0/Kagiryu_0.2.0_x64-setup.exe': 'e',
      'telechargements/kagiryu/0.2.0/Kagiryu_0.2.0_x64-setup.exe.sig': 'f',
      'telechargements/kagiryu/0.2.0/Kagiryu_0.2.0_universal.app.tar.gz': 'g',
      'telechargements/kagiryu/0.2.0/notes.md': 'h',
    };
    const local = { 'index.html': 'a' };
    const { suppressions, gardes } = planifier(local, distant);
    expect(suppressions).toEqual(['telechargements/kagiryu/0.2.0/notes.md']);
    expect(gardes).toHaveLength(6);
    expect(gardes.every(estAGarder)).toBe(true);
    expect(planifier(local, distant, { elaguer: true }).suppressions).toHaveLength(7);
  });
});

describe('dossiersVides', () => {
  it('retire les dossiers vidés, les plus profonds d’abord, jamais ceux encore occupés', () => {
    const local = { 'telechargements/gitsune/0.3.0/setup.exe': 'y' };
    const suppressions = [
      'telechargements/gitsune/0.2.0/setup.exe',
      'telechargements/galerisu/0.1.0/notes.md',
    ];
    expect(dossiersVides(suppressions, local)).toEqual([
      'telechargements/galerisu/0.1.0',
      'telechargements/gitsune/0.2.0',
      'telechargements/galerisu',
    ]);
  });
});

describe('état du déploiement', () => {
  it('se relit tel qu’il a été écrit', () => {
    const fichiers = { 'index.html': 'a' };
    expect(lireEtat(ecrireEtat(fichiers))).toEqual(fichiers);
  });

  it('ignore un état illisible ou d’une autre version', () => {
    expect(lireEtat('pas du JSON')).toBeNull();
    expect(lireEtat('{"version":2,"fichiers":{}}')).toBeNull();
  });
});

describe('inventaire', () => {
  const dossiers = [];
  afterAll(() => Promise.all(dossiers.map((d) => rm(d, { recursive: true, force: true }))));

  it('liste les fichiers avec des chemins en `/` et leur empreinte SHA-256', async () => {
    const dossier = await mkdtemp(path.join(tmpdir(), 'bestiaire-'));
    dossiers.push(dossier);
    await mkdir(path.join(dossier, 'assets'));
    await writeFile(path.join(dossier, 'index.html'), '');
    await writeFile(path.join(dossier, 'assets', 'a.js'), 'abc');
    expect(await listerFichiers(dossier)).toEqual(['assets/a.js', 'index.html']);
    expect(await inventaire(dossier)).toEqual({
      'assets/a.js': 'ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad',
      'index.html': 'e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855',
    });
  });
});

describe('chemins du fichier d’état', () => {
  const douteux = [
    '/etc/passwd',
    '../autre-site/index.html',
    'assets/../../.htaccess',
    'telechargements/..',
    'C:/Windows/system.ini',
    'assets\\index.js',
    '..\\..\\secret',
    'assets/index\n.js',
    'assets/\u0000index.js',
    'assets/index\u007f.js',
    'assets//index.js',
    './index.html',
    'assets/./index.js',
    'assets/',
    '',
  ];

  it('accepte les chemins que produit l’inventaire', () => {
    for (const nom of [
      'index.html',
      'assets/index-abc.js',
      '.deploiement-bestiaire.json',
      'telechargements/gitsune/0.3.0/Gitsune_0.3.0_x64-setup.exe',
      'telechargements/kagiryu/updates/stable.json',
      'captures/écran d’accueil.webp',
      'a..b/c...d',
    ])
      expect(estCheminSur(nom), nom).toBe(true);
  });

  it('refuse un chemin absolu, un segment « .. », une barre inverse, un caractère de contrôle', () => {
    for (const nom of douteux) expect(estCheminSur(nom), JSON.stringify(nom)).toBe(false);
    expect(estCheminSur(undefined)).toBe(false);
    expect(estCheminSur(42)).toBe(false);
  });

  it('sépare un inventaire en chemins sûrs et noms refusés', () => {
    expect(cheminsSurs({ 'index.html': 'a', '../x': 'b', '/y': 'c' })).toEqual({
      surs: { 'index.html': 'a' },
      refuses: ['../x', '/y'],
    });
    expect(cheminsSurs(null)).toEqual({ surs: {}, refuses: [] });
  });

  it('ignore et signale les entrées douteuses d’un état lu sur le serveur', () => {
    const fichiers = { 'index.html': 'a', 'assets/index-1.js': 'b', 'objet.js': { sha: 'x' } };
    for (const nom of douteux) fichiers[nom] = 'x';
    const signales = [];
    const etat = lireEtat(JSON.stringify({ version: 1, fichiers }), (nom) => signales.push(nom));
    expect(etat).toEqual({ 'index.html': 'a', 'assets/index-1.js': 'b' });
    expect(signales.sort()).toEqual([...douteux, 'objet.js'].sort());
  });

  it('ne supprime ni ne garde jamais un chemin douteux', () => {
    const distant = {
      'index.html': 'a',
      'ancien.js': 'b',
      '../autre-site/index.html': 'x',
      '/etc/passwd': 'x',
      'telechargements/gitsune/../../../0.1.0/Gitsune_0.1.0_x64-setup.exe': 'x',
    };
    const plan = planifier({ 'index.html': 'a' }, distant);
    expect(plan).toEqual({ envois: [], suppressions: ['ancien.js'], gardes: [] });
    expect(dossiersVides(plan.suppressions, { 'index.html': 'a' })).toEqual([]);
  });
});
