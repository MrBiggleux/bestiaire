import { describe, expect, it } from 'vitest';
import { analyserLigne, analyserMarkdown } from './markdown';

describe('analyserLigne', () => {
  it('reconnaît gras, code et liens', () => {
    expect(analyserLigne('**grille:** menu `Ctrl+K` et [doc](https://exemple)')).toEqual([
      { type: 'gras', texte: 'grille:' },
      { type: 'texte', texte: ' menu ' },
      { type: 'code', texte: 'Ctrl+K' },
      { type: 'texte', texte: ' et doc' },
    ]);
  });
});

describe('analyserMarkdown', () => {
  it('lit les notes de release-please', () => {
    const blocs = analyserMarkdown(
      [
        '### ✨ Nouveautés',
        '',
        '* accueil au démarrage',
        '* **ssh:** clé par compte',
        '',
        'Merci !',
      ].join('\n'),
    );
    expect(blocs.map((b) => b.type)).toEqual(['titre', 'liste', 'paragraphe']);
    expect(blocs[0]).toMatchObject({ niveau: 3 });
    const liste = blocs[1] as Extract<(typeof blocs)[number], { type: 'liste' }>;
    expect(liste.elements).toHaveLength(2);
    expect(liste.elements[1].texte[0]).toEqual({ type: 'gras', texte: 'ssh:' });
  });

  it('imbrique les sous-listes et rattache les lignes de suite', () => {
    const blocs = analyserMarkdown(
      ['- parent', '  - enfant', '    suite de l’enfant', '- second', '1. numéro'].join('\n'),
    );
    const liste = blocs[0] as Extract<(typeof blocs)[number], { type: 'liste' }>;
    expect(liste.elements.map((e) => e.texte.map((m) => m.texte).join(''))).toEqual([
      'parent',
      'second',
      'numéro',
    ]);
    expect(liste.elements[0].enfants[0].texte.map((m) => m.texte).join('')).toBe(
      'enfant suite de l’enfant',
    );
  });

  it('réunit un paragraphe sur plusieurs lignes', () => {
    expect(analyserMarkdown('une\ndeux\n\ntrois')).toEqual([
      { type: 'paragraphe', texte: [{ type: 'texte', texte: 'une deux' }] },
      { type: 'paragraphe', texte: [{ type: 'texte', texte: 'trois' }] },
    ]);
  });
});
