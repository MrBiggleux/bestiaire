// Ciel de saison dessiné sur un canevas posé au-dessus de l'application, sans capter la souris
// (seasons.css) : particules de l'occasion écartées par la souris, neige tassée en bas, feux
// d'artifice, passant rare, et code Konami (rafale). Logique dans sky.ts ; couleurs dans le
// thème de l'application (variables `--season-*`, docs/KIT.md).
//
// Repris de Datanuki 6a39788 `src/components/Snowfall.tsx` (`Snowfall`, `drawRidge`,
// `drawSleigh`) ; différences : une occasion en propriété au lieu du thème des fêtes, dessin
// de chaque sorte de particule et de chaque passant, rafale annoncée par `onBurst` au lieu
// d'une notification, couleurs lues sur le canevas avec repli sur `--text` et `--accent`.

import { useEffect, useRef } from 'react';
import type { Occasion } from './calendar';
import {
  BURST_MS,
  explode,
  fireflyGlow,
  fireworkDelay,
  fireworkSpot,
  makeParticle,
  makeRidge,
  melt,
  particleCount,
  PASSER_MS,
  passerDelay,
  passerPosition,
  RIDGE_STEP,
  SKIES,
  stepParticles,
  stepSparks,
  windAt,
  type Particle,
  type ParticleKind,
  type PasserKind,
  type Spark,
} from './sky';
import { KONAMI, konamiNext } from './surprises';

export interface SeasonalSkyProps {
  occasion: Occasion;
  /**
   * Valeur qui change avec les couleurs du thème (l'identifiant de la palette, par exemple) :
   * les couleurs sont relues à chaque changement.
   */
  palette?: string;
  /** Code Konami tapé : la rafale commence (l'application peut l'annoncer). */
  onBurst?: (occasion: Occasion) => void;
}

/** 30 images par seconde suffisent, et ménagent le processeur. */
const FRAME_MS = 1000 / 30;

/** Couleurs du ciel, lues dans le thème. */
interface SkyColors {
  tones: [string, string, string];
  ridge: string;
  passer: string;
  glow: string;
}

/** Variables du thème, avec repli : `--season-particle-1` sur `--text`, la lueur sur `--accent`. */
function readColors(element: Element): SkyColors {
  const style = getComputedStyle(element);
  const read = (...names: string[]) => {
    for (const name of names) {
      const value = style.getPropertyValue(name).trim();
      if (value) return value;
    }
    return 'gray';
  };
  const first = read('--season-particle-1', '--text');
  return {
    tones: [
      first,
      read('--season-particle-2', '--season-particle-1', '--text'),
      read('--season-particle-3', '--season-particle-1', '--text'),
    ],
    ridge: read('--season-ridge', '--season-particle-1', '--text'),
    passer: read('--season-passer', '--text-muted', '--text'),
    glow: read('--season-glow', '--accent'),
  };
}

/**
 * Ciel de l'occasion. À monter seulement quand les animations sont permises (réglage de
 * l'application et `prefers-reduced-motion`) : le composant ne le vérifie pas lui-même.
 */
export function SeasonalSky({ occasion, palette, onBurst }: SeasonalSkyProps) {
  const canvasRef = useRef<HTMLCanvasElement>(null);
  // Rafale en cours (fin, `performance.now()`) et passant demandé, partagés entre le code
  // Konami et la boucle d'animation.
  const burst = useRef({ until: 0, passer: false });
  // Astuce React : la dernière version du rappel, gardée dans une référence, évite de
  // réabonner l'écoute du clavier à chaque rendu du parent.
  const onBurstRef = useRef(onBurst);
  useEffect(() => {
    onBurstRef.current = onBurst;
  }, [onBurst]);

  // Code Konami : touches seulement observées (jamais `preventDefault`), où que soit le focus.
  useEffect(() => {
    let progress = 0;
    const onKey = (event: KeyboardEvent) => {
      progress = konamiNext(progress, event.key);
      if (progress === KONAMI.length) {
        progress = 0;
        burst.current = { until: performance.now() + BURST_MS, passer: true };
        onBurstRef.current?.(occasion);
      }
    };
    window.addEventListener('keydown', onKey, true);
    return () => window.removeEventListener('keydown', onKey, true);
  }, [occasion]);

  // Astuce React : la boucle d'animation vit dans un effet, hors du rendu ; ses données
  // (particules, neige tassée, étincelles) sont des variables locales modifiées sur place,
  // jamais un état React : 30 images par seconde sans un seul rendu de composant.
  useEffect(() => {
    const canvas = canvasRef.current;
    const ctx = canvas?.getContext('2d');
    if (!canvas || !ctx) return;
    const style = SKIES[occasion];
    const kind = style.particle;
    const colors = readColors(canvas);

    let width = 0;
    let height = 0;
    let ridge = makeRidge(1);
    const particles: Particle[] = [];
    const sparks: Spark[] = [];
    const resize = () => {
      const dpr = window.devicePixelRatio || 1;
      width = window.innerWidth;
      height = window.innerHeight;
      canvas.width = Math.round(width * dpr);
      canvas.height = Math.round(height * dpr);
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
      // La neige tassée suit la largeur ; celle déjà tombée est gardée là où elle reste.
      const next = makeRidge(width);
      next.set(ridge.subarray(0, Math.min(ridge.length, next.length)));
      ridge = next;
    };
    resize();
    const count = particleCount(style, width, height);
    for (let i = 0; i < count; i++) particles.push(makeParticle(kind, width, height, Math.random));

    let pointer: { x: number; y: number } | null = null;
    const onMove = (event: PointerEvent) => {
      pointer = { x: event.clientX, y: event.clientY };
    };
    const onLeave = () => {
      pointer = null;
    };

    const start = performance.now();
    let last = start;
    // Premier passant plus tôt que les suivants, pour qu'on ait une chance de le voir.
    let nextPasser = start + passerDelay(Math.random) / 3;
    let passerStart = -1;
    let nextFirework = start + 800;
    let frame = 0;

    const draw = (now: number) => {
      frame = requestAnimationFrame(draw);
      if (now - last < FRAME_MS) return;
      const dt = Math.min(0.05, (now - last) / 1000);
      last = now;
      const time = (now - start) / 1000;
      const bursting = now < burst.current.until;

      // Nombre de particules voulu : on en ajoute par le haut, on retire celles qui sortent.
      const wanted = particleCount(style, width, height, bursting);
      for (let i = particles.length; i < wanted && i < particles.length + 12; i++) {
        particles.push(makeParticle(kind, width, height, Math.random, true, bursting));
      }
      if (particles.length > wanted) {
        for (let i = particles.length - 1; i >= wanted; i--) {
          if (kind === 'firefly' || particles[i].y > height * 0.8) particles.splice(i, 1);
        }
      }

      const weather = { wind: windAt(time, bursting), pointer, burst: bursting, time };
      stepParticles(
        kind,
        particles,
        style.ridge ? ridge : null,
        dt,
        width,
        height,
        weather,
        Math.random,
      );
      if (style.ridge) melt(ridge, dt);
      if (style.fireworks && now >= nextFirework) {
        const spot = fireworkSpot(width, height, Math.random);
        explode(sparks, spot.x, spot.y, Math.random);
        nextFirework = now + fireworkDelay(Math.random, bursting);
      }
      stepSparks(sparks, dt);

      ctx.clearRect(0, 0, width, height);
      for (const p of particles) drawParticle(ctx, kind, p, colors, time);
      ctx.globalAlpha = 1;
      if (style.ridge) drawRidge(ctx, ridge, width, height, colors.ridge);
      drawSparks(ctx, sparks, colors);

      const passer = style.passer;
      if (passer) {
        if (burst.current.passer && passerStart < 0) passerStart = now;
        burst.current.passer = false;
        if (passerStart < 0 && now >= nextPasser) passerStart = now;
        if (passerStart >= 0) {
          const t = (now - passerStart) / PASSER_MS[passer];
          const pos = passerPosition(passer, t, width, height);
          if (pos) drawPasser(ctx, passer, pos.x, pos.y, t, time, colors);
          else {
            passerStart = -1;
            nextPasser = now + passerDelay(Math.random);
          }
        }
      }
    };

    // Fenêtre cachée ou réduite : plus aucune image.
    const onVisibility = () => {
      cancelAnimationFrame(frame);
      if (!document.hidden) {
        last = performance.now();
        frame = requestAnimationFrame(draw);
      }
    };

    frame = requestAnimationFrame(draw);
    window.addEventListener('resize', resize);
    window.addEventListener('pointermove', onMove, { passive: true });
    document.documentElement.addEventListener('pointerleave', onLeave);
    document.addEventListener('visibilitychange', onVisibility);
    return () => {
      cancelAnimationFrame(frame);
      window.removeEventListener('resize', resize);
      window.removeEventListener('pointermove', onMove);
      document.documentElement.removeEventListener('pointerleave', onLeave);
      document.removeEventListener('visibilitychange', onVisibility);
    };
    // La palette relance la boucle : couleurs relues (passage du sombre au clair).
  }, [occasion, palette]);

  return <canvas ref={canvasRef} className="seasonal-sky" aria-hidden="true" />;
}

/* ── Dessin ─────────────────────────────────────────────────────────────────── */

function drawParticle(
  ctx: CanvasRenderingContext2D,
  kind: ParticleKind,
  p: Particle,
  colors: SkyColors,
  time: number,
) {
  ctx.fillStyle = colors.tones[p.tone];
  switch (kind) {
    case 'flake':
      ctx.globalAlpha = p.opacity;
      ctx.beginPath();
      ctx.arc(p.x, p.y, p.r, 0, Math.PI * 2);
      ctx.fill();
      return;
    case 'petal':
      // Un pétale qui tourne sur lui-même : plus ou moins étroit selon son angle.
      ctx.globalAlpha = p.opacity;
      ctx.beginPath();
      ctx.ellipse(
        p.x,
        p.y,
        p.r,
        p.r * (0.3 + 0.3 * Math.abs(Math.cos(p.angle * 1.3))),
        p.angle,
        0,
        Math.PI * 2,
      );
      ctx.fill();
      return;
    case 'leaf': {
      ctx.globalAlpha = p.opacity;
      ctx.save();
      ctx.translate(p.x, p.y);
      ctx.rotate(p.angle);
      ctx.scale(1, 0.45 + 0.55 * Math.abs(Math.cos(p.angle * 0.8)));
      ctx.beginPath();
      ctx.moveTo(-p.r, 0);
      ctx.quadraticCurveTo(0, -p.r * 0.7, p.r, 0);
      ctx.quadraticCurveTo(0, p.r * 0.7, -p.r, 0);
      ctx.fill();
      // Queue de la feuille.
      ctx.strokeStyle = colors.tones[p.tone];
      ctx.lineWidth = 0.9;
      ctx.beginPath();
      ctx.moveTo(-p.r, 0);
      ctx.lineTo(-p.r * 1.35, 0);
      ctx.stroke();
      ctx.restore();
      return;
    }
    case 'confetti': {
      // Un confetti qui virevolte : sa largeur apparente bat avec sa rotation.
      const flip = 0.2 + 0.8 * Math.abs(Math.cos(p.angle * 1.7));
      ctx.globalAlpha = p.opacity;
      ctx.save();
      ctx.translate(p.x, p.y);
      ctx.rotate(p.angle);
      ctx.fillRect(-p.r * flip, -p.r * 0.4, 2 * p.r * flip, p.r * 0.8);
      ctx.restore();
      return;
    }
    case 'firefly': {
      const glow = fireflyGlow(p, time);
      ctx.fillStyle = colors.glow;
      ctx.globalAlpha = glow * 0.18;
      ctx.beginPath();
      ctx.arc(p.x, p.y, p.r * 4, 0, Math.PI * 2);
      ctx.fill();
      ctx.fillStyle = colors.tones[p.tone];
      ctx.globalAlpha = glow;
      ctx.beginPath();
      ctx.arc(p.x, p.y, p.r, 0, Math.PI * 2);
      ctx.fill();
      return;
    }
  }
}

/**
 * Étincelles en traits lumineux, le long de leur vitesse (une traînée courte), puis un éclat
 * au départ de chaque gerbe.
 */
function drawSparks(ctx: CanvasRenderingContext2D, sparks: readonly Spark[], colors: SkyColors) {
  ctx.lineCap = 'round';
  for (const s of sparks) {
    const left = 1 - s.age / s.life;
    ctx.globalAlpha = Math.min(1, left * 1.2);
    ctx.strokeStyle = colors.tones[s.tone];
    ctx.lineWidth = 1 + left * 1.6;
    ctx.beginPath();
    ctx.moveTo(s.x, s.y);
    ctx.lineTo(s.x - s.vx * 0.06, s.y - s.vy * 0.06);
    ctx.stroke();
    if (s.age < 0.15) {
      ctx.globalAlpha = (0.15 - s.age) * 2;
      ctx.fillStyle = colors.glow;
      ctx.beginPath();
      ctx.arc(s.x - s.vx * s.age, s.y - s.vy * s.age, 14, 0, Math.PI * 2);
      ctx.fill();
    }
  }
  ctx.globalAlpha = 1;
}

/** Liseré de neige tassée, adouci par des courbes entre les colonnes. */
function drawRidge(
  ctx: CanvasRenderingContext2D,
  ridge: Float32Array,
  width: number,
  height: number,
  color: string,
) {
  ctx.fillStyle = color;
  ctx.beginPath();
  ctx.moveTo(0, height);
  ctx.lineTo(0, height - ridge[0]);
  for (let i = 1; i < ridge.length; i++) {
    const x0 = (i - 0.5) * RIDGE_STEP;
    const x1 = (i + 0.5) * RIDGE_STEP;
    ctx.quadraticCurveTo(x0, height - ridge[i - 1], (x0 + x1) / 2, height - ridge[i]);
  }
  ctx.lineTo(width, height - ridge[ridge.length - 1]);
  ctx.lineTo(width, height);
  ctx.closePath();
  ctx.fill();
}

function drawPasser(
  ctx: CanvasRenderingContext2D,
  kind: PasserKind,
  x: number,
  y: number,
  t: number,
  time: number,
  colors: SkyColors,
) {
  ctx.save();
  ctx.translate(x, y);
  ctx.fillStyle = colors.passer;
  ctx.strokeStyle = colors.passer;
  ctx.lineCap = 'round';
  ctx.globalAlpha = 1;
  switch (kind) {
    case 'sleigh':
      drawSleigh(ctx, time, colors.glow);
      break;
    case 'bunny':
      drawBunny(ctx);
      break;
    case 'butterfly':
      drawButterfly(ctx, time, colors.glow);
      break;
    case 'birds':
      drawBirds(ctx, time);
      break;
    case 'shootingStar':
      drawShootingStar(ctx, t, colors.glow);
      break;
  }
  ctx.restore();
}

/**
 * Traîneau et deux rennes en silhouette (vers la droite), avec une traînée d'étincelles ;
 * l'origine est l'avant du premier renne.
 */
function drawSleigh(ctx: CanvasRenderingContext2D, time: number, gold: string) {
  ctx.scale(1.3, 1.3);
  ctx.lineWidth = 1.6;

  // Rennes : corps, cou, tête, bois, pattes au galop.
  for (const [dx, phase] of [
    [-20, 0],
    [-58, 1.3],
  ] as const) {
    const gallop = Math.sin(time * 14 + phase) * 3;
    ctx.beginPath();
    ctx.ellipse(dx, 0, 11, 4.5, 0, 0, Math.PI * 2);
    ctx.fill();
    ctx.beginPath();
    ctx.moveTo(dx + 8, -2);
    ctx.lineTo(dx + 13, -9);
    ctx.stroke();
    ctx.beginPath();
    ctx.ellipse(dx + 15, -10, 4, 2.6, -0.3, 0, Math.PI * 2);
    ctx.fill();
    ctx.beginPath();
    ctx.moveTo(dx + 13, -12);
    ctx.lineTo(dx + 11, -18);
    ctx.lineTo(dx + 8, -20);
    ctx.moveTo(dx + 11, -18);
    ctx.lineTo(dx + 14, -21);
    ctx.stroke();
    ctx.beginPath();
    ctx.moveTo(dx - 7, 3);
    ctx.lineTo(dx - 9 - gallop, 11);
    ctx.moveTo(dx + 7, 3);
    ctx.lineTo(dx + 9 + gallop, 11);
    ctx.stroke();
  }

  // Rênes, du traîneau aux rennes.
  ctx.lineWidth = 0.8;
  ctx.beginPath();
  ctx.moveTo(-96, -6);
  ctx.quadraticCurveTo(-75, 2, -58, -2);
  ctx.quadraticCurveTo(-40, 2, -22, -2);
  ctx.stroke();

  // Traîneau : caisse, patin recourbé, et le passager.
  ctx.lineWidth = 1.6;
  ctx.beginPath();
  ctx.moveTo(-128, -10);
  ctx.lineTo(-100, -10);
  ctx.quadraticCurveTo(-94, -10, -94, -4);
  ctx.lineTo(-96, 2);
  ctx.lineTo(-124, 2);
  ctx.quadraticCurveTo(-130, 0, -128, -10);
  ctx.fill();
  ctx.beginPath();
  ctx.moveTo(-130, 8);
  ctx.lineTo(-96, 8);
  ctx.quadraticCurveTo(-88, 8, -90, 1);
  ctx.moveTo(-122, 2);
  ctx.lineTo(-122, 8);
  ctx.moveTo(-102, 2);
  ctx.lineTo(-102, 8);
  ctx.stroke();
  ctx.beginPath();
  ctx.arc(-114, -15, 5.5, 0, Math.PI * 2);
  ctx.fill();
  ctx.beginPath();
  ctx.moveTo(-119, -19);
  ctx.lineTo(-111, -19);
  ctx.lineTo(-121, -27);
  ctx.closePath();
  ctx.fill();

  // Étincelles derrière le traîneau.
  ctx.fillStyle = gold;
  for (let i = 0; i < 9; i++) {
    const age = (time * 2.2 + i / 9) % 1;
    ctx.globalAlpha = (1 - age) * 0.8;
    ctx.beginPath();
    ctx.arc(
      -134 - age * 60 - i * 3,
      4 + Math.sin(i * 2.1 + time * 3) * 6 + age * 10,
      1.4 * (1 - age) + 0.4,
      0,
      Math.PI * 2,
    );
    ctx.fill();
  }
}

/** Lapin en silhouette, assis, tourné vers la droite ; l'origine est sous ses pattes. */
function drawBunny(ctx: CanvasRenderingContext2D) {
  ctx.scale(1.2, 1.2);
  ctx.beginPath();
  ctx.ellipse(0, -8, 11, 8, -0.15, 0, Math.PI * 2);
  ctx.fill();
  ctx.beginPath();
  ctx.arc(10, -16, 6, 0, Math.PI * 2);
  ctx.fill();
  for (const [dx, tilt] of [
    [8, -0.25],
    [12.5, 0.2],
  ] as const) {
    ctx.beginPath();
    ctx.ellipse(dx, -27, 2.2, 7.5, tilt, 0, Math.PI * 2);
    ctx.fill();
  }
  // Queue en pompon et patte avant.
  ctx.beginPath();
  ctx.arc(-11, -10, 3.4, 0, Math.PI * 2);
  ctx.fill();
  ctx.beginPath();
  ctx.ellipse(6, -1, 4.5, 1.8, 0, 0, Math.PI * 2);
  ctx.fill();
}

/** Papillon vu de dessus, ailes qui battent ; couleur de la lueur pour les ailes. */
function drawButterfly(ctx: CanvasRenderingContext2D, time: number, wings: string) {
  const flap = 0.25 + 0.75 * Math.abs(Math.sin(time * 16));
  ctx.rotate(0.35);
  ctx.save();
  ctx.scale(flap, 1);
  ctx.fillStyle = wings;
  ctx.globalAlpha = 0.9;
  for (const side of [-1, 1]) {
    ctx.beginPath();
    ctx.ellipse(side * 7, -4, 7, 5, side * 0.5, 0, Math.PI * 2);
    ctx.fill();
    ctx.beginPath();
    ctx.ellipse(side * 5, 4.5, 4.5, 3.5, -side * 0.4, 0, Math.PI * 2);
    ctx.fill();
  }
  ctx.restore();
  ctx.globalAlpha = 1;
  ctx.beginPath();
  ctx.ellipse(0, 0, 1.4, 7, 0, 0, Math.PI * 2);
  ctx.fill();
  ctx.lineWidth = 0.8;
  ctx.beginPath();
  ctx.moveTo(-0.5, -6.5);
  ctx.quadraticCurveTo(-2, -10, -4, -11);
  ctx.moveTo(0.5, -6.5);
  ctx.quadraticCurveTo(2, -10, 4, -11);
  ctx.stroke();
}

/** Vol d'oiseaux migrateurs en V, vers la gauche. */
function drawBirds(ctx: CanvasRenderingContext2D, time: number) {
  ctx.lineWidth = 1.6;
  ctx.lineJoin = 'round';
  for (let i = 0; i < 7; i++) {
    const rank = Math.ceil(i / 2);
    const side = i % 2 === 0 ? 1 : -1;
    const bx = rank * 18;
    const by = side * rank * 10;
    const flap = Math.sin(time * 9 + i * 0.9) * 3.5;
    ctx.beginPath();
    ctx.moveTo(bx - 7, by - flap);
    ctx.quadraticCurveTo(bx - 3.5, by - 3 - flap, bx, by);
    ctx.quadraticCurveTo(bx + 3.5, by - 3 - flap, bx + 7, by - flap);
    ctx.stroke();
  }
}

/** Étoile filante : une tête brillante et une traînée qui s'efface, vers le bas à gauche. */
function drawShootingStar(ctx: CanvasRenderingContext2D, t: number, glow: string) {
  const fade = Math.min(1, t * 6, (1 - t) * 4);
  ctx.strokeStyle = glow;
  ctx.fillStyle = glow;
  const [dx, dy] = [0.9, -0.43];
  for (let i = 0; i < 14; i++) {
    ctx.globalAlpha = fade * (1 - i / 14) * 0.8;
    ctx.lineWidth = 2.4 * (1 - i / 14) + 0.3;
    ctx.beginPath();
    ctx.moveTo(dx * i * 9, dy * i * 9);
    ctx.lineTo(dx * (i + 1) * 9, dy * (i + 1) * 9);
    ctx.stroke();
  }
  ctx.globalAlpha = fade;
  ctx.beginPath();
  ctx.arc(0, 0, 2.2, 0, Math.PI * 2);
  ctx.fill();
}
