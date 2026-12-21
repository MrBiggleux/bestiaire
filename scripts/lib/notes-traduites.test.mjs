import { describe, expect, it } from 'vitest';
import {
  avecTraductions,
  notesDeLApplication,
  sansCommentaires,
  traductionsDuChangelog,
  validerNotesTraduites,
} from './notes-traduites.mjs';

const FRANCAIS = `# Changelog (français)

<!--
  Consignes de traduction.
  ## 9.9.9 dans un commentaire n'est pas une version.
-->

## 0.3.0

<!-- To translate: replace each commented item by its translation, in the same order. -->

### ✨ Features

<!-- * **debug:** argument sets -->

## 0.2.0

### ✨ Nouveautés

* **débogage** : jeux d’arguments ([#110](https://github.com/o/r/issues/110)) ([34278b2](https://github.com/o/r/commit/34278b2))
* configuration de solution mémorisée

### 🐛 Corrections

* **éditeur** : le curseur reste en place

## [0.1.0](https://github.com/o/r/compare/v0.0.1...v0.1.0) (2026-12-01)

### ✨ Nouveautés

* première version
`;

describe('réglage des notes traduites', () => {
  it('prend les valeurs par défaut', () => {
    const reglage = validerNotesTraduites(null);
    expect(notesDeLApplication(reglage, 'gitsune')).toEqual({
      langue: 'fr',
      fichiers: { en: 'src/help/changelog/en.md', sr: 'src/help/changelog/sr.md' },
    });
  });

  it('suit la langue et les fichiers propres à une application', () => {
    const reglage = validerNotesTraduites({
      applications: {
        baku: { langue: 'en' },
        loginu: { fichiers: 'docs/notes.{langue}.md' },
        inkoi: { fichiers: false },
      },
    });
    expect(notesDeLApplication(reglage, 'baku').fichiers).toEqual({
      fr: 'src/help/changelog/fr.md',
      sr: 'src/help/changelog/sr.md',
    });
    expect(notesDeLApplication(reglage, 'loginu').fichiers.en).toBe('docs/notes.en.md');
    expect(notesDeLApplication(reglage, 'inkoi').fichiers).toEqual({});
  });

  it('refuse une langue inconnue ou un modèle sans {langue}', () => {
    expect(() => validerNotesTraduites({ langueParDefaut: 'de' })).toThrow(/langue inconnue/);
    expect(() => validerNotesTraduites({ applications: { a: { langue: 'xx' } } })).toThrow(/a\)/);
    expect(() => validerNotesTraduites({ fichiers: 'notes.md' })).toThrow(/\{langue\}/);
  });
});

describe('traductionsDuChangelog', () => {
  const traductions = traductionsDuChangelog(FRANCAIS);

  it('lit chaque version traduite, nettoyée comme les releases', () => {
    expect(traductions.get('0.2.0')).toBe(
      '### ✨ Nouveautés\n\n* **débogage** : jeux d’arguments (#110)\n* configuration de solution mémorisée\n\n### 🐛 Corrections\n\n* **éditeur** : le curseur reste en place',
    );
    expect(traductions.get('0.1.0')).toBe('### ✨ Nouveautés\n\n* première version');
  });

  it('ignore les squelettes à traduire et les commentaires', () => {
    expect(traductions.has('0.3.0')).toBe(false);
    expect(traductions.has('9.9.9')).toBe(false);
  });

  it('accepte un texte vide et les fins de ligne Windows', () => {
    expect(traductionsDuChangelog('').size).toBe(0);
    expect(traductionsDuChangelog(FRANCAIS.replace(/\n/g, '\r\n')).get('0.1.0')).toBe(
      '### ✨ Nouveautés\n\n* première version',
    );
  });
});

describe('avecTraductions', () => {
  it('ajoute les traductions trouvées et retire les anciennes', () => {
    const historique = [
      { version: '0.3.0', date: '2027-01-10', prerelease: false, notes: 'x' },
      {
        version: '0.2.0',
        date: '2026-12-22',
        prerelease: false,
        notes: 'y',
        traductions: { sr: 'z' },
      },
    ];
    const resultat = avecTraductions(historique, {
      fr: traductionsDuChangelog(FRANCAIS),
      sr: new Map(),
    });
    expect(resultat[0]).toEqual(historique[0]);
    expect(resultat[1].traductions).toEqual({ fr: expect.stringContaining('jeux d’arguments') });
  });
});

describe('sansCommentaires', () => {
  it('retire les commentaires imbriqués et non fermés', () => {
    expect(sansCommentaires('a<!-- x -->b')).toBe('ab');
    expect(sansCommentaires('a<!<!-- -->-- x -->b')).toBe('ab');
    expect(sansCommentaires('a<!-- jamais fermé')).toBe('a');
    expect(sansCommentaires('a<!<!-- -->--b')).toBe('a');
  });
});
