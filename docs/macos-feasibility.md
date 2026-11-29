# Could ScreenPrompt run on macOS?

Research notes, 2026-11-29. Not a plan yet: the main question below has to be tested first.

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

## Next step: test before building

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
3. The results decide what comes next:
   - **Hidden in Zoom, Meet and Teams:** the full port is worth doing, roughly one to two weeks of
     focused work.
   - **Visible:** a Mac version can still ship, presented honestly as "share a window and your notes
     stay private". It shouldn't be called the same as the Windows version.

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
