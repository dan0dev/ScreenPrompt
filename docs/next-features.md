# Next features (soon)

Planned work for upcoming releases. Nothing here is scheduled for a release yet.

---

## 1. Jump between sections (#61)

**Problem:** People recording multi-part tutorials keep one long script in the note. Mid-take, they lose their place and have to scroll or search back to the current shot, which breaks the recording.

**Plan:** Use the Markdown headings already in the note as sections.

- Hotkeys jump to the 1st–9th heading, plus next/previous heading for longer scripts.
- Optional: a small list of the note's headings, in document order, that can be clicked.
- Auto-scroll starts from the section that was jumped to.
- No new storage needed. Sections come from the note's text.

**Hotkey note:** Don't use plain `Ctrl+1…9` as a global hotkey, because it would take those keys away from browsers, Slack and other apps. Use `Ctrl+Shift+…` or `Ctrl+Alt+…` instead, like the existing `CmdOrCtrl+Shift+*` hotkeys.

Issue: https://github.com/dan0dev/ScreenPrompt/issues/61

---

## 2. Multiple tabs (separate notes)

**Goal:** Keep several notes side by side, for example one per video, meeting or script, and switch between them quickly.

- A tab bar with the tabs named after the first line of each note. Tabs can be added, closed and renamed.
- Each tab remembers its own text and scroll position.
- A hotkey cycles to the next or previous tab.
- **Storage change:** the config holds one `text` string today (`types.ts`). It needs to become a list of notes plus the active note's id. Existing users' `text` moves into the first tab on upgrade, so nothing is lost.
- Works together with #1: tabs switch between notes, and sections jump within the current note.

---

## 3. Prompt export

**Goal:** Get a prompt (note) out of the app as a file.

- Export the current tab as `.md` or `.txt` through a save dialog.
- Optional: export all tabs at once, either as one file or as one file per tab.
- Optional: "Copy to clipboard" for a quick paste.
- Later, possibly: import a `.md` or `.txt` file into a new tab.

---

## 4. Remove SignPath (cleanup)

SignPath rejected the project (2026-11-29), so releases stay unsigned. Remove what's left of it:

- `.signpath/` folder (the `app-exe.xml` and `installer.xml` artifact configurations)
- `.github/workflows/release.yml`: the two `signpath/github-action-submit-signing-request` steps, the `SIGN` flag and the SignPath notes in the header comment. Keep the plain unsigned build.
- ~~`CONTRIBUTING.md`: the SignPath steps in the release process~~ (done)
- GitHub repo settings: delete the `SIGNPATH_API_TOKEN` secret and the `SIGNPATH_*` variables

---

## Open questions

- Hotkeys: which modifiers go to sections and which to tabs, so they don't clash?
- Tabs UI: is there room for a tab bar in the small overlay, or should it be a dropdown or sidebar list?
- Export: Markdown only, or also plain text with the formatting removed?
