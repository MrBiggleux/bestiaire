/**
 * Touches du terminal : ce qui part au programme, ce qui copie ou colle, ce qui reste aux
 * raccourcis de l'application. Comme Windows Terminal et Terminal.app :
 *
 * - macOS : ⌘C copie la sélection, ⌘V colle, les autres ⌘ restent à l'application ;
 * - ailleurs : Ctrl+Maj+C copie, Ctrl+C copie s'il y a une sélection (sinon interrompt le
 *   programme), Ctrl+Maj+V et Maj+Inser collent, Ctrl+V aussi sous Windows.
 *
 * Coller laisse faire le navigateur (événement `paste`, lu par xterm.js avec le collage
 * encadré) : aucune lecture du presse-papiers par script.
 */
export type KeyAction = 'terminal' | 'copy' | 'paste' | 'app';

/** Ce qu'il faut savoir d'un événement clavier. */
export interface KeyInput {
  key: string;
  ctrlKey: boolean;
  shiftKey: boolean;
  altKey: boolean;
  metaKey: boolean;
}

export interface KeyOptions {
  mac: boolean;
  windows: boolean;
  /** Texte sélectionné dans le terminal. */
  hasSelection: boolean;
  /** Raccourci de l'application (afficher le panneau, aide…) : jamais envoyé au programme. */
  appShortcut?: (e: KeyInput) => boolean;
}

export function keyAction(e: KeyInput, o: KeyOptions): KeyAction {
  const key = e.key.length === 1 ? e.key.toLowerCase() : e.key;
  if (o.mac) {
    if (e.metaKey && !e.ctrlKey && !e.altKey) {
      if (key === 'c' && !e.shiftKey) return o.hasSelection ? 'copy' : 'app';
      if (key === 'v' && !e.shiftKey) return 'paste';
      return 'app';
    }
  } else {
    if (e.ctrlKey && e.shiftKey && !e.altKey && key === 'c') return 'copy';
    if (e.ctrlKey && e.shiftKey && !e.altKey && key === 'v') return 'paste';
    if (e.shiftKey && !e.ctrlKey && !e.altKey && key === 'Insert') return 'paste';
    if (e.ctrlKey && !e.shiftKey && !e.altKey && key === 'c' && o.hasSelection) return 'copy';
    if (e.ctrlKey && !e.shiftKey && !e.altKey && key === 'v' && o.windows) return 'paste';
  }
  if (o.appShortcut?.(e)) return 'app';
  return 'terminal';
}

/** Système de l'interface, d'après le navigateur. */
export function platformOf(nav: { platform?: string; userAgent?: string } = navigator): {
  mac: boolean;
  windows: boolean;
} {
  const text = `${nav.platform ?? ''} ${nav.userAgent ?? ''}`;
  return { mac: /Mac|iPhone|iPad/.test(text), windows: /Win/.test(text) };
}
