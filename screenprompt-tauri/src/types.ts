// MIT License - Copyright (c) 2026 ScreenPrompt Contributors

import { IS_MAC } from './utils/platform';

const WINDOWS_DEFAULT_FONT = '"Segoe UI Variable Text", "Segoe UI", system-ui, sans-serif';
// SF Pro, macOS's own font: by name, then as the system font (WebKit only exposes it
// that way unless SF Pro is installed from Apple's developer fonts)
const MAC_DEFAULT_FONT = '"SF Pro Text", "SF Pro", -apple-system, BlinkMacSystemFont, system-ui, sans-serif';

export interface Config {
  // Window position (physical px) and size (logical px)
  x: number;
  y: number;
  width: number;
  height: number;

  // Appearance
  opacity: number;
  fontFamily: string;
  fontSize: number;
  fontColor: string;
  bgColor: string;

  // State
  text: string;
  firstRunShown: boolean;
  locked: boolean; // Mouse pass-through mode

  // Updates
  autoCheckUpdates: boolean;

  // Keyboard layout: 'auto' | 'hu' | 'en'
  keyboardLayout: string;

  // Last version whose "what's new" was shown (or skipped on a fresh install)
  lastSeenVersion: string;

  // Whether the one-time locked-mode tip (LockTip) has been shown
  lockTipShown: boolean;

  // Show notes formatted as Markdown when not typing (off: always plain text)
  markdown: boolean;
  // Whether the formatting toolbar (bold, lists, ...) is open
  showFormatBar: boolean;

  // Auto-scroll speed, 1-20 (see utils/autoScroll)
  scrollSpeed: number;
}

export const DEFAULT_CONFIG: Config = {
  x: 100,
  y: 100,
  width: 400,
  height: 200,
  opacity: 0.85,
  fontFamily: IS_MAC ? MAC_DEFAULT_FONT : WINDOWS_DEFAULT_FONT,
  fontSize: 18,
  fontColor: '#FFFFFF',
  bgColor: '#1C1C1E',
  text: '',
  firstRunShown: false,
  locked: false,
  autoCheckUpdates: true,
  keyboardLayout: 'auto',
  lastSeenVersion: '',
  lockTipShown: false,
  markdown: true,
  showFormatBar: false,
  scrollSpeed: 4,
};

export const OPACITY_LEVELS = [1.0, 0.85, 0.70, 0.50];

// Text colors — Apple system-color hues (dark-mode variants) plus neutrals
export const TEXT_COLORS = [
  '#FFFFFF', // white
  '#C7C7CC', // light gray (secondary-label feel)
  '#FFD60A', // systemYellow
  '#30D158', // systemGreen
  '#64D2FF', // systemTeal
  '#0A84FF', // systemBlue
  '#FF9F0A', // systemOrange
  '#FF375F', // systemPink
];

// Background colors — refined dark grays plus subtly tinted darks
export const BG_COLORS = [
  '#1C1C1E', // near black (systemGray6 dark)
  '#2C2C2E', // dark gray
  '#000000', // pure black
  '#16222E', // dark blue
  '#14261C', // dark green
  '#2A1730', // dark purple
  '#2E1D14', // dark amber
  '#0F2529', // dark teal
];

const WINDOWS_FONTS = [
  WINDOWS_DEFAULT_FONT,
  'Arial, Helvetica, sans-serif',
  'Calibri, sans-serif',
  'Verdana, Geneva, Tahoma, sans-serif',
  'Consolas, "Courier New", monospace',
  '"Courier New", Courier, monospace',
  '"Times New Roman", Times, serif',
  'Georgia, serif',
];

// macOS ships none of the Windows fonts above, so it gets its own list
const MAC_FONTS = [
  MAC_DEFAULT_FONT,
  '"Helvetica Neue", Helvetica, Arial, sans-serif',
  '"Avenir Next", Avenir, sans-serif',
  'Verdana, Geneva, sans-serif',
  'Menlo, Monaco, monospace',
  '"Courier New", Courier, monospace',
  '"Times New Roman", Times, serif',
  'Georgia, serif',
];

export const FONT_FAMILIES = IS_MAC ? MAC_FONTS : WINDOWS_FONTS;

/** A font stack's name in the Settings list: its first font */
export function fontLabel(family: string): string {
  if (family === MAC_DEFAULT_FONT) return 'SF Pro';
  return family.split(',')[0].replace(/['"]/g, '').trim();
}
