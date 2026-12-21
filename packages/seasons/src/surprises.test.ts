import { describe, expect, it } from 'vitest';
import { ACCESSORIES, ACCESSORY_TONES } from './accessories';
import { OCCASIONS } from './calendar';
import { KONAMI, konamiNext, LOGO_CLICKS, logoClick } from './surprises';

describe('surprises', () => {
  it('code Konami complet, même après une fausse route ou un ↑ de trop', () => {
    let progress = 0;
    for (const key of ['x', 'ArrowUp', 'ArrowUp', 'ArrowUp', ...KONAMI.slice(2)])
      progress = konamiNext(progress, key);
    expect(progress).toBe(KONAMI.length);
    // Majuscules acceptées, erreur : on repart de zéro.
    expect(konamiNext(8, 'B')).toBe(9);
    expect(konamiNext(5, 'Enter')).toBe(0);
    expect(konamiNext(5, 'ArrowUp')).toBe(1);
  });

  it('cinq clics rapprochés sur le logo basculent son accessoire', () => {
    let clicks: number[] = [];
    let toggle = false;
    for (let i = 0; i < LOGO_CLICKS; i++) ({ clicks, toggle } = logoClick(clicks, i * 300));
    expect(toggle).toBe(true);
    expect(clicks).toEqual([]);
    // Trop espacés : rien.
    clicks = [];
    for (let i = 0; i < LOGO_CLICKS; i++) ({ clicks, toggle } = logoClick(clicks, i * 900));
    expect(toggle).toBe(false);
  });
});

describe('accessoires du logo', () => {
  it('un accessoire par occasion, en chemins SVG fermés', () => {
    for (const occasion of OCCASIONS) {
      const parts = ACCESSORIES[occasion];
      expect(parts.length, occasion).toBeGreaterThan(0);
      for (const part of parts) {
        expect(part.d, occasion).toMatch(/^M[\d.-]/);
        expect(part.d, occasion).toMatch(/Z$/);
        expect(part.d, occasion).not.toMatch(/NaN|undefined/);
      }
    }
  });

  it('teintes recensées une fois', () => {
    expect(new Set(ACCESSORY_TONES).size).toBe(ACCESSORY_TONES.length);
    expect(ACCESSORY_TONES).toContain('red');
    expect(ACCESSORY_TONES).toContain('fur');
  });
});
