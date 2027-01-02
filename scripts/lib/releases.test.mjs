import { describe, expect, it } from 'vitest';
import {
  PETIT_FICHIER,
  choisirReleases,
  defautDuFichierRecu,
  empreinteAnnoncee,
  estAJour,
  fichiersUtiles,
  completerHistorique,
  fraicheurDepuisReleases,
  historiqueDepuisReleases,
  nettoyerNotes,
  versionDepuisTag,
} from './releases.mjs';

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
  it('garde les installateurs et leurs signatures', () => {
    const r = {
      assets: [
        asset('Gitsune_0.3.0_x64-setup.exe'),
        asset('Gitsune_0.3.0_x64-setup.exe.sig'),
        asset('Gitsune.app.tar.gz'),
        asset('Gitsune.app.tar.gz.sig'),
        asset('latest.json'),
        asset('Gitsune_0.3.0_aarch64.dmg'),
        asset('Gitsune_0.3.0_x64_fr-FR.msi.sig'),
      ],
    };
    expect(fichiersUtiles(r).map((a) => a.name)).toEqual([
      'Gitsune_0.3.0_x64-setup.exe',
      'Gitsune_0.3.0_x64-setup.exe.sig',
      'Gitsune_0.3.0_aarch64.dmg',
    ]);
  });
});

describe('fichiersUtiles, avec les mises à jour', () => {
  it('ajoute les archives .app et les signatures des fichiers gardés', () => {
    const r = {
      assets: [
        asset('Kagiryu_0.2.0_x64-setup.exe'),
        asset('Kagiryu_0.2.0_x64-setup.exe.sig'),
        asset('Kagiryu_0.2.0_universal.app.tar.gz'),
        asset('Kagiryu_0.2.0_universal.app.tar.gz.sig'),
        asset('freshness.json'),
        asset('freshness.json.sig'),
        asset('latest.json'),
        asset('SHA256SUMS'),
      ],
    };
    expect(fichiersUtiles(r, { miseAJour: true }).map((a) => a.name)).toEqual([
      'Kagiryu_0.2.0_x64-setup.exe',
      'Kagiryu_0.2.0_x64-setup.exe.sig',
      'Kagiryu_0.2.0_universal.app.tar.gz',
      'Kagiryu_0.2.0_universal.app.tar.gz.sig',
    ]);
  });
});

describe('fraicheurDepuisReleases', () => {
  const fraiche = (tag_name, noms, options = {}) =>
    release(tag_name, { assets: [asset('App_x64-setup.exe'), ...noms.map(asset)], ...options });

  it('prend la release la plus récente qui a freshness.json, sans brouillon', () => {
    const resultat = fraicheurDepuisReleases([
      fraiche('v0.3.0', ['freshness.json', 'freshness.json.sig'], { draft: true }),
      fraiche('v0.2.0', ['freshness.json', 'freshness.json.sig']),
      fraiche('v0.2.1-beta.1', ['freshness.json']),
      fraiche('v0.2.2', []),
      fraiche('v0.1.0', ['freshness.json', 'freshness.json.sig']),
    ]);
    expect(resultat?.version).toBe('0.2.1-beta.1');
    expect(resultat?.assets.map((a) => a.name)).toEqual(['freshness.json']);
  });

  it('null si aucune release n’en a', () => {
    expect(fraicheurDepuisReleases([release('v0.2.0')])).toBeNull();
  });
});

describe('empreinteAnnoncee', () => {
  it('lit l’empreinte SHA-256 d’un fichier de release', () => {
    expect(empreinteAnnoncee({ digest: `sha256:${'AB'.repeat(32)}` })).toBe('ab'.repeat(32));
  });

  it('ignore une empreinte absente ou d’une autre forme', () => {
    expect(empreinteAnnoncee({})).toBeNull();
    expect(empreinteAnnoncee({ digest: null })).toBeNull();
    expect(empreinteAnnoncee({ digest: `sha512:${'ab'.repeat(64)}` })).toBeNull();
    expect(empreinteAnnoncee({ digest: 'sha256:abc' })).toBeNull();
    expect(empreinteAnnoncee(undefined)).toBeNull();
  });
});

describe('estAJour', () => {
  const a = 'a'.repeat(64);
  const b = 'b'.repeat(64);
  const signature = { name: 'App_1.0.0_x64-setup.exe.sig', size: 420, digest: `sha256:${a}` };
  const ancien = {
    name: 'App_1.0.0_x64-setup.exe',
    size: 40 * PETIT_FICHIER,
    updated_at: '2026-10-20T10:00:00Z',
  };
  const telecharge = Date.parse('2026-10-21T08:00:00Z');

  it('reprend un fichier absent ou d’une autre taille', () => {
    expect(estAJour(signature, null)).toBe(false);
    expect(estAJour(signature, { taille: 419, modifie: telecharge, sha256: a })).toBe(false);
  });

  it('ne garde un fichier que si son empreinte est celle de la release', () => {
    expect(estAJour(signature, { taille: 420, modifie: telecharge, sha256: a })).toBe(true);
    // Signature refaite : même longueur, autre contenu.
    expect(estAJour(signature, { taille: 420, modifie: telecharge, sha256: b })).toBe(false);
    // Empreinte locale inconnue : on ne suppose rien.
    expect(estAJour(signature, { taille: 420, modifie: telecharge })).toBe(false);
  });

  it('sans empreinte, reprend toujours un petit fichier', () => {
    const sans = { name: signature.name, size: 420, updated_at: '2026-10-20T10:00:00Z' };
    expect(estAJour(sans, { taille: 420, modifie: telecharge })).toBe(false);
  });

  it('sans empreinte, garde un gros fichier que la release n’a pas remplacé depuis', () => {
    expect(estAJour(ancien, { taille: ancien.size, modifie: telecharge })).toBe(true);
    // Fichier de la release remplacé après le téléchargement : même taille, mais à reprendre.
    const remplace = { ...ancien, updated_at: '2026-10-22T09:00:00Z' };
    expect(estAJour(remplace, { taille: ancien.size, modifie: telecharge })).toBe(false);
    // Date inconnue : à reprendre.
    const sansDate = { ...ancien, updated_at: undefined };
    expect(estAJour(sansDate, { taille: ancien.size, modifie: telecharge })).toBe(false);
  });
});

describe('defautDuFichierRecu', () => {
  const a = 'a'.repeat(64);
  const b = 'b'.repeat(64);
  const fichier = { name: 'App_1.0.0_x64-setup.exe', size: 10, digest: `sha256:${a}` };

  it('accepte le fichier de la release', () => {
    expect(defautDuFichierRecu(fichier, { taille: 10, sha256: a })).toBeNull();
    // Release ancienne, sans empreinte : la taille seule.
    expect(defautDuFichierRecu({ name: 'x.exe', size: 10 }, { taille: 10, sha256: b })).toBeNull();
  });

  it('refuse un fichier tronqué', () => {
    expect(defautDuFichierRecu(fichier, { taille: 7, sha256: a })).toBe(
      'App_1.0.0_x64-setup.exe : 7 octets reçus sur 10',
    );
  });

  it('refuse un fichier dont l’empreinte n’est pas celle de la release', () => {
    const defaut = defautDuFichierRecu(fichier, { taille: 10, sha256: b });
    expect(defaut).toContain('App_1.0.0_x64-setup.exe : empreinte SHA-256 inattendue');
    expect(defaut).toContain(a);
    expect(defaut).toContain(b);
  });
});

describe('choisirReleases', () => {
  it('ignore brouillons, tags sans version et releases sans installateur', () => {
    const choisies = choisirReleases(
      [
        release('v0.4.0', { draft: true }),
        release('nightly'),
        release('v0.3.1', { assets: [asset('latest.json'), asset('App_0.3.1_x64-setup.exe.sig')] }),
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

  it('ne prend pas pour finale une release marquée « pre-release » sur GitHub', () => {
    // `v1.3.0` a un numéro de version finale, mais GitHub la dit préversion.
    const choisies = choisirReleases(
      [release('v1.3.0', { prerelease: true }), release('v1.2.0'), release('v1.1.0')],
      1,
    );
    expect(choisies.map((r) => r.version)).toEqual(['1.2.0']);
    // Avec de la place, elle est gardée à côté de la dernière version finale.
    const deux = choisirReleases(
      [release('v1.3.0', { prerelease: true }), release('v1.2.0'), release('v1.1.0')],
      2,
    );
    expect(deux.map((r) => r.version)).toEqual(['1.3.0', '1.2.0']);
  });

  it('ne garde qu’une release par version (la première, la plus récente)', () => {
    const a = release('v0.2.0');
    const choisies = choisirReleases([a, release('loggy-v0.2.0')], 3);
    expect(choisies).toHaveLength(1);
    expect(choisies[0].release).toBe(a);
  });
});

describe('nettoyerNotes', () => {
  it('nettoie les notes de release-please (Loginu)', () => {
    const corps = [
      '## [0.2.0](https://github.com/MrBiggleux/loggy/compare/v0.1.0...v0.2.0) (2026-10-20)',
      '',
      '',
      '### ✨ Nouveautés',
      '',
      '* accueil au démarrage ([5f40059](https://github.com/MrBiggleux/loggy/commit/5f400599df))',
      '* chronologie ([#22](https://github.com/MrBiggleux/loggy/issues/22)) ([61d4a4a](https://github.com/x/commit/61d4a4a))',
      '* **grille:** menu contextuel',
    ].join('\n');
    expect(nettoyerNotes(corps, '0.2.0')).toBe(
      [
        '### ✨ Nouveautés',
        '',
        '* accueil au démarrage',
        '* chronologie (#22)',
        '* **grille:** menu contextuel',
      ].join('\n'),
    );
  });

  it('nettoie les notes de Galerisu (tableau, installation, jalon)', () => {
    const corps = [
      '**PixManager 0.3.0** — Windows 10/11 (64 bits)',
      '',
      '| Distribution | Fichier |',
      '| --- | --- |',
      '| Standard (installeur) | `PixManager-0.3.0-setup.exe` |',
      '',
      '<details><summary>Installer ou mettre à jour</summary>',
      '',
      '**Standard** — lancer l’installeur.',
      '',
      '</details>',
      '',
      '## Contenu de la version',
      '',
      '### 🐛 Corrections',
      '',
      '- FIX-01 — Sélection et actions groupées (#6)',
      '',
      'Jalon : https://github.com/MrBiggleux/photo-manager/milestone/3',
      '',
      '<!-- Release notes generated using configuration in .github/release.yml at v0.3.0 -->',
      '',
      '**Full Changelog**: https://github.com/MrBiggleux/photo-manager/compare/v0.2.0...v0.3.0',
    ].join('\r\n');
    expect(nettoyerNotes(corps, '0.3.0')).toBe(
      ['### 🐛 Corrections', '', '- FIX-01 — Sélection et actions groupées (#6)'].join('\n'),
    );
  });

  it('rend une chaîne vide quand il ne reste rien', () => {
    expect(
      nettoyerNotes('**Full Changelog**: https://github.com/a/b/compare/v0.1.0...v0.2.0', '0.2.0'),
    ).toBe('');
    expect(nettoyerNotes(null, '1.0.0')).toBe('');
  });

  it('garde un titre qui a son propre contenu', () => {
    expect(nettoyerNotes('## Nouveautés\n\n- une\n\n## Corrections\n\n- deux', '1.0.0')).toBe(
      '## Nouveautés\n\n- une\n\n## Corrections\n\n- deux',
    );
  });
});

describe('historiqueDepuisReleases', () => {
  it('garde toutes les releases publiées, même sans installateur', () => {
    const historique = historiqueDepuisReleases([
      { tag_name: 'v0.2.0', published_at: '2026-10-20T22:28:18Z', body: '- deux', assets: [] },
      { tag_name: 'v0.3.0', draft: true, body: 'brouillon' },
      { tag_name: 'v1.0.0-beta.1', published_at: '2026-11-02T08:00:00Z', body: '- bêta' },
      { tag_name: 'loggy-v0.1.0', published_at: '2026-10-19T12:27:21Z', body: '- une' },
    ]);
    expect(historique).toEqual([
      { version: '1.0.0-beta.1', date: '2026-11-02', prerelease: true, notes: '- bêta' },
      { version: '0.2.0', date: '2026-10-20', prerelease: false, notes: '- deux' },
      { version: '0.1.0', date: '2026-10-19', prerelease: false, notes: '- une' },
    ]);
  });

  it('date une release republiée du commit de son tag', () => {
    const [release] = historiqueDepuisReleases([
      {
        tag_name: 'v0.1.0',
        created_at: '2026-10-30T10:12:48Z',
        published_at: '2026-12-18T12:02:08Z',
        body: '- une',
      },
    ]);
    expect(release.date).toBe('2026-10-30');
  });
});

describe('completerHistorique', () => {
  it('garde le principal et ajoute les versions absentes, triées', () => {
    const releases = [
      { version: '0.3.0', date: '2026-10-24', prerelease: false, notes: 'release' },
      { version: '0.2.0', date: '2026-10-20', prerelease: false, notes: 'ancienne' },
    ];
    const locales = [
      { version: '0.3.0', date: '2026-10-23', prerelease: false, notes: 'locale' },
      { version: '0.4.0-beta.1', date: '2026-10-27', prerelease: true, notes: 'préversion' },
      { version: '0.2.1', date: '2026-10-21', prerelease: false, notes: 'correctif' },
    ];
    expect(completerHistorique(releases, locales).map((h) => [h.version, h.notes])).toEqual([
      ['0.4.0-beta.1', 'préversion'],
      ['0.3.0', 'release'],
      ['0.2.1', 'correctif'],
      ['0.2.0', 'ancienne'],
    ]);
    expect(completerHistorique(null, locales.slice(1, 2))).toHaveLength(1);
    expect(completerHistorique([], undefined)).toEqual([]);
  });
});
