import { describe, expect, it } from 'vitest';
import {
  TENTATIVES,
  attenteDemandee,
  delaiDeReprise,
  estActivee,
  estPassagere,
  lectureEchouee,
} from './reprises.mjs';

const entetes = (valeurs) => new Headers(valeurs);

describe('estPassagere', () => {
  it('reprend les limites de débit et les pannes du service', () => {
    for (const statut of [403, 429, 500, 502, 503, 504]) expect(estPassagere(statut)).toBe(true);
  });

  it('ne reprend pas ce qui ne changera pas', () => {
    for (const statut of [200, 302, 400, 401, 404, 422]) expect(estPassagere(statut)).toBe(false);
  });
});

describe('attenteDemandee', () => {
  it('lit retry-after en secondes ou en date', () => {
    expect(attenteDemandee(entetes({ 'retry-after': '30' }))).toBe(30_000);
    const maintenant = Date.parse('2026-11-02T10:00:00Z');
    expect(
      attenteDemandee(entetes({ 'retry-after': 'Mon, 02 Nov 2026 10:00:20 GMT' }), maintenant),
    ).toBe(20_000);
    // Une date passée : tout de suite, jamais une attente négative.
    expect(
      attenteDemandee(entetes({ 'retry-after': 'Mon, 02 Nov 2026 09:00:00 GMT' }), maintenant),
    ).toBe(0);
  });

  it('attend la remise à zéro d’une limite épuisée', () => {
    const maintenant = 1_800_000_000_000;
    const remise = String(maintenant / 1000 + 45);
    expect(
      attenteDemandee(
        entetes({ 'x-ratelimit-remaining': '0', 'x-ratelimit-reset': remise }),
        maintenant,
      ),
    ).toBe(45_000);
    // Limite pas épuisée : l'heure de remise à zéro ne dit rien de cette erreur.
    expect(
      attenteDemandee(
        entetes({ 'x-ratelimit-remaining': '12', 'x-ratelimit-reset': remise }),
        maintenant,
      ),
    ).toBeNull();
  });

  it('ne demande rien sans en-tête, ou avec un en-tête illisible', () => {
    expect(attenteDemandee(entetes({}))).toBeNull();
    expect(attenteDemandee(entetes({ 'retry-after': 'bientôt' }))).toBeNull();
    expect(attenteDemandee(undefined)).toBeNull();
  });
});

describe('delaiDeReprise', () => {
  it('double l’attente à chaque essai, puis renonce', () => {
    const delais = [];
    for (let tentative = 1; tentative <= TENTATIVES; tentative++)
      delais.push(delaiDeReprise({ statut: 503 }, tentative));
    expect(delais).toEqual([2000, 4000, 8000, null]);
  });

  it('reprend une erreur de réseau, pas une erreur définitive', () => {
    expect(delaiDeReprise({ statut: undefined }, 1)).toBe(2000);
    expect(delaiDeReprise({ statut: 404 }, 1)).toBeNull();
    expect(delaiDeReprise({ statut: 401 }, 1)).toBeNull();
  });

  it('respecte l’attente demandée par le serveur', () => {
    expect(delaiDeReprise({ statut: 429, attente: 30_000 }, 1)).toBe(30_000);
    // Jamais plus tôt que le recul habituel.
    expect(delaiDeReprise({ statut: 403, attente: 0 }, 2)).toBe(4000);
  });

  it('renonce quand l’attente demandée est trop longue', () => {
    expect(delaiDeReprise({ statut: 403, attente: 3_600_000 }, 1)).toBeNull();
  });
});

describe('lectureEchouee', () => {
  it('échoue en intégration continue dès qu’un dépôt est illisible', () => {
    expect(lectureEchouee({ aLire: 5, illisibles: 1, ci: true })).toBe(true);
    expect(lectureEchouee({ aLire: 5, illisibles: 0, ci: true })).toBe(false);
  });

  it('reste tolérante en local, sauf si aucun dépôt n’a pu être lu', () => {
    expect(lectureEchouee({ aLire: 5, illisibles: 1, ci: false })).toBe(false);
    expect(lectureEchouee({ aLire: 5, illisibles: 5, ci: false })).toBe(true);
    expect(lectureEchouee({ aLire: 0, illisibles: 0, ci: false })).toBe(false);
  });
});

describe('estActivee', () => {
  it('lit une variable d’environnement comme un booléen', () => {
    expect(estActivee('true')).toBe(true);
    expect(estActivee('1')).toBe(true);
    expect(estActivee(undefined)).toBe(false);
    expect(estActivee('')).toBe(false);
    expect(estActivee('false')).toBe(false);
    expect(estActivee('0')).toBe(false);
  });
});
