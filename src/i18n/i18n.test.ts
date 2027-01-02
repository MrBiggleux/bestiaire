import { describe, expect, it } from 'vitest';
import { APPLICATIONS } from '../data/applications';
import { langueDuNavigateur } from './langues';
import { LANGUES, chargerTextes, traduire } from './index';

// Chaque langue avec ses textes, chargés comme le fait le site (un lot par langue).
const TEXTES = await Promise.all(
  LANGUES.map(async (langue) => ({ ...langue, ...(await chargerTextes(langue.code)) })),
);
const messagesDe = (code: string) => TEXTES.find((langue) => langue.code === code)!.messages;

describe('lots de textes', () => {
  it('existent pour chaque langue du site, et ne sont chargés qu’une fois', async () => {
    expect(TEXTES.map((langue) => langue.code)).toEqual(['fr', 'en', 'sr']);
    for (const langue of LANGUES) {
      expect(chargerTextes(langue.code)).toBe(chargerTextes(langue.code));
      expect(await chargerTextes(langue.code)).toBe(await chargerTextes(langue.code));
    }
  });
});

describe('textes des applications', () => {
  for (const langue of TEXTES) {
    it(`sont complets en ${langue.nom}`, () => {
      for (const app of APPLICATIONS) {
        const textes = langue.applications[app.id];
        expect(textes.points, `${langue.code}/${app.id}`).toHaveLength(app.icones.length);
        expect(textes.legendes, `${langue.code}/${app.id}`).toHaveLength(app.captures.length);
        expect(textes.fonctions, `${langue.code}/${app.id}`).toHaveLength(app.fonctions.length);
        // Une capture de fonction a toujours sa légende (texte alternatif).
        app.fonctions.forEach((fonction, i) => {
          if (fonction.capture) expect(textes.fonctions[i].legende.trim()).not.toBe('');
        });
        const tous = [
          textes.traduction,
          textes.embleme,
          textes.categorie,
          textes.accroche,
          textes.description,
          ...textes.points.flatMap((p) => [p.titre, p.texte]),
          ...textes.legendes,
          ...textes.presentation,
          ...textes.fonctions.flatMap((f) => [f.titre, f.texte, ...f.puces]),
        ];
        expect(
          tous.every((texte) => texte.trim().length > 0),
          `${langue.code}/${app.id}`,
        ).toBe(true);
      }
    });
  }
});

describe('messages', () => {
  it('ont les mêmes variables dans chaque langue', () => {
    const variables = (texte: string) => (texte.match(/\{\w+\}/g) ?? []).sort().join(',');
    const [reference, ...autres] = TEXTES;
    for (const [zone, messages] of Object.entries(reference.messages))
      for (const [nom, texte] of Object.entries(messages as Record<string, string>))
        for (const langue of autres) {
          const traduit = (langue.messages as Record<string, Record<string, string>>)[zone][nom];
          expect(variables(traduit), `${langue.code} ${zone}.${nom}`).toBe(variables(texte));
        }
  });

  it('ne comptent jamais les applications (le catalogue change)', () => {
    const nombre =
      /\b(\d+|deux|trois|quatre|cinq|six|sept|huit|neuf|dix|two|three|four|five|six|seven|eight|nine|ten|dve|tri|četiri|pet|šest|sedam|osam|devet|deset)\s+(applications?|apps?|aplikacij\w*|dépôts|repositories|repozitorij\w*)\b/i;
    for (const langue of TEXTES)
      for (const [zone, messages] of Object.entries(langue.messages))
        for (const [nom, texte] of Object.entries(messages as Record<string, string>))
          expect(texte, `${langue.code} ${zone}.${nom}`).not.toMatch(nombre);
  });

  it('remplacent les variables', () => {
    expect(traduire(messagesDe('fr'), 'telechargement.pour', { systeme: 'Linux' })).toBe(
      'Télécharger pour Linux',
    );
    expect(traduire(messagesDe('en'), 'telechargement.pour', { systeme: 'Linux' })).toBe(
      'Download for Linux',
    );
    expect(traduire(messagesDe('sr'), 'telechargement.pour', { systeme: 'Linux' })).toBe(
      'Preuzmi za Linux',
    );
  });

  it('laissent telle quelle une variable sans valeur', () => {
    expect(traduire(messagesDe('fr'), 'telechargement.pour')).toBe('Télécharger pour {systeme}');
    expect(traduire(messagesDe('fr'), 'telechargement.pour', { autre: 1 })).toBe(
      'Télécharger pour {systeme}',
    );
  });
});

describe('langueDuNavigateur', () => {
  it('prend la première langue disponible', () => {
    expect(langueDuNavigateur(['de-DE', 'fr-CA', 'en'])).toBe('fr');
    expect(langueDuNavigateur(['sr-Latn-RS'])).toBe('sr');
    expect(langueDuNavigateur(['sh'])).toBe('sr');
    expect(langueDuNavigateur(['en-US'])).toBe('en');
  });

  it('se rabat sur l’anglais', () => {
    expect(langueDuNavigateur(['de-DE', 'ja'])).toBe('en');
    expect(langueDuNavigateur([])).toBe('en');
  });
});
