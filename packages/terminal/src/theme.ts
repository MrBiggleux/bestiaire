import type { ITheme } from '@xterm/xterm';

/**
 * Couleurs du terminal lues dans les variables CSS du thème de l'application : `--terminal-*`
 * d'abord, sinon les jetons communs (`--bg`, `--text`, `--accent`, `--ansi-*` de
 * `@bestiaire/log-render`). Aucune couleur en dur : une variable absente laisse la couleur
 * par défaut d'xterm.js.
 */
export const TERMINAL_COLORS: readonly (readonly [keyof ITheme, readonly string[]])[] = [
  ['background', ['--terminal-background', '--bg']],
  ['foreground', ['--terminal-foreground', '--text']],
  ['cursor', ['--terminal-cursor', '--accent']],
  ['cursorAccent', ['--terminal-background', '--bg']],
  ['selectionBackground', ['--terminal-selection', '--accent-soft']],
  ['selectionInactiveBackground', ['--terminal-selection-inactive', '--bg-hover']],
  ['scrollbarSliderBackground', ['--terminal-scrollbar', '--border']],
  ['scrollbarSliderHoverBackground', ['--terminal-scrollbar-hover', '--border-strong']],
  ['scrollbarSliderActiveBackground', ['--terminal-scrollbar-hover', '--border-strong']],
  ...(
    [
      'black',
      'red',
      'green',
      'yellow',
      'blue',
      'magenta',
      'cyan',
      'white',
      'brightBlack',
      'brightRed',
      'brightGreen',
      'brightYellow',
      'brightBlue',
      'brightMagenta',
      'brightCyan',
      'brightWhite',
    ] as const
  ).map((name) => {
    const css = name.replace(/[A-Z]/g, (c) => `-${c.toLowerCase()}`);
    return [name, [`--terminal-${css}`, `--ansi-${css}`]] as const;
  }),
];

/** Thème xterm.js à partir d'un lecteur de variables CSS (`''` : variable absente). */
export function terminalTheme(read: (name: string) => string): ITheme {
  const theme: ITheme = {};
  for (const [key, names] of TERMINAL_COLORS) {
    for (const name of names) {
      const value = read(name).trim();
      if (value) {
        theme[key] = value as never;
        break;
      }
    }
  }
  return theme;
}

/** Thème lu sur un élément (les variables d'une palette s'appliquent à `<html>`). */
export function readTerminalTheme(element: Element = document.documentElement): ITheme {
  const style = getComputedStyle(element);
  return terminalTheme((name) => style.getPropertyValue(name));
}
