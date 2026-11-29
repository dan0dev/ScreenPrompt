# ScreenPrompt on macOS

Research notes (2026-11-29), the test results, and how the experimental macOS version works.

## Status: experimental, released in 1.3.0

ScreenPrompt 1.3.0 ships for both Windows and Mac from the same code (one version number for
both). The Mac download is a universal, ad-hoc-signed `.dmg`: not notarized by Apple yet, so macOS
asks for **Open Anyway** on first launch.

- **Tested on macOS 26.7.3 (Tahoe, build 25G342), Apple silicon:** a window with
  `sharingType = .none` was **not visible** in screen sharing in Zoom 7.2.5, Google Meet in
  Chrome and Microsoft Teams. The orange control mode (normal window) was visible, so the shares
  themselves worked.
- **Not tested yet:** QuickTime and Cmd+Shift+5 recordings, OBS, Discord, single-window sharing
  versus whole-screen sharing in each app, other Macs, other macOS versions (14, 15, 27), Intel
  Macs.
- **Not guaranteed:** Apple says there is no public API for preventing capture, so any macOS
  update can change this. Retest on every new macOS version (see
  [Testing the macOS build](#testing-the-macos-build)).

## Short answer

Most of the app can be ported to macOS, but not with the main feature working the same way.

On Windows, `SetWindowDisplayAffinity(WDA_EXCLUDEFROMCAPTURE)` keeps the window out of every
capture method. macOS has nothing equivalent. In July 2025 an Apple DTS engineer wrote:

> At this time there are no public APIs for preventing screen capture.

([Apple Developer Forums 792152](https://developer.apple.com/forums/thread/792152))

## Why hiding the window is the problem

- **The macOS tool for this is `NSWindow.sharingType = .none`.** Tauri exposes it as content
  protection (`contentProtected: true` in the window config), so enabling it is one line.
- **Up to macOS 14 it mostly worked.**
- **From macOS 15, ScreenCaptureKit ignores it.** ScreenCaptureKit is Apple's current capture
  framework. Both the [Tauri](https://github.com/tauri-apps/tauri/issues/14200) and
  [Electron](https://github.com/electron/electron/issues/48258) issue trackers report it. Electron
  closed its issue as "not planned" and called it "an intentional and known change to macOS".
  Tauri's issue says there's "no known workaround".
- **The old capture method that still respects the flag is being removed.**
  `CGWindowListCreateImage` is obsoleted in the macOS 15 SDK
  ([WebKit bug 277564](https://bugs.webkit.org/show_bug.cgi?id=277564)), and CGDisplayStream is
  deprecated ([Mozilla bug 1854382](https://bugzilla.mozilla.org/show_bug.cgi?id=1854382)). Over
  time more and more apps capture through ScreenCaptureKit.
- **Reports conflict.**
  - One researcher found the window hidden on macOS 26.3.1, but only tested the old capture paths
    ([write-up](https://raoufabedini.dev/write-ups/invisible-window-research)).
  - Vendor write-ups say QuickTime, Cmd+Shift+5, Teams and Zoom show the window on macOS 15
    ([Product Hunt / JobPath](https://www.producthunt.com/p/jobpath/how-apps-hide-windows-from-screen-capture-and-what-broke-in-macos-15)).
  - Nobody has published a clean test of Zoom, Meet, Teams and OBS on macOS 26.
- **Private APIs aren't a good way around it.** Calls like `CGSSetWindowSharingState` exist, but
  nobody has shown they work against ScreenCaptureKit. They can break with any macOS update, and
  the projects using them are mostly proctoring-evasion tools, which ScreenPrompt's
  [project scope](../CONTRIBUTING.md#project-scope) rules out.

**What does work everywhere:** if someone shares one window instead of the whole screen in Zoom,
Meet or Teams, the overlay isn't in the stream. On a Mac, "hidden" would honestly have to mean
"hidden when you share a window, and possibly when you share the whole screen".

## Everything else ports well

The React frontend (editor, auto-scroll, undo, settings) carries over almost unchanged. The
Windows-specific parts need these changes:

| Windows piece | macOS equivalent | Notes |
|---|---|---|
| Capture exclusion | `contentProtected` / `sharingType = .none` | Uncertain on 15+, as above |
| Always on top | Tauri `alwaysOnTop` | Floating over full-screen apps (Keynote, a full-screen Zoom) needs an NSPanel, via the `tauri-nspanel` plugin |
| No taskbar entry | Hide the Dock icon (`ActivationPolicy::Accessory`) and add a menu-bar icon | One write-up says hiding the Dock icon can reset `sharingType`, so it has to be set again afterwards |
| Click-through | `set_ignore_cursor_events` | Works on macOS |
| Input hooks (Esc, Ctrl+click, Ctrl+wheel) | `CGEventTap` | Needs the Accessibility permission prompt. Could be simplified: unlock with a shortcut, and observe clicks with a global mouse monitor |
| Global shortcuts | Same Tauri plugin | The keymap needs redoing: Cmd+Shift+3/4/5 are the screenshot keys and Cmd+Shift+Q logs out, so the current presets clash |
| Layout detection, fonts | macOS keyboard-layout API; system font instead of Segoe UI | Small changes |
| NSIS updater | `tauri-plugin-updater` with a signed `.dmg` | This also adds the installer verification the Windows updater is missing |
| Distribution | Developer ID signing and notarization | Needs the Apple Developer Program ($99 a year), or Gatekeeper blocks the app |

The Rust side also needs per-platform changes: `src-tauri/src/lib.rs` lists Windows-only commands
in `generate_handler!` without a `cfg`, so as written it won't build on macOS.

A bonus on Mac: transparent windows really are see-through there, so the opacity setting could
show the screen behind the notes instead of only dimming them.

## The test that was run

The Macs we'd target run macOS 26, which is exactly the version nobody has tested properly.

1. Build a small test window with `sharingType = .none`, in Tauri or Swift.
2. Share the screen to a second device and check whether the window shows up, in each of these:
   - Zoom
   - Google Meet in Chrome
   - Teams
   - QuickTime
   - Cmd+Shift+5
   - OBS

   Test both whole-screen and single-window sharing.
3. Result on macOS 26.7.3: hidden in Zoom, Meet and Teams, so the port was built (see below).

## The experimental macOS build

One app for both platforms: the same frontend, with the Windows-specific parts given macOS
counterparts in `src-tauri/src/macos.rs` and `src-tauri/src/macos_input.rs`.

| What | Windows | macOS (experimental) |
|---|---|---|
| Hidden from capture | `WDA_EXCLUDEFROMCAPTURE` | `sharingType = .none` (Tauri content protection), applied at launch and again on every show |
| On top | always on top | status window level, on every Space and over full-screen apps |
| No taskbar / Dock entry | skip taskbar | no Dock icon (accessory app), menu-bar icon with Show / Hide, Unlock, Quit |
| Click-through | `WS_EX_TRANSPARENT` | the window ignores the mouse |
| Locked-mode Esc, Ctrl+click, Ctrl+wheel | low-level hooks | one event tap; Cmd (or Ctrl) +click / +scroll. Needs the Accessibility permission, asked once per launch at most, on the first lock |
| Without that permission | n/a | locked mode still works; unlock with Cmd+Shift+L or the menu-bar icon (the bottom bar says so) |
| Shortcuts | Ctrl | Cmd. Quit is Cmd+Q (Cmd+Shift+Q is Log Out), panic close Cmd+Shift+Esc, position presets Control+Option+1–9, font size Cmd+Shift+= / - / 0, clear Cmd+Shift+Backspace, shortcut list F1 or Cmd+/ |
| Updates | in-app installer | off: there's no macOS release download yet |
| Fonts | Windows fonts (Segoe UI by default) | macOS fonts (SF Pro by default) |
| Marked experimental | n/a | title bar tag, first-run notice, Settings footer (with a live "hidden from screen sharing" status) |

Bugs fixed on Windows that were checked for on macOS:

- **Lock trap (#43):** Esc, Cmd+click, the lock shortcut and the menu-bar icon all unlock; the
  shortcut and icon work even without the Accessibility permission.
- **Shortcut hijacking (#43):** only the shortcuts that must work while locked are global, and
  none of them is a macOS system shortcut (Log Out, screenshots, Cmd+Option+digits).
- **Lost last keystrokes on quit (#43):** Tauri's default macOS menu quits at once; it's replaced
  by a menu whose Quit saves first, like the menu-bar icon. Close Window and Minimize are left out,
  since a minimized overlay with no Dock icon would be hard to get back.
- **Updater offering the wrong installer (#16, #35):** update checks are off on macOS, so the
  Windows installer is never offered there.
- **Scroll while locked (#15, #45, #46):** plain scrolling reaches the app behind; Cmd+scroll
  over the overlay moves the notes (mouse wheels and trackpads).
- **Click-through not reaching the web view (1.1.0):** macOS's ignore-mouse covers the whole
  window, web view included.
- **A system prompt in the middle of a share:** the Accessibility prompt shows at most once per
  launch, not on every lock.

## Testing the macOS build

Build and run (from `screenprompt-tauri/`):

```bash
npm install
npm run tauri:build:mac
open src-tauri/target/release/bundle/macos/ScreenPrompt.app
```

Then check:

1. `swift scripts/macos-window-check.swift`: reads how macOS sees the window (sharing state 0,
   window level 25, no Dock icon). Read-only.
2. Share your screen in Zoom, Meet and Teams and look from another device: the overlay must not
   show. Repeat after every macOS update.
3. Lock (Cmd+Shift+L): clicks and scrolling reach the app behind; Esc and Cmd+click on the lock
   icon unlock (after allowing Accessibility); Cmd+scroll moves the notes.
4. Quit with Cmd+Q right after typing, then reopen: the last words are still there.

## Sources

- [Tauri #14200: ScreenCaptureKit ignores setContentProtection / NSWindow.sharingType](https://github.com/tauri-apps/tauri/issues/14200)
- [Apple Developer Forums 792152: sharingType none still captured on macOS 15.4+](https://developer.apple.com/forums/thread/792152)
- [Apple Developer Forums 760234: App content protection failure](https://developer.apple.com/forums/thread/760234)
- [Electron #48258: setContentProtection visible in screen share on Mac](https://github.com/electron/electron/issues/48258)
- [Electron BrowserWindow docs](https://www.electronjs.org/docs/latest/api/browser-window)
- [Llamenos #3180: content protection may not stop ScreenCaptureKit](https://github.com/Llamenos-Hotline/llamenos-platform/issues/3180)
- [Product Hunt / JobPath: what broke in macOS 15](https://www.producthunt.com/p/jobpath/how-apps-hide-windows-from-screen-capture-and-what-broke-in-macos-15)
- [DEV.to: 4 things setContentProtection doesn't tell you](https://dev.to/heynatively/hiding-an-electron-window-from-screen-share-4-things-setcontentprotection-doesnt-tell-you-525e)
- [Raouf Abedini: invisible window research](https://raoufabedini.dev/write-ups/invisible-window-research)
- [cue PR #78](https://github.com/Blueturboguy07/cue/pull/78)
- [privateai0/macos-window-privacy-research](https://github.com/privateai0/macos-window-privacy-research)
- [WebKit bug 277564: CGWindowListCreateImage obsoleted in macOS 15](https://bugs.webkit.org/show_bug.cgi?id=277564)
- [Mozilla bug 1854382: ScreenCaptureKit backend](https://bugzilla.mozilla.org/show_bug.cgi?id=1854382)
