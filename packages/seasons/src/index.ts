// Saisons et fêtes de la suite Bestiaire (docs/KIT.md) : l'occasion du jour (Noël, Nouvel An,
// Pâques, sinon la saison), son ciel animé, l'accessoire du logo et quelques surprises. Repris
// du thème des fêtes de Datanuki. L'application garde ses réglages, ses textes traduits et ses
// couleurs (variables `--season-*` de son thème) ; mise en forme : `seasons.css`.

export {
  ACCESSORIES,
  ACCESSORY_HEIGHT,
  ACCESSORY_TONES,
  ACCESSORY_WIDTH,
  type AccessoryPart,
  type AccessoryTone,
} from './accessories';
export {
  dayKey,
  easterSunday,
  greetingOn,
  holidayOn,
  isOccasion,
  msUntilTomorrow,
  OCCASIONS,
  occasionOn,
  seasonOn,
  seasonStartOn,
  solsticesAndEquinoxes,
  type CalendarOptions,
  type FeastCalendar,
  type Hemisphere,
  type Holiday,
  type Occasion,
  type Season,
} from './calendar';
export { SeasonalAccessory } from './SeasonalAccessory';
export { SeasonalSky, type SeasonalSkyProps } from './SeasonalSky';
export {
  BURST_FACTOR,
  BURST_MS,
  PASSER_MS,
  SKIES,
  particleCount,
  passerPosition,
  type ParticleKind,
  type PasserKind,
  type SkyStyle,
} from './sky';
export { KONAMI, konamiNext, LOGO_CLICKS, logoClick } from './surprises';
