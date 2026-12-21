// Ciel de saison : particules qui tombent ou flottent (neige, pétales, feuilles, confettis,
// lucioles), neige tassée en bas de la fenêtre, feux d'artifice et passants rares (traîneau,
// lapin, papillon, oiseaux, étoile filante). Logique pure, testée (sky.test.ts) ; le dessin est
// dans SeasonalSky.tsx, les couleurs dans le thème de l'application (variables `--season-*`).
//
// Repris de Datanuki 6a39788 `src/lib/festive.ts` (flocons, neige tassée, tempête, traîneau) ;
// différences : une sorte de particule par occasion, rotation des pétales et des feuilles,
// lucioles, étincelles des feux d'artifice, passants de chaque saison, rafale commune
// (tempête de neige, coup de vent, nuée, bouquet final).

import type { Occasion } from './calendar';

export type ParticleKind = 'flake' | 'petal' | 'leaf' | 'confetti' | 'firefly';
export type PasserKind = 'sleigh' | 'bunny' | 'butterfly' | 'birds' | 'shootingStar';

/** Allure du ciel d'une occasion. */
export interface SkyStyle {
  particle: ParticleKind;
  /** Densité : une particule pour tant de pixels carrés. */
  area: number;
  /** Plafond pour les grands écrans. */
  max: number;
  /** Neige tassée en bas de la fenêtre. */
  ridge: boolean;
  /** Passant rare (toutes les 6 à 14 minutes). */
  passer: PasserKind | null;
  /** Feux d'artifice de temps en temps. */
  fireworks: boolean;
}

/** Discret partout : le ciel ne doit jamais gêner la lecture. */
export const SKIES: Record<Occasion, SkyStyle> = {
  christmas: {
    particle: 'flake',
    area: 22_000,
    max: 140,
    ridge: true,
    passer: 'sleigh',
    fireworks: false,
  },
  newYear: {
    particle: 'confetti',
    area: 48_000,
    max: 60,
    ridge: false,
    passer: null,
    fireworks: true,
  },
  easter: {
    particle: 'petal',
    area: 40_000,
    max: 80,
    ridge: false,
    passer: 'bunny',
    fireworks: false,
  },
  winter: { particle: 'flake', area: 36_000, max: 90, ridge: true, passer: null, fireworks: false },
  spring: {
    particle: 'petal',
    area: 34_000,
    max: 90,
    ridge: false,
    passer: 'butterfly',
    fireworks: false,
  },
  summer: {
    particle: 'firefly',
    area: 64_000,
    max: 36,
    ridge: false,
    passer: 'shootingStar',
    fireworks: false,
  },
  autumn: {
    particle: 'leaf',
    area: 46_000,
    max: 60,
    ridge: false,
    passer: 'birds',
    fireworks: false,
  },
};

/** Rafale (code Konami) : quatre fois plus de particules, plus grosses et plus rapides. */
export const BURST_FACTOR = 4;
export const BURST_MS = 10_000;

/* ── Particules ─────────────────────────────────────────────────────────────── */

export interface Particle {
  x: number;
  y: number;
  /** Taille (px) : rayon d'un flocon, demi-longueur d'un pétale ou d'une feuille. */
  r: number;
  /** Vitesse verticale (px/s), plus grande pour les grosses particules (effet de profondeur). */
  vy: number;
  /** Vitesse horizontale (px/s), poussée par le vent et la souris, amortie ensuite. */
  vx: number;
  /** Phase et ampleur du balancement (px). */
  phase: number;
  sway: number;
  opacity: number;
  /** Angle (rad) et vitesse de rotation (rad/s) : pétales, feuilles, confettis. */
  angle: number;
  spin: number;
  /** Couleur parmi les trois du thème (`--season-particle-1` à `-3`). */
  tone: 0 | 1 | 2;
  /** Âge et durée de vie (s) des lucioles ; `Infinity` pour ce qui tombe. */
  age: number;
  life: number;
}

/** Nombre de particules pour une fenêtre. */
export function particleCount(style: SkyStyle, width: number, height: number, burst = false) {
  const base = Math.min(style.max, Math.round((width * height) / style.area));
  return Math.max(0, burst ? base * BURST_FACTOR : base);
}

const toneOf = (rand: () => number) => Math.min(2, Math.floor(rand() * 3)) as 0 | 1 | 2;

/**
 * Nouvelle particule : n'importe où (au départ) ou juste au-dessus de la fenêtre (`fromTop`).
 * Les lucioles naissent toujours dans la moitié basse et montent doucement.
 */
export function makeParticle(
  kind: ParticleKind,
  width: number,
  height: number,
  rand: () => number,
  fromTop = false,
  burst = false,
): Particle {
  const depth = rand();
  const grow = burst ? 1.3 : 1;
  const speed = burst ? 1.8 : 1;
  const base = {
    x: rand() * width,
    phase: rand() * Math.PI * 2,
    vx: 0,
    angle: rand() * Math.PI * 2,
    tone: toneOf(rand),
    age: 0,
    life: Infinity,
  };
  const top = (r: number) => (fromTop ? -r * 2 - rand() * 40 : rand() * height);
  switch (kind) {
    case 'flake': {
      const r = grow * (1 + depth * 2.2);
      return {
        ...base,
        y: top(r),
        r,
        vy: speed * (18 + depth * 42),
        sway: 8 + rand() * 18,
        opacity: 0.45 + depth * 0.5,
        spin: 0,
      };
    }
    case 'petal': {
      const r = grow * (2.6 + depth * 3);
      return {
        ...base,
        y: top(r),
        r,
        vy: speed * (14 + depth * 26),
        sway: 14 + rand() * 24,
        opacity: 0.55 + depth * 0.4,
        spin: (rand() - 0.5) * 3,
      };
    }
    case 'leaf': {
      const r = grow * (4 + depth * 4);
      return {
        ...base,
        y: top(r),
        r,
        vy: speed * (20 + depth * 30),
        sway: 20 + rand() * 30,
        opacity: 0.6 + depth * 0.35,
        spin: (rand() - 0.5) * 4,
      };
    }
    case 'confetti': {
      const r = grow * (2 + depth * 2);
      return {
        ...base,
        y: top(r),
        r,
        vy: speed * (22 + depth * 30),
        sway: 6 + rand() * 12,
        opacity: 0.6 + depth * 0.35,
        spin: (rand() - 0.5) * 8,
      };
    }
    case 'firefly':
      return {
        ...base,
        y: height * (0.35 + rand() * 0.65),
        r: grow * (1.2 + depth * 1.6),
        vy: -speed * (4 + rand() * 8),
        vx: (rand() - 0.5) * 10,
        sway: 6 + rand() * 14,
        opacity: 0.5 + depth * 0.5,
        spin: 0,
        life: 6 + rand() * 8,
      };
  }
}

/**
 * Éclat d'une luciole à son âge : elle s'allume, pulse doucement, puis s'éteint (0 → 1).
 */
export function fireflyGlow(p: Particle, time: number): number {
  const fade = Math.min(1, p.age / 1.2, (p.life - p.age) / 1.2);
  const pulse = 0.55 + 0.45 * Math.sin(time * 2.4 + p.phase);
  return Math.max(0, fade) * pulse * p.opacity;
}

/* ── Neige tassée en bas de la fenêtre ──────────────────────────────────────── */

/** Largeur d'une colonne de neige tassée (px). */
export const RIDGE_STEP = 6;
/** Hauteur maximale de la neige tassée (px) : un liseré, jamais un mur. */
export const RIDGE_MAX = 7;
/** Fonte (px/s) : la neige tassée disparaît doucement quand il ne neige plus. */
const MELT_RATE = 0.06;

export const makeRidge = (width: number) =>
  new Float32Array(Math.max(1, Math.ceil(width / RIDGE_STEP)));

/** Hauteur de la neige tassée sous une abscisse. */
export function ridgeAt(ridge: Float32Array, x: number): number {
  const i = Math.min(ridge.length - 1, Math.max(0, Math.floor(x / RIDGE_STEP)));
  return ridge[i];
}

/** Un flocon se pose : sa colonne monte, ses voisines un peu (la neige s'étale). */
export function settle(ridge: Float32Array, x: number, amount: number) {
  const i = Math.min(ridge.length - 1, Math.max(0, Math.floor(x / RIDGE_STEP)));
  const add = (j: number, share: number) => {
    if (j >= 0 && j < ridge.length) ridge[j] = Math.min(RIDGE_MAX, ridge[j] + amount * share);
  };
  add(i, 0.6);
  add(i - 1, 0.2);
  add(i + 1, 0.2);
}

export function melt(ridge: Float32Array, dt: number) {
  for (let i = 0; i < ridge.length; i++) ridge[i] = Math.max(0, ridge[i] - MELT_RATE * dt);
}

/* ── Un pas de l'animation ──────────────────────────────────────────────────── */

export interface Weather {
  /** Vent (px/s, positif vers la droite). */
  wind: number;
  /** Position de la souris, si elle est dans la fenêtre : elle écarte les particules. */
  pointer: { x: number; y: number } | null;
  burst: boolean;
  /** Temps écoulé depuis le début (s), pour le balancement. */
  time: number;
}

/** Vent du moment : une brise qui tourne lentement, forte pendant une rafale. */
export const windAt = (time: number, burst: boolean) =>
  burst ? 70 + Math.sin(time * 0.7) * 25 : Math.sin(time * 0.11) * 10;

/** Rayon d'action de la souris (px) et force de la poussée (px/s). */
const POINTER_RADIUS = 90;
const POINTER_PUSH = 260;
/** Amortissement de la vitesse horizontale (par seconde). */
const DAMPING = 2.5;

/**
 * Fait avancer les particules de `dt` secondes (modifiées sur place : pas d'allocation à chaque
 * image). Ce qui tombe repart du haut une fois sorti, ou posé sur la neige tassée (`ridge`) ;
 * une luciole éteinte renaît ailleurs.
 */
export function stepParticles(
  kind: ParticleKind,
  particles: Particle[],
  ridge: Float32Array | null,
  dt: number,
  width: number,
  height: number,
  weather: Weather,
  rand: () => number,
) {
  const { pointer } = weather;
  for (const p of particles) {
    if (pointer) {
      const dx = p.x - pointer.x;
      const dy = p.y - pointer.y;
      const d2 = dx * dx + dy * dy;
      if (d2 < POINTER_RADIUS * POINTER_RADIUS && d2 > 0.01) {
        const d = Math.sqrt(d2);
        const strength = (1 - d / POINTER_RADIUS) * POINTER_PUSH * dt;
        p.vx += (dx / d) * strength * 4;
        p.y += (dy / d) * strength * 0.5;
      }
    }
    p.angle += p.spin * dt;
    const sway = Math.sin(weather.time * 1.3 + p.phase) * p.sway;
    if (kind === 'firefly') {
      // Une luciole erre : sa vitesse propre ne s'amortit pas, le vent la porte à peine.
      p.age += dt;
      p.x += (p.vx + weather.wind * 0.2 + sway * 0.4) * dt;
      p.y += p.vy * dt;
      if (p.age >= p.life || p.y < -10) {
        Object.assign(p, makeParticle(kind, width, height, rand, false, weather.burst));
      }
    } else {
      p.vx -= p.vx * Math.min(1, DAMPING * dt);
      p.x += (p.vx + weather.wind * (p.r / 3) + sway * 0.6) * dt;
      p.y += p.vy * dt;
      if (ridge && p.y + p.r >= height - ridgeAt(ridge, p.x)) {
        settle(ridge, p.x, p.r * 0.35);
        Object.assign(p, makeParticle(kind, width, height, rand, true, weather.burst));
      } else if (p.y - p.r * 2 > height) {
        Object.assign(p, makeParticle(kind, width, height, rand, true, weather.burst));
      }
    }
    // Sortie par un côté : réapparaît de l'autre.
    if (p.x < -10) p.x += width + 20;
    else if (p.x > width + 10) p.x -= width + 20;
  }
}

/* ── Feux d'artifice ────────────────────────────────────────────────────────── */

export interface Spark {
  x: number;
  y: number;
  vx: number;
  vy: number;
  age: number;
  life: number;
  tone: 0 | 1 | 2;
}

/** Gravité (px/s²) et freinage de l'air (par seconde) des étincelles. */
const GRAVITY = 60;
const DRAG = 0.9;

/**
 * Une gerbe éclate en `(x, y)` : étincelles en couronne, d'une même couleur, ajoutées à
 * `sparks`.
 */
export function explode(sparks: Spark[], x: number, y: number, rand: () => number, count = 48) {
  const tone = toneOf(rand);
  const speed = 110 + rand() * 60;
  for (let i = 0; i < count; i++) {
    const angle = (i / count) * Math.PI * 2 + rand() * 0.2;
    const v = speed * (0.75 + rand() * 0.25);
    sparks.push({
      x,
      y,
      vx: Math.cos(angle) * v,
      vy: Math.sin(angle) * v,
      age: 0,
      life: 1.4 + rand() * 0.7,
      tone,
    });
  }
}

/** Fait avancer les étincelles ; celles qui sont éteintes sont retirées (sur place). */
export function stepSparks(sparks: Spark[], dt: number) {
  let kept = 0;
  for (const s of sparks) {
    s.age += dt;
    if (s.age >= s.life) continue;
    s.vx -= s.vx * Math.min(1, DRAG * dt);
    s.vy -= s.vy * Math.min(1, DRAG * dt);
    s.vy += GRAVITY * dt;
    s.x += s.vx * dt;
    s.y += s.vy * dt;
    sparks[kept++] = s;
  }
  sparks.length = kept;
}

/** Attente avant la prochaine gerbe (ms) : quelques secondes, presque rien en bouquet final. */
export const fireworkDelay = (rand: () => number, burst: boolean) =>
  burst ? 250 + rand() * 450 : 2_500 + rand() * 3_500;

/** Lieu d'une gerbe : dans le haut de la fenêtre, loin des bords. */
export const fireworkSpot = (width: number, height: number, rand: () => number) => ({
  x: width * (0.15 + rand() * 0.7),
  y: height * (0.12 + rand() * 0.33),
});

/* ── Passants ───────────────────────────────────────────────────────────────── */

/** Attente avant le prochain passant (ms) : rare, entre 6 et 14 minutes. */
export const passerDelay = (rand: () => number) => (6 + rand() * 8) * 60_000;

/** Durée d'une traversée (ms). */
export const PASSER_MS: Record<PasserKind, number> = {
  sleigh: 9_000,
  bunny: 9_000,
  butterfly: 12_000,
  birds: 14_000,
  shootingStar: 1_400,
};

/**
 * Position d'un passant à l'instant `t` (0 → 1) de sa traversée ; `null` hors de la
 * traversée. Le traîneau, le papillon et le lapin vont vers la droite, les oiseaux vers la
 * gauche, l'étoile filante descend vers la gauche.
 */
export function passerPosition(
  kind: PasserKind,
  t: number,
  width: number,
  height: number,
): { x: number; y: number } | null {
  if (t < 0 || t > 1) return null;
  const margin = 120;
  const across = -margin + t * (width + 2 * margin);
  const top = Math.min(90, height * 0.12);
  switch (kind) {
    case 'sleigh':
      // Monte doucement en traversant, en ondulant.
      return { x: across, y: top + 26 * (1 - t) + Math.sin(t * Math.PI * 6) * 6 };
    case 'bunny': {
      // Bonds réguliers le long du bas de la fenêtre.
      const hops = Math.max(4, Math.round(width / 160));
      return { x: across, y: height - 14 - Math.abs(Math.sin(t * Math.PI * hops)) * 30 };
    }
    case 'butterfly':
      return {
        x: across,
        y: height * 0.35 + Math.sin(t * Math.PI * 3) * height * 0.08 + Math.sin(t * 70) * 6,
      };
    case 'birds':
      return { x: width + margin - t * (width + 2 * margin), y: top + Math.sin(t * Math.PI) * 18 };
    case 'shootingStar':
      return { x: width * (0.85 - 0.5 * t), y: height * (0.06 + 0.24 * t) };
  }
}
