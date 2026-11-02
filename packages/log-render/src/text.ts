// Découpage des résultats de recherche et mise en forme des nombres et des durées, repris de
// Loginu (`src/lib/text.ts`, 0239938) sans dépendance à ses traductions : la langue (`locale`)
// et les unités traduites sont passées par l'application.

import type { Range16 } from './types';

export interface Segment {
  text: string;
  hit: boolean;
}

/** Découpe un texte selon des plages de surlignage (triées, sans chevauchement). */
export function splitHighlights(text: string, ranges: Range16[] | undefined): Segment[] {
  if (!ranges || ranges.length === 0) return [{ text, hit: false }];
  const segments: Segment[] = [];
  let pos = 0;
  for (const [start, end] of ranges) {
    if (start >= text.length) break;
    if (start > pos) segments.push({ text: text.slice(pos, start), hit: false });
    segments.push({ text: text.slice(Math.max(start, pos), end), hit: true });
    pos = Math.max(pos, end);
  }
  if (pos < text.length) segments.push({ text: text.slice(pos), hit: false });
  return segments;
}

export const formatCount = (n: number, locale: string) => n.toLocaleString(locale);

/** Taille lisible ; `units` : octets, Kio, Mio… dans la langue de l'application. */
export function formatBytes(bytes: number, units: string[], locale: string) {
  let value = bytes;
  let unit = 0;
  while (value >= 1024 && unit < units.length - 1) {
    value /= 1024;
    unit++;
  }
  const digits = unit === 0 ? 0 : 1;
  const number = value.toLocaleString(locale, {
    minimumFractionDigits: digits,
    maximumFractionDigits: digits,
  });
  return `${number} ${units[unit]}`;
}

/**
 * Durée lisible, avec ses deux plus grandes unités : « 3 h 12 min », « 42 s ». `units` : jours,
 * heures, minutes, secondes, dans la langue de l'application.
 */
export function formatDuration(ms: number, units: string[], locale: string) {
  const sizes = [86_400_000, 3_600_000, 60_000, 1_000];
  const seconds = Math.max(0, Math.round(ms / 1000)) * 1000;
  const first = sizes.findIndex((size) => seconds >= size);
  if (first < 0) return `0 ${units[3]}`;
  const parts = [first, first + 1]
    .filter((i) => i < sizes.length)
    .map((i) => Math.floor((seconds % (sizes[i - 1] ?? Infinity)) / sizes[i]))
    .map((n, k) => (n > 0 ? `${n.toLocaleString(locale)} ${units[first + k]}` : ''));
  return parts.filter(Boolean).join(' ');
}

/**
 * Décalage signé entre deux évènements : « +350 ms », « −2,4 s », « +3 min 5 s »
 * (au-delà d'une minute, comme `formatDuration`, avec ses `units`).
 */
export function formatOffset(ms: number, locale: string, units: string[] = ['d', 'h', 'min', 's']) {
  if (ms === 0) return '0';
  const sign = ms > 0 ? '+' : '−';
  const abs = Math.abs(ms);
  if (abs < 1_000) return `${sign}${abs.toLocaleString(locale)} ms`;
  if (abs < 60_000) {
    const seconds = (abs / 1000).toLocaleString(locale, {
      maximumFractionDigits: abs < 10_000 ? 2 : 1,
    });
    return `${sign}${seconds} s`;
  }
  return `${sign}${formatDuration(abs, units, locale)}`;
}

/** Part d'un total, en pourcentage : « 12,5 % ». */
export const formatPercent = (part: number, total: number, locale: string) =>
  (total > 0 ? part / total : 0).toLocaleString(locale, {
    style: 'percent',
    maximumFractionDigits: total > 0 && part / total < 0.1 ? 1 : 0,
  });
