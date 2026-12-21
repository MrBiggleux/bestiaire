// Accessoires du logo, un par occasion (« doodle » de saison) : bonnet du Père Noël, chapeau de
// fête, oreilles de lapin, bonnet de laine, couronne de fleurs, chapeau de paille, béret et
// feuilles mortes. Formes seules, dans un repère de 40 × 34 : dessinées en SVG par
// `<SeasonalAccessory>`, ou sur un canevas (`new Path2D(part.d)`) pour une icône de fenêtre.
// Chacune repose sur la même ligne (y ≈ 30, le bas du bord) : seasons.css les place toutes
// ensemble sur le haut du logo. Couleurs : variables `--season-<teinte>` du thème de l'application (docs/KIT.md).
//
// Bonnet repris de Datanuki 6a39788 `src/lib/festive.ts` (`SANTA_HAT`) ; différences : formes
// en chemins seulement, une par occasion.

import type { Occasion } from './calendar';

/** Teintes des accessoires : variable CSS `--season-<teinte>`. */
export type AccessoryTone =
  | 'red'
  | 'fur'
  | 'gold'
  | 'party'
  | 'pink'
  | 'wool'
  | 'wool-band'
  | 'petal'
  | 'petal-heart'
  | 'leaf'
  | 'straw'
  | 'straw-shade'
  | 'ribbon'
  | 'beret'
  | 'beret-band'
  | 'leaf-warm'
  | 'leaf-gold';

export interface AccessoryPart {
  /** Chemin SVG, dans le repère de l'accessoire. */
  d: string;
  tone: AccessoryTone;
}

export const ACCESSORY_WIDTH = 40;
export const ACCESSORY_HEIGHT = 34;

const n = (v: number) => Math.round(v * 100) / 100;

/** Cercle en chemin. */
const circle = (cx: number, cy: number, r: number) =>
  `M${n(cx - r)} ${n(cy)}a${n(r)} ${n(r)} 0 1 0 ${n(2 * r)} 0a${n(r)} ${n(r)} 0 1 0 ${n(-2 * r)} 0Z`;

/** Ellipse en chemin, tournée de `deg` degrés autour de son centre. */
function ellipse(cx: number, cy: number, rx: number, ry: number, deg = 0) {
  const a = (deg * Math.PI) / 180;
  const dx = rx * Math.cos(a);
  const dy = rx * Math.sin(a);
  const arc = `A${n(rx)} ${n(ry)} ${n(deg)} 1 0`;
  return `M${n(cx - dx)} ${n(cy - dy)}${arc} ${n(cx + dx)} ${n(cy + dy)}${arc} ${n(cx - dx)} ${n(cy - dy)}Z`;
}

/** Rectangle arrondi en chemin. */
const roundRect = (x: number, y: number, w: number, h: number, r: number) =>
  `M${x + r} ${y}H${x + w - r}A${r} ${r} 0 0 1 ${x + w - r} ${y + h}H${x + r}A${r} ${r} 0 0 1 ${x + r} ${y}Z`;

/** Feuille en amande : longueur `l`, largeur `w`, tournée de `deg` degrés. */
function leaf(cx: number, cy: number, l: number, w: number, deg: number) {
  const a = (deg * Math.PI) / 180;
  const [ux, uy] = [Math.cos(a), Math.sin(a)];
  const [px, py] = [-uy, ux];
  const tip = (s: number) => `${n(cx + ux * s * (l / 2))} ${n(cy + uy * s * (l / 2))}`;
  const side = (s: number) => `${n(cx + px * s * w)} ${n(cy + py * s * w)}`;
  return `M${tip(-1)}Q${side(1)} ${tip(1)}Q${side(-1)} ${tip(-1)}Z`;
}

/** Bande d'un cône de sommet `(cx, top)` et de base `half` × 2 en `bottom`, entre `y1` et `y2`. */
function coneBand(cx: number, top: number, bottom: number, half: number, y1: number, y2: number) {
  const w = (y: number) => (half * (y - top)) / (bottom - top);
  return `M${n(cx - w(y1))} ${y1}H${n(cx + w(y1))}L${n(cx + w(y2))} ${y2}H${n(cx - w(y2))}Z`;
}

/** Fleur à cinq pétales et son cœur. */
function blossom(cx: number, cy: number, size: number): AccessoryPart[] {
  const petals = Array.from({ length: 5 }, (_, i) => {
    const a = ((i * 72 - 90) * Math.PI) / 180;
    return {
      d: circle(cx + Math.cos(a) * size, cy + Math.sin(a) * size, size * 0.95),
      tone: 'petal' as const,
    };
  });
  return [...petals, { d: circle(cx, cy, size * 0.62), tone: 'petal-heart' }];
}

/** Accessoire de chaque occasion, parties dans l'ordre du dessin. */
export const ACCESSORIES: Record<Occasion, readonly AccessoryPart[]> = {
  // Bonnet du Père Noël : cône rouge, bord et pompon blancs.
  christmas: [
    { d: 'M6 26C8 14 16 5 27 4C33 4 36 8 35 14C31 10 27 11 25 15L33 26Z', tone: 'red' },
    { d: roundRect(3, 23, 32, 8, 4), tone: 'fur' },
    { d: circle(35, 16, 4.2), tone: 'fur' },
  ],
  // Chapeau de fête : cône doré rayé, liseré et pompon.
  newYear: [
    { d: 'M9 31L20 3L31 31Z', tone: 'gold' },
    { d: coneBand(20, 3, 31, 11, 11, 15), tone: 'party' },
    { d: coneBand(20, 3, 31, 11, 20, 24), tone: 'party' },
    { d: ellipse(20, 31, 12, 2.6), tone: 'party' },
    { d: circle(20, 3.4, 3.4), tone: 'fur' },
  ],
  // Oreilles de lapin sur un serre-tête.
  easter: [
    { d: ellipse(13, 15, 14, 5, 76), tone: 'fur' },
    { d: ellipse(27, 15, 14, 5, 104), tone: 'fur' },
    { d: ellipse(13.3, 16, 9.5, 2.3, 76), tone: 'pink' },
    { d: ellipse(26.7, 16, 9.5, 2.3, 104), tone: 'pink' },
    { d: 'M4 31Q20 23 36 31L36 33.6Q20 25.6 4 33.6Z', tone: 'pink' },
  ],
  // Bonnet de laine : calotte rayée, bord côtelé, pompon.
  winter: [
    { d: 'M6 26C6 13 12 7 20 7C28 7 34 13 34 26Z', tone: 'wool' },
    { d: 'M8.2 16.5H31.8L32.9 20H7.1Z', tone: 'wool-band' },
    { d: roundRect(4, 23, 32, 8, 3), tone: 'wool-band' },
    { d: circle(20, 5.5, 4.6), tone: 'fur' },
  ],
  // Couronne de fleurs : trois fleurs et deux feuilles.
  spring: [
    { d: leaf(14, 29, 9, 2.4, -12), tone: 'leaf' },
    { d: leaf(26, 29, 9, 2.4, 12), tone: 'leaf' },
    ...blossom(8, 25, 3.3),
    ...blossom(32, 25, 3.3),
    ...blossom(20, 19, 3.9),
  ],
  // Chapeau de paille : large bord, calotte, ruban.
  summer: [
    { d: ellipse(20, 29, 19.5, 5), tone: 'straw' },
    { d: ellipse(20, 29.6, 12.5, 2.2), tone: 'straw-shade' },
    { d: 'M9 29C9 18 13 13 20 13C27 13 31 18 31 29Z', tone: 'straw' },
    { d: 'M9.3 23.5C13 25.4 27 25.4 30.7 23.5L31 27.4C27 29.3 13 29.3 9 27.4Z', tone: 'ribbon' },
  ],
  // Béret, une feuille morte tombée dessus.
  autumn: [
    {
      d: 'M3 25C3 16 13 11 22 11C31 11 38 16 37 23C36 27 27 28 19 28C11 28 3 28 3 25Z',
      tone: 'beret',
    },
    {
      d: 'M5 25.4C10 28.4 28 28.4 35.3 24.4L35.6 26.8C28 30.6 10 30.6 4.6 27.6Z',
      tone: 'beret-band',
    },
    { d: 'M20.6 11.6L21.4 7.2L23.4 7.4L22.9 11.7Z', tone: 'beret' },
    { d: leaf(30, 15.5, 13, 3.8, -35), tone: 'leaf-gold' },
    { d: leaf(25.5, 13, 9, 2.6, -95), tone: 'leaf-warm' },
  ],
};

/** Toutes les teintes utilisées : chacune doit avoir sa variable dans le thème. */
export const ACCESSORY_TONES: readonly AccessoryTone[] = [
  ...new Set(Object.values(ACCESSORIES).flatMap((parts) => parts.map((part) => part.tone))),
];
