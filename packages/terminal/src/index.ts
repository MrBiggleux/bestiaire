// Terminal de la suite Bestiaire (docs/KIT.md) : émulateur xterm.js gardé hors de React,
// couleurs lues dans le thème de l'application, copier-coller des terminaux usuels. Le
// programme tourne dans le moteur de l'application (crate `bestiaire-terminal`), qui envoie
// sa sortie et reçoit la saisie. Mise en forme : `terminal.css` et `@xterm/xterm/css/xterm.css`.

export { keyAction, platformOf, type KeyAction, type KeyInput, type KeyOptions } from './keys';
export { TerminalHost, type TerminalHostProps } from './TerminalHost';
export {
  TerminalView,
  type TerminalRenderer,
  type TerminalSize,
  type TerminalViewOptions,
} from './TerminalView';
export { readTerminalTheme, TERMINAL_COLORS, terminalTheme } from './theme';
