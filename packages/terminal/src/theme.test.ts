import { describe, expect, it } from 'vitest';
import { TERMINAL_COLORS, terminalTheme } from './theme';

describe('terminalTheme', () => {
  it('lit --terminal-* en premier, puis les jetons communs', () => {
    const vars: Record<string, string> = {
      '--terminal-background': ' #101418 ',
      '--bg': '#000000',
      '--text': 'rgb(230, 230, 230)',
      '--accent': '#4f8cff',
      '--ansi-red': '#e06c75',
      '--terminal-bright-red': '#ff7b86',
    };
    const theme = terminalTheme((name) => vars[name] ?? '');
    expect(theme.background).toBe('#101418');
    expect(theme.cursorAccent).toBe('#101418');
    expect(theme.foreground).toBe('rgb(230, 230, 230)');
    expect(theme.cursor).toBe('#4f8cff');
    expect(theme.red).toBe('#e06c75');
    expect(theme.brightRed).toBe('#ff7b86');
    // Variable absente : couleur par défaut d'xterm.js.
    expect('blue' in theme).toBe(false);
  });

  it('couvre les seize couleurs ANSI', () => {
    const names = TERMINAL_COLORS.map(([, vars]) => vars[0]);
    expect(names).toContain('--terminal-bright-white');
    expect(names).toContain('--terminal-black');
    expect(TERMINAL_COLORS.filter(([, vars]) => vars[1]?.startsWith('--ansi-'))).toHaveLength(16);
  });
});
