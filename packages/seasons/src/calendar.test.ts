import { describe, expect, it } from 'vitest';
import {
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
} from './calendar';

/** Date locale (mois de 1 à 12). */
const day = (year: number, month: number, date: number, hour = 12) =>
  new Date(year, month - 1, date, hour);

/** Jour local d'un instant (les tests passent dans n'importe quel fuseau). */
const localDay = (instant: Date) =>
  new Date(instant.getFullYear(), instant.getMonth(), instant.getDate(), 12);

describe('calendrier des saisons', () => {
  it('Pâques occidentale et orthodoxe, aux dates connues', () => {
    const cases: [number, string, string][] = [
      [2019, '2019-04-21', '2019-04-28'],
      [2023, '2023-04-09', '2023-04-16'],
      [2024, '2024-03-31', '2024-05-05'],
      [2025, '2025-04-20', '2025-04-20'],
      [2026, '2026-04-05', '2026-04-12'],
      [2027, '2027-03-28', '2027-05-02'],
      [2038, '2038-04-25', '2038-04-25'],
    ];
    for (const [year, western, orthodox] of cases) {
      expect(dayKey(easterSunday(year)), `${year}`).toBe(western);
      expect(dayKey(easterSunday(year, 'orthodox')), `${year} orthodoxe`).toBe(orthodox);
    }
  });

  it('équinoxes et solstices à quelques minutes près', () => {
    const known: Record<number, string[]> = {
      2024: ['2024-03-20T03:06Z', '2024-06-20T20:51Z', '2024-09-22T12:44Z', '2024-12-21T09:20Z'],
      2025: ['2025-03-20T09:01Z', '2025-06-21T02:42Z', '2025-09-22T18:19Z', '2025-12-21T15:03Z'],
      2026: ['2026-03-20T14:46Z', '2026-06-21T08:24Z', '2026-09-23T00:05Z', '2026-12-21T20:50Z'],
    };
    for (const [year, instants] of Object.entries(known)) {
      const computed = solsticesAndEquinoxes(Number(year));
      instants.forEach((iso, i) => {
        const gap = Math.abs(computed[i].getTime() - new Date(iso).getTime());
        expect(gap, `${year} n° ${i}`).toBeLessThan(3 * 60_000);
      });
    }
  });

  it('saison du jour, et inversée dans l’hémisphère sud', () => {
    expect(seasonOn(day(2026, 1, 15))).toBe('winter');
    expect(seasonOn(day(2026, 5, 1))).toBe('spring');
    expect(seasonOn(day(2026, 7, 14))).toBe('summer');
    expect(seasonOn(day(2026, 10, 31))).toBe('autumn');
    expect(seasonOn(day(2026, 12, 31))).toBe('winter');
    expect(seasonOn(day(2026, 1, 15), 'south')).toBe('summer');
    expect(seasonOn(day(2026, 7, 14), 'south')).toBe('winter');
  });

  it('une saison s’ouvre le jour local de son équinoxe ou de son solstice', () => {
    const [march, june, september, december] = solsticesAndEquinoxes(2026).map(localDay);
    expect(seasonStartOn(march)).toBe('spring');
    expect(seasonOn(march)).toBe('spring');
    expect(seasonOn(new Date(march.getTime() - 86_400_000))).toBe('winter');
    expect(seasonStartOn(june)).toBe('summer');
    expect(seasonStartOn(september)).toBe('autumn');
    expect(seasonStartOn(december)).toBe('winter');
    expect(seasonStartOn(september, 'south')).toBe('spring');
    expect(seasonStartOn(day(2026, 8, 1))).toBeNull();
  });

  it('fêtes : Noël, Nouvel An, Pâques du dimanche des Rameaux au lundi', () => {
    expect(holidayOn(day(2026, 11, 30))).toBeNull();
    expect(holidayOn(day(2026, 12, 1))).toBe('christmas');
    expect(holidayOn(day(2026, 12, 29))).toBe('christmas');
    expect(holidayOn(day(2026, 12, 30))).toBe('newYear');
    expect(holidayOn(day(2027, 1, 2))).toBe('newYear');
    expect(holidayOn(day(2027, 1, 3))).toBeNull();
    // Pâques 2026 : le 5 avril.
    expect(holidayOn(day(2026, 3, 28))).toBeNull();
    expect(holidayOn(day(2026, 3, 29))).toBe('easter');
    expect(holidayOn(day(2026, 4, 6))).toBe('easter');
    expect(holidayOn(day(2026, 4, 7))).toBeNull();
    // Orthodoxe : Noël le 7 janvier, Pâques le 12 avril 2026.
    const orthodox = { calendar: 'orthodox' } as const;
    expect(holidayOn(day(2027, 1, 7), orthodox)).toBe('christmas');
    expect(holidayOn(day(2027, 1, 9), orthodox)).toBeNull();
    expect(holidayOn(day(2026, 4, 13), orthodox)).toBe('easter');
    expect(holidayOn(day(2026, 3, 30), orthodox)).toBeNull();
  });

  it('occasion du jour : la fête, sinon la saison', () => {
    expect(occasionOn(day(2026, 12, 21))).toBe('christmas');
    expect(occasionOn(day(2026, 1, 1))).toBe('newYear');
    expect(occasionOn(day(2026, 4, 5))).toBe('easter');
    expect(occasionOn(day(2026, 1, 20))).toBe('winter');
    expect(occasionOn(day(2026, 5, 20))).toBe('spring');
    expect(occasionOn(day(2026, 8, 15))).toBe('summer');
    expect(occasionOn(day(2026, 11, 2))).toBe('autumn');
    expect(occasionOn(day(2026, 1, 20), { hemisphere: 'south' })).toBe('summer');
    for (const occasion of OCCASIONS) expect(isOccasion(occasion)).toBe(true);
    expect(isOccasion('halloween')).toBe(false);
  });

  it('vœux du jour', () => {
    expect(greetingOn(day(2026, 12, 23))).toBeNull();
    expect(greetingOn(day(2026, 12, 24))).toBe('christmas');
    expect(greetingOn(day(2026, 12, 26))).toBe('christmas');
    expect(greetingOn(day(2026, 12, 31))).toBe('newYear');
    expect(greetingOn(day(2027, 1, 1))).toBe('newYear');
    expect(greetingOn(day(2026, 4, 5))).toBe('easter');
    expect(greetingOn(day(2026, 4, 6))).toBe('easter');
    expect(greetingOn(day(2026, 4, 4))).toBeNull();
    expect(greetingOn(localDay(solsticesAndEquinoxes(2026)[1]))).toBe('summer');
    const orthodox = { calendar: 'orthodox' } as const;
    expect(greetingOn(day(2026, 12, 25), orthodox)).toBeNull();
    expect(greetingOn(day(2027, 1, 7), orthodox)).toBe('christmas');
    expect(greetingOn(day(2026, 4, 12), orthodox)).toBe('easter');
  });

  it('jour local et attente jusqu’à minuit', () => {
    expect(dayKey(day(2026, 3, 9))).toBe('2026-03-09');
    expect(msUntilTomorrow(day(2026, 3, 9, 23))).toBe(3_600_000);
    expect(msUntilTomorrow(new Date(2026, 2, 9, 0, 0, 0, 0))).toBeGreaterThan(22 * 3_600_000);
  });
});
