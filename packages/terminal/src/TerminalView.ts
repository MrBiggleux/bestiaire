import { FitAddon } from '@xterm/addon-fit';
import { Terminal, type ITheme } from '@xterm/xterm';
import { keyAction, platformOf, type KeyInput } from './keys';

/** Rendu : WebGL (fluide) ou DOM (affichage léger, sans processeur graphique). */
export type TerminalRenderer = 'webgl' | 'dom';

export interface TerminalViewOptions {
  fontFamily?: string;
  fontSize?: number;
  lineHeight?: number;
  /** Lignes gardées au-dessus de l'écran (5 000 par défaut). */
  scrollback?: number;
  renderer?: TerminalRenderer;
  theme?: ITheme;
  /** Raccourcis de l'application, jamais envoyés au programme (voir `keyAction`). */
  appShortcut?: (e: KeyInput) => boolean;
  /** Système (sinon : lu dans le navigateur). */
  platform?: { mac: boolean; windows: boolean };
  /** Mode lecteur d'écran d'xterm.js. */
  screenReader?: boolean;
}

export interface TerminalSize {
  cols: number;
  rows: number;
}

/**
 * Un émulateur xterm.js qui vit **hors de React** : la sortie d'un programme continue
 * d'arriver quand son onglet est caché, et l'historique survit au démontage du composant.
 * `<TerminalHost view>` l'accroche à l'écran (`attach`) et l'en décroche (`detach`) ;
 * l'application le crée à l'ouverture du terminal et le libère (`dispose`) à sa fermeture.
 *
 * Astuce React : un objet impératif (xterm.js, un éditeur, une carte) se garde volontiers
 * hors du state, dans un module ou un `useRef` ; React ne gère que l'élément où il s'affiche.
 */
export class TerminalView {
  readonly element: HTMLDivElement;
  readonly xterm: Terminal;
  private readonly fitter = new FitAddon();
  private readonly options: TerminalViewOptions;
  private readonly platform: { mac: boolean; windows: boolean };
  private renderer: TerminalRenderer;
  private opened = false;
  private disposed = false;
  private webgl: { dispose(): void } | undefined;
  private loadingWebgl = false;

  constructor(options: TerminalViewOptions = {}) {
    this.options = options;
    this.platform = options.platform ?? platformOf();
    this.renderer = options.renderer ?? 'webgl';
    this.element = document.createElement('div');
    this.element.className = 'bl-terminal-screen';
    this.xterm = new Terminal({
      fontFamily: options.fontFamily,
      fontSize: options.fontSize ?? 13,
      lineHeight: options.lineHeight ?? 1.15,
      scrollback: options.scrollback ?? 5000,
      theme: options.theme,
      cursorBlink: true,
      screenReaderMode: options.screenReader ?? false,
      // Clic droit : sélectionne le mot sous macOS, comme Terminal.app.
      rightClickSelectsWord: this.platform.mac,
      macOptionIsMeta: false,
    });
    this.xterm.loadAddon(this.fitter);
    this.xterm.attachCustomKeyEventHandler((e) => this.key(e));
  }

  /** Vrai : xterm.js traite la touche ; faux : le navigateur ou l'application. */
  private key(e: KeyboardEvent): boolean {
    if (e.type !== 'keydown') return true;
    const action = keyAction(e, {
      ...this.platform,
      hasSelection: this.xterm.hasSelection(),
      appShortcut: this.options.appShortcut,
    });
    if (action === 'copy') {
      const text = this.xterm.getSelection();
      void navigator.clipboard?.writeText(text).catch(() => {});
      this.xterm.clearSelection();
      e.preventDefault();
      return false;
    }
    // `paste` : le navigateur colle (événement lu par xterm.js) ; `app` : le raccourci
    // remonte jusqu'aux écouteurs de l'application.
    return action === 'terminal';
  }

  /** Accroche l'émulateur dans `host` (ouvert au premier affichage, mesures justes). */
  attach(host: HTMLElement) {
    if (this.disposed) return;
    if (this.element.parentElement !== host) host.appendChild(this.element);
    if (!this.opened) {
      this.xterm.open(this.element);
      this.opened = true;
      if (this.renderer === 'webgl') void this.loadWebgl();
    }
    this.fit();
  }

  /** Décroche l'émulateur de l'écran ; sa sortie et son historique restent. */
  detach() {
    this.element.remove();
  }

  /** Ajuste lignes et colonnes à la place disponible (rien si l'émulateur est caché). */
  fit() {
    if (!this.opened || this.disposed || !this.element.isConnected) return;
    if (this.element.clientWidth === 0 || this.element.clientHeight === 0) return;
    const dims = this.fitter.proposeDimensions();
    if (!dims || !Number.isFinite(dims.cols) || !Number.isFinite(dims.rows)) return;
    if (dims.cols !== this.xterm.cols || dims.rows !== this.xterm.rows) this.fitter.fit();
  }

  get size(): TerminalSize {
    return { cols: this.xterm.cols, rows: this.xterm.rows };
  }

  /** Sortie du programme : octets UTF-8 (caractères coupés entre deux morceaux gardés). */
  write(data: Uint8Array | string) {
    if (!this.disposed) this.xterm.write(data);
  }

  /** Ce que tape (ou colle) l'utilisateur, en octets à écrire dans le programme. */
  onInput(listener: (bytes: Uint8Array) => void): () => void {
    const encoder = new TextEncoder();
    const data = this.xterm.onData((text) => listener(encoder.encode(text)));
    // Certains rapports de souris anciens : octets bruts, un caractère par octet.
    const binary = this.xterm.onBinary((text) =>
      listener(Uint8Array.from(text, (c) => c.charCodeAt(0) & 0xff)),
    );
    return () => {
      data.dispose();
      binary.dispose();
    };
  }

  /** Nouvelle taille, à transmettre au pseudo-terminal. */
  onResize(listener: (size: TerminalSize) => void): () => void {
    const sub = this.xterm.onResize(({ cols, rows }) => listener({ cols, rows }));
    return () => sub.dispose();
  }

  /** Titre demandé par le programme (séquence OSC 0 / 2). */
  onTitle(listener: (title: string) => void): () => void {
    const sub = this.xterm.onTitleChange(listener);
    return () => sub.dispose();
  }

  setTheme(theme: ITheme) {
    this.xterm.options.theme = theme;
  }

  setFont(fontFamily: string | undefined, fontSize?: number) {
    if (fontFamily) this.xterm.options.fontFamily = fontFamily;
    if (fontSize) this.xterm.options.fontSize = fontSize;
    this.fit();
  }

  /** Change de rendu (affichage léger activé ou coupé). */
  setRenderer(renderer: TerminalRenderer) {
    this.renderer = renderer;
    if (renderer === 'dom') {
      this.webgl?.dispose();
      this.webgl = undefined;
    } else if (this.opened) {
      void this.loadWebgl();
    }
  }

  focus() {
    this.xterm.focus();
  }

  clear() {
    this.xterm.clear();
  }

  dispose() {
    if (this.disposed) return;
    this.disposed = true;
    this.webgl?.dispose();
    this.webgl = undefined;
    this.xterm.dispose();
    this.element.remove();
  }

  /** WebGL chargé à la demande ; s'il échoue ou perd son contexte, le rendu DOM reprend. */
  private async loadWebgl() {
    if (this.webgl || this.loadingWebgl) return;
    this.loadingWebgl = true;
    try {
      const { WebglAddon } = await import('@xterm/addon-webgl');
      if (this.disposed || this.renderer !== 'webgl' || this.webgl) return;
      const addon = new WebglAddon();
      addon.onContextLoss(() => {
        addon.dispose();
        if (this.webgl === addon) this.webgl = undefined;
      });
      this.xterm.loadAddon(addon);
      this.webgl = addon;
    } catch {
      // Pas de WebGL (machine virtuelle, bureau à distance) : rendu DOM.
    } finally {
      this.loadingWebgl = false;
    }
  }
}
