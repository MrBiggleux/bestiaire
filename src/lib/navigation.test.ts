import { describe, expect, it } from 'vitest';
import { lienVers, lireRoute } from './navigation';

describe('lireRoute', () => {
  it('lit les ancres du site', () => {
    expect(lireRoute('')).toEqual({ page: 'accueil' });
    expect(lireRoute('#/')).toEqual({ page: 'accueil' });
    expect(lireRoute('#/gitsune')).toEqual({ page: 'application', id: 'gitsune' });
    expect(lireRoute('#/telechargements')).toEqual({ page: 'telechargements', id: undefined });
    expect(lireRoute('#/telechargements/loginu')).toEqual({
      page: 'telechargements',
      id: 'loginu',
    });
    expect(lireRoute('#/gitsune/notes')).toEqual({ page: 'notes', id: 'gitsune' });
  });

  it('fait l’aller-retour avec lienVers', () => {
    for (const hash of [
      '#/',
      '#/datanuki',
      '#/telechargements',
      '#/telechargements/makeneko',
      '#/loginu/notes',
    ])
      expect(lienVers(lireRoute(hash))).toBe(hash);
  });
});
