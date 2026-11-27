import { describe, expect, it } from 'vitest';
import { APPLICATIONS } from '../data/applications';
import { langueDuNavigateur } from './langues';
import { LANGUES, traduire } from './index';

describe('textes des applications', () => {
  for (const langue of LANGUES) {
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
    const [reference, ...autres] = LANGUES;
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
    for (const langue of LANGUES)
      for (const [zone, messages] of Object.entries(langue.messages))
        for (const [nom, texte] of Object.entries(messages as Record<string, string>))
          expect(texte, `${langue.code} ${zone}.${nom}`).not.toMatch(nombre);
  });

  it('remplacent les variables', () => {
    expect(traduire('fr', 'telechargement.pour', { systeme: 'Linux' })).toBe(
      'Télécharger pour Linux',
    );
    expect(traduire('en', 'telechargement.pour', { systeme: 'Linux' })).toBe('Download for Linux');
    expect(traduire('sr', 'telechargement.pour', { systeme: 'Linux' })).toBe('Preuzmi za Linux');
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
