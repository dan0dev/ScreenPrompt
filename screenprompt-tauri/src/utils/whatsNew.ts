// MIT License - Copyright (c) 2026 ScreenPrompt Contributors

import { invoke } from '@tauri-apps/api/core';
import { message } from '@tauri-apps/plugin-dialog';
import { IS_MAC } from './platform';

const REPO_URL = 'https://github.com/dan0dev/ScreenPrompt';
/** The "How do you use ScreenPrompt?" discussion: user stories for the website */
export const STORIES_URL = `${REPO_URL}/discussions/51`;

// "What's new", shown once after updating to a version listed here (App's restore
// step compares config.lastSeenVersion with the running version). Bundled with the
// app, so it works offline. Keep it to a few lines and one ask; items may contain
// <a href="https://…"> links. The one ask is the footer's. Versions without an entry show nothing, so add one
// here for every release that should announce itself (see CONTRIBUTING.md).
const RELEASE_NOTES: Record<string, string[]> = {
  '1.3.0': [
    'ScreenPrompt now runs on Mac too, as an experimental version. On macOS 26 it stays '
      + 'hidden from Zoom, Google Meet and Microsoft Teams screen sharing. Get it at '
      + '<a href="https://screenprompt.app">screenprompt.app</a>.',
    'On Windows nothing changes: same app, same shortcuts.',
  ],
  '1.2.0': [
    'Auto-scroll: press Ctrl+Shift+Space (or ▶ in the bottom bar) and your notes scroll by '
      + 'themselves. Press it again to pause. Ctrl+Shift+, and Ctrl+Shift+. change the speed.',
    'Formatted notes: headings, bold, lists and more format as you type (Markdown), or use '
      + 'Ctrl+B, Ctrl+I and the T button. Ctrl+click opens a link. Thanks '
      + '<a href="https://github.com/gauravkhuraana">@gauravkhuraana</a> for the idea. '
      + 'Prefer plain text? Turn it off in Settings.',
    'Press F1 to see every keyboard shortcut.',
    'Cleared or replaced your notes by accident? Undo (or Ctrl+Z) brings them back.',
    'From the next update on, updates install in one click, and the download is a third smaller.',
  ],
  '1.1.3': [
    'Locked mode has a way out: press Esc or Ctrl+click the lock icon. Thanks '
      + '<a href="https://github.com/gauravkhuraana">@gauravkhuraana</a> for reporting it.',
    'While locked, clicks and scrolling go through to the app behind. Hold Ctrl and '
      + 'scroll over the overlay to move your notes.',
    'Copy, paste, clear and nudge shortcuts now only work while ScreenPrompt is focused, '
      + 'so they no longer override those keys in your other apps.',
    'Your notes, window position and lock state are remembered, and notes save as you type.',
  ],
};

export function hasReleaseNotes(version: string): boolean {
  return version in RELEASE_NOTES;
}

/** Show the native, capture-excluded "what's new" dialog; resolves once it's dismissed */
export async function showWhatsNew(version: string): Promise<void> {
  const items = RELEASE_NOTES[version];
  if (!items) return;

  const content = items.map((item) => `• ${item}`).join('\n\n')
    + `\n\nHow do you use ScreenPrompt? <a href="${STORIES_URL}">Share your story</a>`;

  await invoke('show_info_dialog', {
    title: "What's new in ScreenPrompt",
    heading: `What's new in v${version}`,
    // macOS's alert can't show links: write them out
    content: IS_MAC ? linksAsText(content) : content,
    footer: '',
    button: 'Got it',
  });
}

/** `<a href="url">text</a>` -> `text (url)` */
export function linksAsText(html: string): string {
  return html.replace(/<a href="([^"]+)">([^<]+)<\/a>/g, '$2 ($1)');
}

const NOTICE_TITLE = 'ScreenPrompt - Important Notice';

/**
 * The first-run notice (also under Settings). macOS: a capture-excluded alert, so it
 * can't show up in a screen share; Windows: the plain message box, as before.
 */
export async function showNotice(noticeText: string): Promise<void> {
  if (IS_MAC) {
    await invoke('show_info_dialog', {
      title: NOTICE_TITLE,
      heading: NOTICE_TITLE,
      content: noticeText,
      footer: '',
      button: 'OK',
    });
    return;
  }
  await message(noticeText, { title: NOTICE_TITLE, kind: 'warning' });
}
