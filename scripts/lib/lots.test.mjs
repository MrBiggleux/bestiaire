import { readFileSync } from 'node:fs';
import vm from 'node:vm';
import { describe, expect, it } from 'vitest';
import { LANGUES, langueDuNavigateur } from '../../src/i18n/langues';
import { adressesDesLots, avecLots, scriptEnLigne } from './lots.mjs';

const PAGE = readFileSync(new URL('../../index.html', import.meta.url), 'utf8');
const CODES = LANGUES.map((langue) => langue.code);

describe('adressesDesLots', () => {
  it('retient le fichier de chaque langue, et rien d’autre', () => {
    const fichiers = {
      'assets/index-a.js': {
        type: 'chunk',
        fileName: 'assets/index-a.js',
        facadeModuleId: '/site/index.html',
      },
      'assets/fr-b.js': {
        type: 'chunk',
        fileName: 'assets/fr-b.js',
        facadeModuleId: '/site/src/i18n/lots/fr.ts',
      },
      'assets/sr-c.js': {
        type: 'chunk',
        fileName: 'assets/sr-c.js',
        facadeModuleId: 'C:\\site\\src\\i18n\\lots\\sr.ts',
      },
      'assets/commun-d.js': { type: 'chunk', fileName: 'assets/commun-d.js', facadeModuleId: null },
      'assets/index-e.css': { type: 'asset', fileName: 'assets/index-e.css' },
      'assets/fr-f.js': {
        type: 'chunk',
        fileName: 'assets/fr-f.js',
        facadeModuleId: '/site/src/i18n/locales/fr.ts',
      },
    };
    expect(adressesDesLots(fichiers)).toEqual({ fr: 'assets/fr-b.js', sr: 'assets/sr-c.js' });
  });
});

describe('avecLots', () => {
  const lots = { sr: 'assets/sr-c.js', fr: 'assets/fr-b.js', en: 'assets/en-a.js' };

  it('écrit les adresses à la place du repère', () => {
    const page = avecLots(PAGE, lots, { langues: CODES });
    expect(page).toContain(
      'var lots = {"en":"./assets/en-a.js","fr":"./assets/fr-b.js","sr":"./assets/sr-c.js"};',
    );
    expect(page).not.toContain('LOTS_DE_LANGUE');
    expect(page.length).toBeGreaterThan(PAGE.length);
  });

  it('suit le préfixe du site', () => {
    expect(avecLots(PAGE, lots, { base: '/bestiaire/' })).toContain('"/bestiaire/assets/fr-b.js"');
  });

  it('refuse une langue sans lot', () => {
    expect(() => avecLots(PAGE, { fr: 'assets/fr-b.js' }, { langues: CODES })).toThrow(/en, sr/);
  });

  it('refuse une page sans repère', () => {
    expect(() => avecLots('<html></html>', lots)).toThrow(/repère/);
  });

  it('ne laisse pas une adresse fermer la balise du script', () => {
    const page = avecLots(PAGE, { fr: 'assets/</script>.js' });
    expect(scriptEnLigne(page)).toContain('\\u003c/script>.js');
  });
});

/**
 * Le script d'index.html choisit la langue avant que le site soit chargé : il doit faire le même
 * choix que src/i18n (`lireLangue`, `langueDuNavigateur`), sinon le lot préchargé ne sert à rien.
 * On l'exécute ici tel quel, dans un faux navigateur.
 */
describe('script de préchargement d’index.html', () => {
  const lots = Object.fromEntries(CODES.map((code) => [code, `assets/${code}-x.js`]));
  const script = scriptEnLigne(avecLots(PAGE, lots, { langues: CODES }));

  function prechargee({ choisie = null, preferees = ['fr-FR'], stockage = true } = {}) {
    const liens = [];
    const contexte = {
      localStorage: {
        getItem: (cle) => {
          if (!stockage) throw new Error('stockage refusé');
          return cle === 'bestiaire-langue' ? choisie : null;
        },
      },
      navigator: { languages: preferees, language: preferees[0] },
      window: { matchMedia: () => ({ matches: false }) },
      document: {
        documentElement: { dataset: {} },
        createElement: () => ({}),
        head: { appendChild: (lien) => liens.push(lien) },
      },
    };
    vm.runInNewContext(script, contexte);
    return liens;
  }

  it('connaît toutes les langues du site', () => {
    for (const code of CODES) {
      const [lien] = prechargee({ choisie: code, preferees: ['de-DE'] });
      expect(lien).toMatchObject({ rel: 'modulepreload', href: `./assets/${code}-x.js` });
    }
  });

  it('choisit comme le site d’après les langues du navigateur', () => {
    const cas = [
      ['fr-CA'],
      ['en-US', 'fr'],
      ['sr-Latn-RS'],
      ['sh'],
      ['de-DE'],
      ['de', 'SR'],
      ['it', 'es', 'FR-be'],
      [],
    ];
    for (const preferees of cas) {
      const attendue = langueDuNavigateur(preferees);
      expect(prechargee({ preferees }).map((lien) => lien.href)).toEqual([
        `./assets/${attendue}-x.js`,
      ]);
    }
  });

  it('ignore un choix mémorisé inconnu, et un stockage indisponible', () => {
    expect(prechargee({ choisie: 'de', preferees: ['sr'] })[0].href).toBe('./assets/sr-x.js');
    expect(prechargee({ stockage: false, preferees: ['en-GB'] })[0].href).toBe('./assets/en-x.js');
  });

  it('ne précharge rien tant que les adresses ne sont pas écrites (npm run dev)', () => {
    const liens = [];
    vm.runInNewContext(scriptEnLigne(PAGE), {
      localStorage: { getItem: () => null },
      navigator: { languages: ['fr'] },
      window: { matchMedia: () => ({ matches: true }) },
      document: {
        documentElement: { dataset: {} },
        createElement: () => ({}),
        head: { appendChild: (lien) => liens.push(lien) },
      },
    });
    expect(liens).toEqual([]);
  });
});
