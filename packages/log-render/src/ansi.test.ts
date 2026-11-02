import { describe, expect, it } from 'vitest';
import { ansiClassAndStyle, ansiToSpans, paletteColor, stripAnsi } from './ansi';

describe('couleurs ANSI', () => {
  it('retire les séquences et garde les couleurs, comme le moteur', () => {
    const { text, spans } = ansiToSpans(
      '\x1b[1;31merror\x1b[0m TS2322: \x1b[96msrc/a.ts\x1b[39m fin',
    );
    expect(text).toBe('error TS2322: src/a.ts fin');
    expect(spans).toEqual([
      { start: 0, end: 5, fg: 1, bold: true },
      { start: 14, end: 22, fg: 14 },
    ]);
    expect(stripAnsi('\x1b[2K\x1b[1Gprêt')).toBe('prêt');
    expect(ansiToSpans('sans couleur')).toEqual({ text: 'sans couleur', spans: [] });
  });

  it('lit les 256 couleurs, les couleurs 24 bits et les styles', () => {
    const { text, spans } = ansiToSpans(
      '\x1b[38;5;208;48;2;10;20;30;3;4mx\x1b[23;24my\x1b[38:2::1:2:3mz',
    );
    expect(text).toBe('xyz');
    expect(spans[0]).toEqual({
      start: 0,
      end: 1,
      fg: 208,
      bg: '#0a141e',
      italic: true,
      underline: true,
    });
    expect(spans[1]).toEqual({ start: 1, end: 2, fg: 208, bg: '#0a141e' });
    expect(spans[2]).toEqual({ start: 2, end: 3, fg: '#010203', bg: '#0a141e' });
  });

  it('saute les liens OSC et réunit les plages voisines', () => {
    const { text, spans } = ansiToSpans(
      '\x1b]8;;https://x\x07lien\x1b]8;;\x1b\\ \x1b[32ma\x1b[32mb\x1b[m',
    );
    expect(text).toBe('lien ab');
    expect(spans).toEqual([{ start: 5, end: 7, fg: 2 }]);
  });

  it('compte en unités UTF-16, comme les chaînes JavaScript', () => {
    expect(ansiToSpans('é🚀\x1b[31mrouge\x1b[0m').spans).toEqual([{ start: 3, end: 8, fg: 1 }]);
  });

  it('donne une classe du thème pour les 16 couleurs, un style en ligne au-delà', () => {
    expect(ansiClassAndStyle({ fg: 9, bg: 0, bold: true })).toEqual({
      className: 'ansi-fg-9 ansi-bg-0 ansi-bold',
      style: undefined,
    });
    expect(ansiClassAndStyle({ fg: 196, bg: '#102030' })).toEqual({
      className: '',
      style: { color: 'rgb(255, 0, 0)', backgroundColor: '#102030' },
    });
    expect(paletteColor(244)).toBe('rgb(128, 128, 128)');
  });
});
