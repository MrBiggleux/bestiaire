import { describe, expect, it } from 'vitest';
import { OCCASIONS } from './calendar';
import {
  BURST_FACTOR,
  explode,
  fireflyGlow,
  fireworkDelay,
  makeParticle,
  makeRidge,
  melt,
  particleCount,
  PASSER_MS,
  passerDelay,
  passerPosition,
  RIDGE_MAX,
  ridgeAt,
  settle,
  SKIES,
  stepParticles,
  stepSparks,
  windAt,
  type ParticleKind,
  type PasserKind,
  type Spark,
  type Weather,
} from './sky';

/** Suite pseudo-aléatoire reproductible. */
function seeded(seed = 7) {
  let s = seed;
  return () => {
    s = (s * 16807) % 2147483647;
    return (s - 1) / 2147483646;
  };
}

const calm: Weather = { wind: 0, pointer: null, burst: false, time: 0 };
const KINDS: ParticleKind[] = ['flake', 'petal', 'leaf', 'confetti', 'firefly'];

describe('ciel de saison', () => {
  it('un ciel par occasion ; la neige tassée seulement sous la neige', () => {
    for (const occasion of OCCASIONS) expect(SKIES[occasion]).toBeDefined();
    for (const style of Object.values(SKIES)) expect(style.ridge).toBe(style.particle === 'flake');
    expect(SKIES.christmas.passer).toBe('sleigh');
    expect(SKIES.newYear.fireworks).toBe(true);
  });

  it('densité discrète, plafonnée ; quatre fois plus en rafale', () => {
    // Densité de Noël reprise de Datanuki : 47 flocons pour 1280 × 800.
    expect(particleCount(SKIES.christmas, 1280, 800)).toBe(47);
    expect(particleCount(SKIES.christmas, 7680, 4320)).toBe(140);
    expect(particleCount(SKIES.christmas, 1280, 800, true)).toBe(47 * BURST_FACTOR);
    expect(particleCount(SKIES.summer, 0, 0)).toBe(0);
    for (const style of Object.values(SKIES))
      expect(particleCount(style, 1920, 1080)).toBeLessThanOrEqual(style.max);
  });

  it.each(KINDS)('%s : dans la fenêtre au départ, au-dessus quand il repart', (kind) => {
    const rand = seeded();
    for (let i = 0; i < 50; i++) {
      const p = makeParticle(kind, 800, 600, rand);
      expect(p.x).toBeGreaterThanOrEqual(0);
      expect(p.x).toBeLessThanOrEqual(800);
      expect(p.y).toBeGreaterThanOrEqual(0);
      expect(p.y).toBeLessThanOrEqual(600);
      expect([0, 1, 2]).toContain(p.tone);
      if (kind === 'firefly') {
        // Une luciole monte, et ne vit qu'un temps.
        expect(p.vy).toBeLessThan(0);
        expect(Number.isFinite(p.life)).toBe(true);
      } else {
        expect(p.vy).toBeGreaterThan(0);
        expect(makeParticle(kind, 800, 600, rand, true).y).toBeLessThan(0);
      }
    }
  });

  it('flocons : les gros (proches) tombent plus vite', () => {
    const rand = seeded();
    for (let i = 0; i < 20; i++) {
      const f = makeParticle('flake', 800, 600, rand);
      expect(f.vy).toBeCloseTo(18 + ((f.r - 1) / 2.2) * 42, 5);
    }
  });

  it('un flocon se pose sur la neige tassée et repart du haut', () => {
    const rand = seeded();
    const ridge = makeRidge(600);
    const flake = { ...makeParticle('flake', 600, 400, rand), x: 300, y: 390, vx: 0, sway: 0 };
    stepParticles('flake', [flake], ridge, 0.5, 600, 400, calm, rand);
    expect(ridgeAt(ridge, 300)).toBeGreaterThan(0);
    expect(flake.y).toBeLessThan(0);
    expect(ridgeAt(ridge, 10)).toBe(0);
  });

  it('une feuille sort par le bas et repart du haut, sans neige tassée', () => {
    const rand = seeded();
    const leaf = { ...makeParticle('leaf', 600, 400, rand), x: 300, y: 405, vx: 0, sway: 0 };
    const before = leaf.angle;
    stepParticles('leaf', [leaf], null, 0.5, 600, 400, calm, rand);
    expect(leaf.y).toBeLessThan(0);
    expect(leaf.angle).not.toBe(before);
  });

  it('une luciole s’allume, pulse, s’éteint puis renaît', () => {
    const rand = seeded();
    const p = makeParticle('firefly', 600, 400, rand);
    expect(fireflyGlow(p, 0)).toBe(0);
    p.age = p.life / 2;
    expect(fireflyGlow({ ...p, phase: Math.PI / 2 }, 0)).toBeGreaterThan(0.4);
    p.age = p.life - 0.01;
    stepParticles('firefly', [p], null, 0.05, 600, 400, calm, rand);
    expect(p.age).toBe(0);
  });

  it('la souris écarte les particules, le vent les pousse', () => {
    const rand = seeded();
    const near = { ...makeParticle('petal', 600, 400, rand), x: 310, y: 200, vx: 0, sway: 0 };
    stepParticles(
      'petal',
      [near],
      null,
      0.05,
      600,
      400,
      { ...calm, pointer: { x: 300, y: 200 } },
      rand,
    );
    expect(near.vx).toBeGreaterThan(0);
    expect(windAt(0, true)).toBeGreaterThan(Math.abs(windAt(0, false)));
  });

  it('neige tassée limitée à un liseré, étalée sur les voisines, puis fondue', () => {
    const ridge = makeRidge(60);
    for (let i = 0; i < 100; i++) settle(ridge, 30, 1);
    expect(ridgeAt(ridge, 30)).toBe(RIDGE_MAX);
    expect(ridgeAt(ridge, 24)).toBeGreaterThan(0);
    for (let i = 0; i < 200; i++) melt(ridge, 1);
    expect(Math.max(...ridge)).toBe(0);
  });

  it('feux d’artifice : une gerbe d’une couleur qui retombe et s’éteint', () => {
    const rand = seeded();
    const sparks: Spark[] = [];
    explode(sparks, 100, 100, rand, 24);
    expect(sparks).toHaveLength(24);
    expect(new Set(sparks.map((s) => s.tone)).size).toBe(1);
    stepSparks(sparks, 0.5);
    expect(sparks.every((s) => s.vy > -200)).toBe(true);
    for (let i = 0; i < 10; i++) stepSparks(sparks, 0.5);
    expect(sparks).toHaveLength(0);
    expect(fireworkDelay(() => 1, true)).toBeLessThan(fireworkDelay(() => 0, false));
  });

  it.each(Object.keys(PASSER_MS) as PasserKind[])(
    '%s : traverse la fenêtre, puis disparaît',
    (kind) => {
      expect(passerPosition(kind, -0.1, 1000, 700)).toBeNull();
      expect(passerPosition(kind, 1.1, 1000, 700)).toBeNull();
      const start = passerPosition(kind, 0, 1000, 700)!;
      const end = passerPosition(kind, 1, 1000, 700)!;
      expect(start.x).not.toBe(end.x);
      for (const t of [0, 0.25, 0.5, 0.75, 1]) {
        const { y } = passerPosition(kind, t, 1000, 700)!;
        expect(y).toBeGreaterThan(0);
        expect(y).toBeLessThan(700);
      }
    },
  );

  it('passants rares : entre 6 et 14 minutes', () => {
    expect(passerDelay(() => 0)).toBe(6 * 60_000);
    expect(passerDelay(() => 1)).toBe(14 * 60_000);
  });
});
