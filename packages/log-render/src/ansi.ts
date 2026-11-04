// Couleurs ANSI des sorties de terminal (npm, Angular CLI, `tsc --pretty`, `dotnet build`…),
// même lecture que le moteur (`crates/bestiaire-logparse/src/ansi.rs`) : SGR 16 couleurs,
// 256 couleurs (`38;5;n`), 24 bits (`38;2;r;g;b`, aussi avec `:`), gras, atténué, italique,
// souligné ; les autres séquences (curseur, effacement, titres et liens OSC) sont retirées.
//
// Les 16 couleurs de base suivent le thème (`--ansi-black` … `--ansi-bright-white`, classes
// `ansi-fg-N` / `ansi-bg-N` de `log-render.css`) ; les autres sont des couleurs du contenu
// (choisies par le programme), rendues telles quelles en style en ligne.

import type { CSSProperties } from 'react';

/** Couleur : index de la palette (0 à 255) ou `#rrggbb`. */
export type AnsiColor = number | string;

/** Plage stylée `[start, end)` en unités UTF-16 du texte sans séquences. */
export interface AnsiSpan {
  start: number;
  end: number;
  fg?: AnsiColor;
  bg?: AnsiColor;
  bold?: boolean;
  dim?: boolean;
  italic?: boolean;
  underline?: boolean;
}

type Style = Omit<AnsiSpan, 'start' | 'end'>;

// Séquence : CSI (`ESC [ paramètres final`), OSC (`ESC ] … BEL` ou `ESC ] … ESC \`), ou
// ESC suivi d'un caractère. Échappements (caractères de contrôle) voulus.
// eslint-disable-next-line no-control-regex
const SEQUENCE = /\x1b(?:\[([0-9;:?<=>]*)([@-~])|\][^\x07\x1b]*(?:\x07|\x1b\\)?|[\s\S]?)/g;

const hex = (n: number) => Math.min(255, n).toString(16).padStart(2, '0');

/** Applique les paramètres d'une séquence SGR (`ESC [ params m`). */
function applySgr(style: Style, params: string): Style {
  let next: Style = { ...style };
  const groups = params.split(';');
  const number = (p: string | undefined) => Number.parseInt(p ?? '', 10) || 0;
  for (let i = 0; i < groups.length; i++) {
    // Forme à deux-points (`38:5:n`, `38:2::r:g:b`) : la couleur est dans le groupe.
    const parts = groups[i].split(':');
    const code = number(parts[0]);
    if (code === 0) next = {};
    else if (code === 1) next.bold = true;
    else if (code === 2) next.dim = true;
    else if (code === 3) next.italic = true;
    else if (code === 4) next.underline = true;
    else if (code === 21 || code === 22) {
      delete next.bold;
      delete next.dim;
    } else if (code === 23) delete next.italic;
    else if (code === 24) delete next.underline;
    else if (code >= 30 && code <= 37) next.fg = code - 30;
    else if (code === 39) delete next.fg;
    else if (code >= 40 && code <= 47) next.bg = code - 40;
    else if (code === 49) delete next.bg;
    else if (code >= 90 && code <= 97) next.fg = code - 90 + 8;
    else if (code >= 100 && code <= 107) next.bg = code - 100 + 8;
    else if (code === 38 || code === 48) {
      const sub = parts.slice(1).map(number);
      const take = (k: number) => (sub.length > 0 ? (sub[k] ?? 0) : number(groups[++i]));
      let color: AnsiColor | undefined;
      const mode = take(0);
      if (mode === 5) color = Math.min(255, take(1));
      else if (mode === 2) {
        // `38:2:cs:r:g:b` : l'espace de couleurs (souvent vide) est sauté.
        const skip = sub.length >= 5 ? 1 : 0;
        const [r, g, b] = [take(1 + skip), take(2 + skip), take(3 + skip)];
        color = `#${hex(r)}${hex(g)}${hex(b)}`;
      }
      const key = code === 38 ? 'fg' : 'bg';
      if (color === undefined) delete next[key];
      else next[key] = color;
    }
  }
  return next;
}

const isPlain = (style: Style) => Object.keys(style).length === 0;

const sameStyle = (a: Style, b: Style) =>
  a.fg === b.fg &&
  a.bg === b.bg &&
  !!a.bold === !!b.bold &&
  !!a.dim === !!b.dim &&
  !!a.italic === !!b.italic &&
  !!a.underline === !!b.underline;

/**
 * Texte sans ses séquences d'échappement et ses plages stylées (sans les plages sans style ;
 * deux plages voisines de même style sont réunies).
 */
export function ansiToSpans(input: string): { text: string; spans: AnsiSpan[] } {
  if (!input.includes('\x1b')) return { text: input, spans: [] };
  let text = '';
  const spans: AnsiSpan[] = [];
  let style: Style = {};
  const push = (part: string) => {
    if (!part) return;
    const start = text.length;
    text += part;
    if (isPlain(style)) return;
    const last = spans[spans.length - 1];
    if (last && last.end === start && sameStyle(last, style)) last.end = text.length;
    else spans.push({ start, end: text.length, ...style });
  };
  let pos = 0;
  SEQUENCE.lastIndex = 0;
  for (let m = SEQUENCE.exec(input); m; m = SEQUENCE.exec(input)) {
    push(input.slice(pos, m.index));
    if (m[2] === 'm') style = applySgr(style, m[1]);
    pos = m.index + m[0].length;
  }
  push(input.slice(pos));
  return { text, spans };
}

/** Texte sans ses séquences d'échappement. */
export const stripAnsi = (input: string) => ansiToSpans(input).text;

const CUBE = [0, 95, 135, 175, 215, 255];

/** Couleur CSS d'un index de la palette 256 couleurs au-delà des 16 couleurs du thème. */
export function paletteColor(index: number): string {
  if (index >= 232) {
    const gray = 8 + 10 * (index - 232);
    return `rgb(${gray}, ${gray}, ${gray})`;
  }
  const i = index - 16;
  return `rgb(${CUBE[Math.floor(i / 36)]}, ${CUBE[Math.floor(i / 6) % 6]}, ${CUBE[i % 6]})`;
}

/** Classes (`ansi-fg-1`, `ansi-bold`…) et style en ligne (couleurs du contenu) d'une plage. */
export function ansiClassAndStyle(span: Style): { className: string; style?: CSSProperties } {
  const classes: string[] = [];
  const style: CSSProperties = {};
  const color = (value: AnsiColor | undefined, prefix: 'fg' | 'bg') => {
    if (value === undefined) return;
    if (typeof value === 'number' && value < 16) classes.push(`ansi-${prefix}-${value}`);
    else {
      const css = typeof value === 'number' ? paletteColor(value) : value;
      if (prefix === 'fg') style.color = css;
      else style.backgroundColor = css;
    }
  };
  color(span.fg, 'fg');
  color(span.bg, 'bg');
  if (span.bold) classes.push('ansi-bold');
  if (span.dim) classes.push('ansi-dim');
  if (span.italic) classes.push('ansi-italic');
  if (span.underline) classes.push('ansi-underline');
  return { className: classes.join(' '), style: Object.keys(style).length ? style : undefined };
}
