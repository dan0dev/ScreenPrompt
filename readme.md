<p align="center">
  <img src="assets/icon-source-512.png" alt="ScreenPrompt" width="112" height="112">
</p>

<h1 align="center">ScreenPrompt</h1>

<p align="center">
  <b>Notes only you can see.</b><br>
  Invisible notes and a teleprompter for Windows, and now for Mac (experimental): on top of<br>
  everything, hidden from Zoom, Teams, Google Meet, OBS and Discord screen sharing, recordings and<br>
  screenshots. Free and open source.
</p>

<p align="center">
  <a href="../../releases/latest"><b>Download for Windows</b></a>
  &nbsp;·&nbsp;
  <a href="../../releases/latest"><b>Download for Mac</b></a> (experimental)
  &nbsp;·&nbsp;
  <a href="../../discussions/51">Share your story</a>
  &nbsp;·&nbsp;
  <a href="../../issues/new?template=feature_request.md">Request a feature</a>
  &nbsp;·&nbsp;
  <a href="../../issues/new?template=bug_report.md">Report a bug</a>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Windows-10%2B-blue" alt="Windows 10+">
  <img src="https://img.shields.io/badge/macOS-experimental-lightgrey" alt="macOS: experimental">
  <img src="https://img.shields.io/badge/License-MIT-yellow" alt="MIT">
  <a href="https://tooomm.github.io/github-release-stats/?username=dan0dev&repository=ScreenPrompt"><img src="https://img.shields.io/github/downloads/dan0dev/ScreenPrompt/total.svg" alt="Downloads"></a>
</p>

![ScreenPrompt demo](hero-video-main.gif)


<table align="center">
  <tr>
    <th align="center">You see</th>
    <th align="center">They see</th>
  </tr>
  <tr>
    <td align="center">
      <img src="assets/readme/you-see.webp" width="400" alt="Your screen during a product demo: a dashboard with the ScreenPrompt window and its notes on top">
    </td>
    <td align="center">
      <img src="assets/readme/they-see.webp" width="400" alt="The same screen in a share or recording: the dashboard, with no ScreenPrompt window">
    </td>
  </tr>
</table>


## Why

Keep talking points, names, numbers, and scripts right where you're looking, so you never have to glance at a second screen or your phone mid-call.

On Windows, hidden from Zoom, Teams, OBS, and Snipping Tool. On Mac (experimental), hidden from
Zoom, Google Meet and Teams in testing so far; see [macOS (experimental)](#macos-experimental).

Made for calls, demos, streams, and presentations. It's not for cheating on exams or interviews,
or for getting around proctoring software or any platform's rules, and features for that won't be
added (see [Project scope](CONTRIBUTING.md#project-scope)).

## Features

- **Capture-proof**: excluded from screen shares and recordings
- **Always on top**: adjustable transparency and click-through lock
- **Keyboard-first**: every action has a shortcut
- **Formatted notes**: paste or write Markdown and see headings, **bold** and lists while you present
- **Auto-scroll**: your notes scroll by themselves at a speed you set, teleprompter style
- **Make it yours**: font, size, colors, and position presets
- **Private**: your notes never leave your computer; no telemetry, no data collection. The only network request is an update check against GitHub releases on Windows, which you can turn off in Settings. The Mac version makes none

## Quick start

**Windows**

1. Download `ScreenPrompt_x.y.z_x64-setup.exe` from [Releases](../../releases/latest)
2. Install and launch
3. Type or paste your notes, then share your screen as usual

Requires Windows 10 (build 2004+) or Windows 11.

**Mac (experimental)**

1. Download `ScreenPrompt_x.y.z_universal.dmg` from [Releases](../../releases/latest), open it and
   drag ScreenPrompt to Applications
2. Open it. The Mac version isn't notarized by Apple yet, so the first time macOS refuses: open
   **System Settings > Privacy & Security**, scroll down and click **Open Anyway** next to
   ScreenPrompt
3. The first time you lock the overlay, allow ScreenPrompt under **Accessibility** when macOS asks
   (for Esc, Cmd+click and Cmd+scroll while locked)
4. Before relying on it, share your screen once and check from another device that the overlay
   doesn't show

Requires macOS 13 or later. Tested on macOS 26.7.3 on Apple silicon.

## macOS (experimental)

The Mac version is the same app as on Windows, with Cmd in place of Ctrl. It's experimental:

- **Tested on macOS 26.7.3** (Apple silicon): hidden from Zoom, Google Meet in Chrome and
  Microsoft Teams screen sharing.
- **Not tested yet:** QuickTime and Cmd+Shift+5 recordings, OBS, Discord, other macOS versions,
  Intel Macs (the download runs on them, but hasn't been tried). Check your own setup before you
  rely on it.
- **Not guaranteed by Apple:** macOS has no official way to hide a window from capture. ScreenPrompt
  asks to be left out (`NSWindow.sharingType = .none`), and apps that capture through ScreenCaptureKit
  may ignore that on macOS 15 and later, or after a future update.
- **Accessibility permission:** Esc, Cmd+click and Cmd+scroll in locked mode need it. Without it,
  unlock with `Cmd+Shift+L` or the menu-bar icon. macOS also hides every key from other apps while a
  password field is focused, so Esc can't unlock then; `Cmd+Shift+L` still does.
- **No Dock icon:** use the menu-bar icon to show, hide, unlock or quit.
- **Different keys:** Quit is `Cmd+Q`, panic close `Cmd+Shift+Esc`, position presets
  `Control+Option+1–9`, font size `Cmd+Shift+=` / `-` / `0`, clear `Cmd+Shift+Backspace`. Press F1
  or `Cmd+/` in the app for the full list.
- **No in-app updates yet:** download new versions from [Releases](../../releases/latest).

Details, test results and what still needs testing: [docs/macos-feasibility.md](docs/macos-feasibility.md).

## Essential shortcuts

Windows keys; on a Mac use Cmd for Ctrl (and see the differences in
[macOS (experimental)](#macos-experimental)).

| Shortcut | Action |
|---|---|
| `Ctrl+Shift+H` | Show / hide |
| `Ctrl+Shift+L` | Lock (click-through) |
| `Esc` | Unlock (or Ctrl+click the lock icon) |
| `Ctrl+Shift+E` | Edit text |
| `Ctrl+Shift+Space` | Start / pause / resume auto-scroll |
| `F1` | All shortcuts (while ScreenPrompt is focused) |
| `Ctrl+Shift+F1` | Panic close, works even when locked |

## Locked mode

Lock the overlay (`Ctrl+Shift+L` or the lock icon) when you're presenting, and it gets out of your way:

- **Clicks and scrolling go through** to the app below, everywhere on the overlay, including the lock icon.
- **To scroll your notes**, hold `Ctrl` and scroll over the overlay.
- **To unlock**, press `Esc` or `Ctrl`+click the lock icon. The bottom bar shows this while locked.
- **To edit quickly**, press `Ctrl+Shift+E`: it unlocks until you click away, then locks again.

## Auto-scroll and formatting

- **Auto-scroll**: `Ctrl+Shift+Space` (or ▶) starts and pauses it, and `Ctrl+Shift+,` / `.` change the speed.
- **Formatting**: Markdown formats as you type. Use `Ctrl+B` / `Ctrl+I` or the **T** button, and turn it off in Settings if you prefer plain text.

<details>
<summary><b>All shortcuts</b></summary>

These work anywhere, even while the overlay is locked or another app has focus:

| Shortcut | Action |
|---|---|
| `Ctrl+Shift+O` | Cycle opacity |
| `Ctrl+Shift+Q` | Quit |

These work while the overlay is focused (click it, or press `Ctrl+Shift+E` when locked), so they
don't override the same keys in your other apps:

| Shortcut | Action |
|---|---|
| `Ctrl+Shift+PageUp` / `PageDown` | Font size up / down |
| `Ctrl+Shift+Home` | Reset font size |
| `Ctrl+Shift+S` | Settings |
| `Ctrl+Shift+C` | Copy all text |
| `Ctrl+Shift+V` | Paste and replace all (undo with `Ctrl+Z` for a few seconds) |
| `Ctrl+Shift+Delete` | Clear all text (undo with `Ctrl+Z` for a few seconds) |
| `Ctrl+Shift+Arrows` | Nudge window 20px |
| `Ctrl+Shift+R` | Reset size and position |

**Position presets** work anywhere (layout is auto-detected, or set it in Settings)

| Position | QWERTY | QWERTZ |
|---|---|---|
| Top row | `Ctrl+Alt+7/8/9` | `Ctrl+Shift+7/8/9` |
| Middle row | `Ctrl+Alt+4/5/6` | `Ctrl+Shift+4/5/6` |
| Bottom row | `Ctrl+Alt+1/2/3` | `Ctrl+Shift+1/2/3` |

</details>

<details>
<summary><b>Build from source</b></summary>

Requires Node.js 20+ and [rustup](https://rustup.rs/), which installs the pinned Rust version
on the first build.

```bash
git clone https://github.com/dan0dev/ScreenPrompt.git
cd ScreenPrompt/screenprompt-tauri
npm install
npm run tauri build
```

The installer is written to `src-tauri/target/release/bundle/nsis/`.

**macOS (experimental):** run `npm run tauri:build:mac` instead. The app is written to
`src-tauri/target/release/bundle/macos/ScreenPrompt.app`. To check how macOS sees the running
window (hidden from capture, above other windows, no Dock icon), run
`swift scripts/macos-window-check.swift`.

</details>

## What ScreenPrompt does on your computer

ScreenPrompt uses a few system features that are worth knowing about. None of them records your
input or sends it anywhere.

**Windows**

- **Hidden from capture**: the overlay calls `SetWindowDisplayAffinity` with
  `WDA_EXCLUDEFROMCAPTURE`, so Windows leaves it out of screen shares, recordings, and
  screenshots.
- **Click-through lock**: locking marks the window as transparent to the mouse, so clicks and
  scrolling reach the app below.
- **Keyboard and mouse hooks, only while locked**: a locked window gets no input of its own, so
  ScreenPrompt installs two low-level hooks while it is locked and removes them when you unlock.
  The keyboard hook only reacts to `Esc` (to unlock) and passes every key through. The mouse hook
  only reacts to `Ctrl`+click on the lock icon and `Ctrl`+wheel over the overlay. Nothing is
  logged, stored, or sent anywhere.
- **Global shortcuts**: shortcuts that work anywhere, such as `Ctrl+Shift+H`, are registered with
  Windows. The rest only work while the overlay is focused.
- **Update check**: see [Privacy](#privacy).

**Mac (experimental)**

- **Hidden from capture**: the overlay sets `NSWindow.sharingType` to `.none`, which asks macOS and
  capture apps to leave it out of screen shares, recordings and screenshots. Its dialogs do the same.
- **Click-through lock**: locking makes the window ignore the mouse, so clicks and scrolling reach
  the app below.
- **An event tap, only while locked**: with your Accessibility permission, ScreenPrompt watches
  input while it is locked and stops when you unlock. It only reacts to `Esc` (to unlock, passing
  the key on), `Cmd`+click on the lock icon and `Cmd`+scroll over the overlay. Nothing is logged,
  stored, or sent anywhere.
- **Global shortcuts and a menu-bar icon**: shortcuts that work anywhere are registered with macOS.
  There's no Dock icon; the menu-bar icon shows, hides, unlocks and quits.
- **No network requests**: the Mac version doesn't check for updates.

## Privacy

Your notes and settings are stored only on your computer. ScreenPrompt has no telemetry, no analytics,
and no accounts.

This program will not transfer any information to other networked systems unless specifically
requested by the user or the person installing or operating it, with these exceptions:

- **Update check (Windows)**: on startup, ScreenPrompt asks the GitHub Releases API
  (`api.github.com`) for the latest version number. The request contains no notes, settings, or
  personal data, but GitHub sees your IP address, as with any web request. If a newer version is
  available, ScreenPrompt asks you before downloading it from GitHub. To turn the check off, open
  Settings and clear **Check for updates on startup**. GitHub's handling of the request is covered
  by the [GitHub Privacy Statement](https://docs.github.com/site-policy/privacy-policies/github-general-privacy-statement).
- **WebView2 during installation**: if your PC doesn't have Microsoft Edge WebView2 (Windows 11
  and most Windows 10 PCs already do), the installer downloads it from Microsoft. This is covered
  by the [Microsoft Privacy Statement](https://privacy.microsoft.com/privacystatement).

## Share your story

How do you use ScreenPrompt? Tell us in [this discussion](../../discussions/51): what you use it
for, how it feels, and what's missing. Many of the stories will appear on
[screenprompt.app](https://screenprompt.app) (only if you say it's OK).

---

[MIT License](LICENSE) · [Contributing](CONTRIBUTING.md)
