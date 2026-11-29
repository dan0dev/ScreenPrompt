// @vitest-environment jsdom
// MIT License - Copyright (c) 2026 ScreenPrompt Contributors

// macOS (experimental) keymap: the same checks as Shortcuts.test.tsx, run with mac on,
// plus the macOS system shortcuts ScreenPrompt must never take.

import { cleanup, fireEvent, render, waitFor } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { shortcutGroups } from '../utils/shortcuts';
import { primaryModifier } from '../utils/platform';
import { useGlobalHotkeys, type HotkeyHandlers } from '../hooks/useGlobalHotkeys';

const registered = new Set<string>();
vi.mock('@tauri-apps/plugin-global-shortcut', () => ({
  register: vi.fn(async (key: string) => { registered.add(key); }),
  unregister: vi.fn(async (key: string) => { registered.delete(key); }),
  unregisterAll: vi.fn(async () => { registered.clear(); }),
}));

beforeEach(() => registered.clear());
afterEach(cleanup);

function spyHandlers(): HotkeyHandlers {
  return new Proxy({} as Record<string, ReturnType<typeof vi.fn>>, {
    get: (target, name: string) => (target[name] ??= vi.fn()),
  }) as unknown as HotkeyHandlers;
}

function calledHandlers(h: HotkeyHandlers): string[] {
  return Object.entries(h as unknown as Record<string, ReturnType<typeof vi.fn>>)
    .filter(([, f]) => f.mock.calls.length)
    .map(([name]) => name);
}

function MacKeys({ h, layout = 'en', scrolling = true }: { h: HotkeyHandlers; layout?: string; scrolling?: boolean }) {
  useGlobalHotkeys(h, layout, scrolling, true);
  return null;
}

// Registered accelerator -> how the macOS sheet writes it
const display = (key: string) =>
  key
    .replace('CmdOrCtrl', 'Cmd')
    .replace('Control+Alt', 'Control+Option')
    .replace('Escape', 'Esc')
    .replace('Comma', ',')
    .replace('Period', '.');

const macGroups = (layout = 'en') => shortcutGroups(layout, true, true);
const listed = (group: string, layout = 'en') =>
  macGroups(layout).find((g) => g.title === group)!.items.flatMap((i) => i.keys);

async function registerMac(layout = 'en') {
  render(<MacKeys h={spyHandlers()} layout={layout} />);
  await waitFor(() => expect(registered.has('CmdOrCtrl+Shift+Comma')).toBe(true));
  return [...registered];
}

describe.each(['en', 'hu'])('macOS: the cheat sheet matches the real shortcuts (%s layout)', (layout) => {
  it('lists every global shortcut it registers', async () => {
    const anywhere = [...listed('Anywhere', layout), ...listed('Local build', layout)];
    for (const key of await registerMac(layout)) {
      const shown = display(key);
      if (/\+[1-9]$/.test(shown)) {
        expect(shown.startsWith('Control+Option+')).toBe(true);
        expect(anywhere).toContain('Control+Option+1–9');
      } else {
        expect(anywhere, `${shown} is registered but not on the sheet`).toContain(shown);
      }
    }
  });

  it('registers every global shortcut it lists', async () => {
    const shown = (await registerMac(layout)).map(display);
    for (const key of listed('Anywhere', layout)) {
      if (key === 'Esc') continue; // the input tap while locked, not a registered shortcut
      const keys = key.endsWith('1–9')
        ? Array.from({ length: 9 }, (_, i) => key.replace('1–9', String(i + 1)))
        : [key];
      for (const k of keys) expect(shown, `${k} is on the sheet but not registered`).toContain(k);
    }
  });
});

describe('macOS: system shortcuts stay with macOS', () => {
  it('never registers Log Out, the screenshot keys or Cmd+Option+digits', async () => {
    const keys = await registerMac();
    for (const taken of [
      'CmdOrCtrl+Shift+Q', // Log Out
      'CmdOrCtrl+Shift+3', 'CmdOrCtrl+Shift+4', 'CmdOrCtrl+Shift+5', // screenshots
      'CmdOrCtrl+Alt+1', // headings in Google Docs / Pages
    ]) {
      expect(keys).not.toContain(taken);
    }
  });

  it('uses Control+Option for position presets on every layout', async () => {
    for (const layout of ['en', 'hu']) {
      registered.clear();
      cleanup();
      const keys = await registerMac(layout);
      const presets = keys.filter((k) => /\+[1-9]$/.test(k));
      expect(presets).toHaveLength(9);
      expect(presets.every((k) => k.startsWith('Control+Alt+'))).toBe(true);
    }
  });

  it('closes in a panic with Cmd+Shift+Esc (F1 needs fn on Mac keyboards)', async () => {
    const keys = await registerMac();
    expect(keys).toContain('CmdOrCtrl+Shift+Escape');
    expect(keys).not.toContain('CmdOrCtrl+Shift+F1');
  });

  it('lists Quit as Cmd+Q, not Cmd+Shift+Q', () => {
    const all = macGroups().flatMap((g) => g.items.flatMap((i) => i.keys));
    expect(all).toContain('Cmd+Q');
    expect(all).not.toContain('Cmd+Shift+Q');
    expect(all.some((k) => k.startsWith('Ctrl+'))).toBe(false);
  });
});

describe('macOS: focused-window shortcuts', () => {
  const press = (h: HotkeyHandlers, code: string, mods: Partial<KeyboardEventInit>) => {
    fireEvent.keyDown(window, { code, key: code, ...mods });
    return calledHandlers(h);
  };

  it.each([
    ['KeyS', 'toggleSettings'],
    ['Equal', 'increaseFontSize'],
    ['Minus', 'decreaseFontSize'],
    ['Digit0', 'resetFontSize'],
    ['Backspace', 'clearText'],
    ['ArrowUp', 'nudge'],
    ['KeyV', 'pasteReplace'],
  ])('Cmd+Shift+%s -> %s', (code, handler) => {
    const h = spyHandlers();
    render(<MacKeys h={h} scrolling={false} />);
    expect(press(h, code, { metaKey: true, shiftKey: true })).toEqual([handler]);
  });

  it('ignores Ctrl+Shift on macOS (Ctrl is not the shortcut key there)', () => {
    const h = spyHandlers();
    render(<MacKeys h={h} scrolling={false} />);
    expect(press(h, 'KeyS', { ctrlKey: true, shiftKey: true })).toEqual([]);
    expect(press(h, 'KeyS', { ctrlKey: true, metaKey: true, shiftKey: true })).toEqual([]);
  });

  it('opens the shortcut list with Cmd+/ and F1', () => {
    const h = spyHandlers();
    render(<MacKeys h={h} scrolling={false} />);
    expect(press(h, 'Slash', { metaKey: true })).toEqual(['toggleShortcuts']);
    fireEvent.keyDown(window, { code: 'F1', key: 'F1' });
    expect((h.toggleShortcuts as unknown as ReturnType<typeof vi.fn>).mock.calls).toHaveLength(2);
  });

  it('leaves Cmd+Q to the app menu (which saves before quitting)', () => {
    const h = spyHandlers();
    render(<MacKeys h={h} scrolling={false} />);
    expect(press(h, 'KeyQ', { metaKey: true })).toEqual([]);
  });
});

describe('primaryModifier', () => {
  it('is Cmd on macOS and Ctrl elsewhere', () => {
    expect(primaryModifier({ ctrlKey: false, metaKey: true }, true)).toBe(true);
    expect(primaryModifier({ ctrlKey: true, metaKey: false }, true)).toBe(false);
    expect(primaryModifier({ ctrlKey: true, metaKey: false }, false)).toBe(true);
    expect(primaryModifier({ ctrlKey: false, metaKey: true }, false)).toBe(false);
  });
});
