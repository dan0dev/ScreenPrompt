// MIT License - Copyright (c) 2026 ScreenPrompt Contributors

// Which OS the app runs on. macOS support is experimental (see docs/macos-feasibility.md):
// the same app, with Cmd in place of Ctrl and a few keys moved off macOS's own shortcuts.

/** True on macOS (WebKit's navigator reports "MacIntel" on Apple silicon too) */
export const IS_MAC: boolean =
  typeof navigator !== 'undefined' && /^Mac/i.test(navigator.platform ?? '');

/** The modifier this platform's shortcuts use: Cmd on macOS, Ctrl elsewhere */
export function primaryModifier(e: { ctrlKey: boolean; metaKey: boolean }, mac: boolean = IS_MAC): boolean {
  return mac ? e.metaKey : e.ctrlKey;
}

/** "Ctrl" in a shortcut label, as this platform says it */
export function mod(mac: boolean = IS_MAC): string {
  return mac ? 'Cmd' : 'Ctrl';
}
