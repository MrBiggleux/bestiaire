import { describe, expect, it } from 'vitest';
import { estPubliee, lirePublication, validerPublication } from './publication.mjs';

describe('publication.json', () => {
  it('se lit et ne contient que des booléens', async () => {
    const publication = await lirePublication();
    expect(Object.values(publication).every((v) => typeof v === 'boolean')).toBe(true);
  });

  it('refuse une valeur qui n’est pas un booléen', () => {
    expect(() => validerPublication({ applications: { gitsune: 'oui' } })).toThrow(/gitsune/);
    expect(() => validerPublication({})).toThrow(/applications/);
  });

  it('ne publie pas une application absente', () => {
    expect(estPubliee({ gitsune: true }, 'gitsune')).toBe(true);
    expect(estPubliee({ gitsune: true }, 'kodama')).toBe(false);
  });
});
