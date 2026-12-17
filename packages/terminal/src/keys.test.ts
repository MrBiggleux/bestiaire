import { describe, expect, it } from 'vitest';
import { keyAction, platformOf, type KeyInput } from './keys';

const key = (k: string, mods: Partial<KeyInput> = {}): KeyInput => ({
  key: k,
  ctrlKey: false,
  shiftKey: false,
  altKey: false,
  metaKey: false,
  ...mods,
});

const linux = { mac: false, windows: false, hasSelection: false };
const windows = { mac: false, windows: true, hasSelection: false };
const mac = { mac: true, windows: false, hasSelection: false };

describe('keyAction', () => {
  it('Ctrl+C interrompt sans sélection, copie avec', () => {
    expect(keyAction(key('c', { ctrlKey: true }), linux)).toBe('terminal');
    expect(keyAction(key('c', { ctrlKey: true }), { ...linux, hasSelection: true })).toBe('copy');
    expect(keyAction(key('C', { ctrlKey: true, shiftKey: true }), linux)).toBe('copy');
  });

  it('coller : Ctrl+Maj+V, Maj+Inser, Ctrl+V sous Windows seulement', () => {
    expect(keyAction(key('V', { ctrlKey: true, shiftKey: true }), linux)).toBe('paste');
    expect(keyAction(key('Insert', { shiftKey: true }), linux)).toBe('paste');
    expect(keyAction(key('v', { ctrlKey: true }), linux)).toBe('terminal');
    expect(keyAction(key('v', { ctrlKey: true }), windows)).toBe('paste');
  });

  it('macOS : ⌘C, ⌘V, les autres ⌘ à l’application, Ctrl au programme', () => {
    expect(keyAction(key('c', { metaKey: true }), { ...mac, hasSelection: true })).toBe('copy');
    expect(keyAction(key('c', { metaKey: true }), mac)).toBe('app');
    expect(keyAction(key('v', { metaKey: true }), mac)).toBe('paste');
    expect(keyAction(key('k', { metaKey: true }), mac)).toBe('app');
    expect(keyAction(key('c', { ctrlKey: true }), mac)).toBe('terminal');
  });

  it('raccourcis de l’application jamais envoyés au programme', () => {
    const appShortcut = (e: KeyInput) => e.ctrlKey && e.key === '`';
    expect(keyAction(key('`', { ctrlKey: true }), { ...linux, appShortcut })).toBe('app');
    expect(keyAction(key('r', { ctrlKey: true }), { ...linux, appShortcut })).toBe('terminal');
    expect(keyAction(key('F1'), { ...linux, appShortcut: (e) => e.key === 'F1' })).toBe('app');
  });

  it('système lu dans le navigateur', () => {
    expect(platformOf({ platform: 'MacIntel' })).toEqual({ mac: true, windows: false });
    expect(platformOf({ platform: 'Win32' })).toEqual({ mac: false, windows: true });
    expect(platformOf({ platform: 'Linux x86_64' })).toEqual({ mac: false, windows: false });
  });
});
