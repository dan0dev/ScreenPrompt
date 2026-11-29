// MIT License - Copyright (c) 2026 ScreenPrompt Contributors

// What the shortcut cheat sheet shows. The keys themselves are registered in
// useGlobalHotkeys, TextEditor and App; shortcuts.test.ts checks this list
// against those, so a changed key can't leave the sheet out of date.

import { IS_MAC } from './platform';

export interface Shortcut {
  // One or more key combos, e.g. ['Ctrl+Shift+,', 'Ctrl+Shift+.'] for a pair
  keys: string[];
  action: string;
}

export interface ShortcutGroup {
  title: string;
  note?: string;
  items: Shortcut[];
}

/** Position preset modifier: Ctrl+Alt is AltGr on Hungarian keyboards, so they use
 * Ctrl+Shift. macOS uses Control+Option on every layout (see useGlobalHotkeys). */
export function positionModifier(layout: string, mac: boolean = IS_MAC): string {
  if (mac) return 'Control+Option';
  return layout === 'hu' ? 'Ctrl+Shift' : 'Ctrl+Alt';
}

// Defined behind __LOCAL_BUILD__, so the official release leaves it out entirely
const DEV_GROUP: ShortcutGroup | null = __LOCAL_BUILD__
  ? {
    title: 'Local build',
    note: 'Only in builds made on your own PC (DEV tag), never in the official release',
    items: [{ keys: ['Ctrl+Shift+F12'], action: 'Show / hide in screenshots and screen shares' }],
  }
  : null;

/**
 * macOS: the same list with Cmd for Ctrl, and the keys that move there: Quit is Cmd+Q
 * (Cmd+Shift+Q is Log Out), panic close Cmd+Shift+Esc, and keys most Mac keyboards
 * lack (PageUp, Home, Delete, F1 without fn) get stand-ins.
 */
function macGroups(groups: ShortcutGroup[]): ShortcutGroup[] {
  const replace: Record<string, string[]> = {
    'Ctrl+Shift+Q': [],
    'Ctrl+Shift+F1': ['Cmd+Shift+Esc'],
    'Ctrl+Shift+PageUp': ['Cmd+Shift+='],
    'Ctrl+Shift+PageDown': ['Cmd+Shift+-'],
    'Ctrl+Shift+Home': ['Cmd+Shift+0'],
    'Ctrl+Shift+Delete': ['Cmd+Shift+Backspace'],
    F1: ['F1', 'Cmd+/'],
    'Ctrl+Wheel': ['Cmd+Scroll'],
  };
  return groups.map((group) => ({
    ...group,
    note: group.note?.replace('your own PC', 'your own Mac'),
    items: group.items
      .map((item) => ({
        ...item,
        keys: item.keys.flatMap((key) => replace[key] ?? [key.replace(/^Ctrl\+/, 'Cmd+')]),
      }))
      .filter((item) => item.keys.length > 0),
  })).map((group) => group.title === 'While ScreenPrompt is focused'
    ? { ...group, items: [...group.items, { keys: ['Cmd+Q'], action: 'Quit (or the menu-bar icon)' }] }
    : group);
}

export function shortcutGroups(layout: string, dev: boolean = __LOCAL_BUILD__, mac: boolean = IS_MAC): ShortcutGroup[] {
  const groups = baseGroups(layout, dev, mac);
  return mac ? macGroups(groups) : groups;
}

function baseGroups(layout: string, dev: boolean, mac: boolean): ShortcutGroup[] {
  const pos = positionModifier(layout, mac);
  const devGroup = dev && DEV_GROUP ? [DEV_GROUP] : [];
  return [
    {
      title: 'Anywhere',
      note: 'Work even while the overlay is locked or another app has focus',
      items: [
        { keys: ['Ctrl+Shift+H'], action: 'Show / hide' },
        { keys: ['Ctrl+Shift+L'], action: 'Lock (clicks go through)' },
        { keys: ['Esc'], action: 'Unlock (while locked)' },
        { keys: ['Ctrl+Shift+E'], action: 'Quick edit (unlocks until you click away)' },
        { keys: ['Ctrl+Shift+Space'], action: 'Start / pause / resume auto-scroll' },
        { keys: ['Ctrl+Shift+,', 'Ctrl+Shift+.'], action: 'Slower / faster (while auto-scrolling)' },
        { keys: ['Ctrl+Shift+O'], action: 'Cycle opacity' },
        { keys: [`${pos}+1–9`], action: 'Move to a screen spot, laid out like a numpad (7 top left, 3 bottom right)' },
        { keys: ['Ctrl+Shift+Q'], action: 'Quit' },
        { keys: ['Ctrl+Shift+F1'], action: 'Panic close' },
      ],
    },
    {
      title: 'While ScreenPrompt is focused',
      note: 'Click the overlay first, so these keys stay with your other apps',
      items: [
        { keys: ['F1'], action: 'This list' },
        { keys: ['Ctrl+Shift+S'], action: 'Settings' },
        { keys: ['Ctrl+Shift+PageUp', 'Ctrl+Shift+PageDown'], action: 'Font size up / down' },
        { keys: ['Ctrl+Shift+Home'], action: 'Reset font size' },
        { keys: ['Ctrl+Shift+C'], action: 'Copy all notes' },
        { keys: ['Ctrl+Shift+V'], action: 'Replace notes with the clipboard' },
        { keys: ['Ctrl+Shift+Delete'], action: 'Clear all notes' },
        { keys: ['Ctrl+Shift+Arrows'], action: 'Nudge the window' },
        { keys: ['Ctrl+Shift+R'], action: 'Reset size and position' },
      ],
    },
    {
      title: 'While typing',
      items: [
        { keys: ['Ctrl+B'], action: 'Bold' },
        { keys: ['Ctrl+I'], action: 'Italic' },
        { keys: ['Ctrl+Z'], action: 'Undo (also undoes Clear / Replace for a few seconds)' },
      ],
    },
    {
      title: 'Mouse',
      items: [
        { keys: ['Ctrl+Click'], action: 'On a link: open it in your browser' },
        { keys: ['Ctrl+Click'], action: 'On the lock icon: unlock (while locked)' },
        { keys: ['Click'], action: 'On a task checkbox: tick or untick it' },
        { keys: ['Ctrl+Wheel'], action: 'Scroll your notes while locked' },
      ],
    },
    ...devGroup,
  ];
}
