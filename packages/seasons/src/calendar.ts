// Calendrier des saisons et des fêtes : l'occasion à montrer un jour donné (Noël, Nouvel An,
// Pâques, sinon la saison) et les vœux du jour. Logique pure, toujours en date locale, testée
// (calendar.test.ts).
//
// Repris de Datanuki 6a39788 `src/lib/festive.ts` (`seasonGreeting`, `hatSeason`, `dayKey`) ;
// différences : occasions de toute l'année (Pâques, saisons astronomiques), hémisphère sud,
// calendrier orthodoxe (Noël le 7 janvier, Pâques julienne).

export type Holiday = 'christmas' | 'newYear' | 'easter';
export type Season = 'winter' | 'spring' | 'summer' | 'autumn';
/** Ce que montrent les applications : une fête, sinon la saison. */
export type Occasion = Holiday | Season;

/** Toutes les occasions, dans l'ordre où les proposer (fêtes, puis saisons de l'année). */
export const OCCASIONS: readonly Occasion[] = [
  'christmas',
  'newYear',
  'easter',
  'winter',
  'spring',
  'summer',
  'autumn',
];

export const isOccasion = (value: unknown): value is Occasion =>
  OCCASIONS.includes(value as Occasion);

/** Hémisphère : au sud, les saisons sont inversées (les fêtes gardent leurs dates). */
export type Hemisphere = 'north' | 'south';
/**
 * Calendrier des fêtes : occidental (grégorien), ou orthodoxe (Noël le 7 janvier, Pâques
 * calculée dans le calendrier julien).
 */
export type FeastCalendar = 'western' | 'orthodox';

export interface CalendarOptions {
  hemisphere?: Hemisphere;
  calendar?: FeastCalendar;
}

/* ── Jours ──────────────────────────────────────────────────────────────────── */

/** Jour local `AAAA-MM-JJ` (les vœux ne s'affichent qu'une fois par jour). */
export const dayKey = (date: Date) =>
  `${date.getFullYear()}-${String(date.getMonth() + 1).padStart(2, '0')}-${String(date.getDate()).padStart(2, '0')}`;

/** Numéro du jour local (AAAAMMJJ), pour comparer deux jours sans les heures. */
const dayNumber = (date: Date) =>
  date.getFullYear() * 10_000 + (date.getMonth() + 1) * 100 + date.getDate();

/** Écart en jours entre deux dates locales (heures ignorées, changements d'heure compris). */
function daysBetween(from: Date, to: Date): number {
  const a = Date.UTC(from.getFullYear(), from.getMonth(), from.getDate());
  const b = Date.UTC(to.getFullYear(), to.getMonth(), to.getDate());
  return Math.round((b - a) / 86_400_000);
}

/** Millisecondes jusqu'au prochain minuit local : l'occasion peut changer à ce moment-là. */
export function msUntilTomorrow(date: Date): number {
  const tomorrow = new Date(date.getFullYear(), date.getMonth(), date.getDate() + 1);
  return tomorrow.getTime() - date.getTime();
}

/* ── Pâques ─────────────────────────────────────────────────────────────────── */

/**
 * Dimanche de Pâques d'une année, à minuit local, daté dans le calendrier grégorien.
 * Occidentale : algorithme anonyme grégorien (Meeus, Jones, Butcher). Orthodoxe : algorithme
 * julien de Meeus, puis conversion en grégorien (13 jours de 1900 à 2099).
 */
export function easterSunday(year: number, calendar: FeastCalendar = 'western'): Date {
  if (calendar === 'orthodox') {
    const a = year % 4;
    const b = year % 7;
    const c = year % 19;
    const d = (19 * c + 15) % 30;
    const e = (2 * a + 4 * b - d + 34) % 7;
    const month = Math.floor((d + e + 114) / 31);
    const day = ((d + e + 114) % 31) + 1;
    const shift = Math.floor(year / 100) - Math.floor(year / 400) - 2;
    return new Date(year, month - 1, day + shift);
  }
  const a = year % 19;
  const b = Math.floor(year / 100);
  const c = year % 100;
  const d = Math.floor(b / 4);
  const e = b % 4;
  const f = Math.floor((b + 8) / 25);
  const g = Math.floor((b - f + 1) / 3);
  const h = (19 * a + b - d - g + 15) % 30;
  const i = Math.floor(c / 4);
  const k = c % 4;
  const l = (32 + 2 * e + 2 * i - h - k) % 7;
  const m = Math.floor((a + 11 * h + 22 * l) / 451);
  const month = Math.floor((h + l - 7 * m + 114) / 31);
  const day = ((h + l - 7 * m + 114) % 31) + 1;
  return new Date(year, month - 1, day);
}

/* ── Équinoxes et solstices ─────────────────────────────────────────────────── */

/**
 * Termes périodiques de Meeus (Astronomical Algorithms, table 27.C) : amplitude, phase et
 * vitesse (degrés). Ils corrigent l'instant moyen de quelques minutes.
 */
const PERIODIC: readonly (readonly [number, number, number])[] = [
  [485, 324.96, 1934.136],
  [203, 337.23, 32964.467],
  [199, 342.08, 20.186],
  [182, 27.85, 445267.112],
  [156, 73.14, 45036.886],
  [136, 171.52, 22518.443],
  [77, 222.54, 65928.934],
  [74, 296.72, 3034.906],
  [70, 243.58, 9037.513],
  [58, 119.81, 33718.147],
  [52, 297.17, 150.678],
  [50, 21.02, 2281.226],
  [45, 247.54, 29929.562],
  [44, 325.15, 31555.956],
  [29, 60.93, 4443.417],
  [18, 155.12, 67555.328],
  [17, 288.79, 4562.452],
  [16, 198.04, 62894.029],
  [14, 199.76, 31436.921],
  [12, 95.39, 14577.848],
  [12, 287.11, 31931.756],
  [12, 320.81, 34777.259],
  [9, 227.73, 1222.114],
  [8, 15.45, 16859.074],
];

/** Instants moyens (jour julien des éphémérides) de 1000 à 3000 (Meeus, table 27.B). */
const MEAN: readonly (readonly number[])[] = [
  [2451623.80984, 365242.37404, 0.05169, -0.00411, -0.00057],
  [2451716.56767, 365241.62603, 0.00325, 0.00888, -0.0003],
  [2451810.21715, 365242.01767, -0.11575, 0.00337, 0.00078],
  [2451900.05952, 365242.74049, -0.06223, -0.00823, 0.00032],
];

/** Écart entre le temps terrestre et le temps universel dans les années 2020 (s). */
const DELTA_T = 69;

const rad = (deg: number) => (deg * Math.PI) / 180;

/**
 * Instants de l'équinoxe de mars, du solstice de juin, de l'équinoxe de septembre et du solstice
 * de décembre d'une année (Meeus, chapitre 27 : à une minute près). Le jour local de chacun
 * ouvre une saison.
 */
export function solsticesAndEquinoxes(year: number): [Date, Date, Date, Date] {
  const y = (year - 2000) / 1000;
  return MEAN.map((c) => {
    const jde0 = c[0] + c[1] * y + c[2] * y ** 2 + c[3] * y ** 3 + c[4] * y ** 4;
    const t = (jde0 - 2451545) / 36525;
    const w = rad(35999.373 * t - 2.47);
    const dl = 1 + 0.0334 * Math.cos(w) + 0.0007 * Math.cos(2 * w);
    const s = PERIODIC.reduce((sum, [a, b, v]) => sum + a * Math.cos(rad(b + v * t)), 0);
    const jde = jde0 + (0.00001 * s) / dl;
    return new Date((jde - 2440587.5) * 86_400_000 - DELTA_T * 1000);
  }) as [Date, Date, Date, Date];
}

/** Jours locaux d'ouverture des saisons, gardés par année (le calcul est refait rarement). */
const seasonStarts = new Map<number, number[]>();
function startsOf(year: number): number[] {
  let starts = seasonStarts.get(year);
  if (!starts) {
    starts = solsticesAndEquinoxes(year).map(dayNumber);
    seasonStarts.set(year, starts);
  }
  return starts;
}

/** Saisons de l'hémisphère nord ouvertes par mars, juin, septembre et décembre. */
const NORTH: readonly Season[] = ['spring', 'summer', 'autumn', 'winter'];
const OPPOSITE: Record<Season, Season> = {
  spring: 'autumn',
  summer: 'winter',
  autumn: 'spring',
  winter: 'summer',
};

/** Saison astronomique d'une date locale, dans un hémisphère. */
export function seasonOn(date: Date, hemisphere: Hemisphere = 'north'): Season {
  const today = dayNumber(date);
  const starts = startsOf(date.getFullYear());
  let season: Season = 'winter';
  starts.forEach((start, i) => {
    if (today >= start) season = NORTH[i];
  });
  return hemisphere === 'south' ? OPPOSITE[season] : season;
}

/** Saison qui s'ouvre ce jour-là (équinoxe ou solstice), sinon `null`. */
export function seasonStartOn(date: Date, hemisphere: Hemisphere = 'north'): Season | null {
  const i = startsOf(date.getFullYear()).indexOf(dayNumber(date));
  if (i < 0) return null;
  return hemisphere === 'south' ? OPPOSITE[NORTH[i]] : NORTH[i];
}

/* ── Fêtes ──────────────────────────────────────────────────────────────────── */

/** Pâques : du dimanche des Rameaux (−7) au lundi de Pâques (+1). */
const EASTER_FROM = -7;
const EASTER_TO = 1;

/**
 * Fête en cours (date locale), sinon `null` :
 * - Nouvel An du 30 décembre au 2 janvier ;
 * - Noël du 1er au 29 décembre (orthodoxe : jusqu'au 8 janvier, Noël tombant le 7) ;
 * - Pâques du dimanche des Rameaux au lundi de Pâques.
 */
export function holidayOn(date: Date, options: CalendarOptions = {}): Holiday | null {
  const month = date.getMonth();
  const day = date.getDate();
  if ((month === 11 && day >= 30) || (month === 0 && day <= 2)) return 'newYear';
  if (month === 11) return 'christmas';
  if (options.calendar === 'orthodox' && month === 0 && day <= 8) return 'christmas';
  if (month >= 2 && month <= 4) {
    const fromEaster = daysBetween(easterSunday(date.getFullYear(), options.calendar), date);
    if (fromEaster >= EASTER_FROM && fromEaster <= EASTER_TO) return 'easter';
  }
  return null;
}

/** Occasion du jour : la fête en cours, sinon la saison. */
export function occasionOn(date: Date, options: CalendarOptions = {}): Occasion {
  return holidayOn(date, options) ?? seasonOn(date, options.hemisphere);
}

/**
 * Vœux du jour (date locale), sinon `null` : Noël du 24 au 26 décembre (orthodoxe : du 6 au
 * 8 janvier), Nouvel An le 31 décembre et le 1er janvier, dimanche et lundi de Pâques, premier
 * jour de chaque saison.
 */
export function greetingOn(date: Date, options: CalendarOptions = {}): Occasion | null {
  const month = date.getMonth();
  const day = date.getDate();
  if ((month === 11 && day === 31) || (month === 0 && day === 1)) return 'newYear';
  const christmas =
    options.calendar === 'orthodox'
      ? month === 0 && day >= 6 && day <= 8
      : month === 11 && day >= 24 && day <= 26;
  if (christmas) return 'christmas';
  const fromEaster = daysBetween(easterSunday(date.getFullYear(), options.calendar), date);
  if (fromEaster === 0 || fromEaster === 1) return 'easter';
  return seasonStartOn(date, options.hemisphere);
}
