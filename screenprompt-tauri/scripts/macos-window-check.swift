// MIT License - Copyright (c) 2026 ScreenPrompt Contributors
//
// macOS (experimental): read-only check of how macOS sees a running ScreenPrompt.
// Draws nothing and changes nothing; it only reads the window list.
//
//   swift screenprompt-tauri/scripts/macos-window-check.swift
//
// Checks each ScreenPrompt window for:
//   - sharing state 0 (NSWindow.sharingType = .none: asks capture apps to leave it out)
//   - window layer 25 (NSStatusWindowLevel: above other apps' floating windows)
// and that the app runs without a Dock icon (activation policy: accessory).
//
// This is not proof it's hidden from every app: ScreenCaptureKit apps may ignore the
// sharing state on macOS 15+. Test real shares too (see docs/macos-feasibility.md).

import AppKit
import CoreGraphics

let ownerName = CommandLine.arguments.dropFirst().first ?? "ScreenPrompt"
var failures = 0

func check(_ ok: Bool, _ label: String) {
    print("\(ok ? "PASS" : "FAIL")  \(label)")
    if !ok { failures += 1 }
}

let apps = NSWorkspace.shared.runningApplications.filter {
    $0.localizedName == ownerName || $0.bundleIdentifier == "com.screenprompt.app"
}
guard let app = apps.first else {
    print("FAIL  \(ownerName) is not running")
    exit(1)
}
print("macOS \(ProcessInfo.processInfo.operatingSystemVersionString)")
print("\(ownerName) pid \(app.processIdentifier), \(app.bundleURL?.path ?? "?")")
check(app.activationPolicy == .accessory, "no Dock icon (activation policy accessory)")

let info = CGWindowListCopyWindowInfo([.optionAll], kCGNullWindowID) as? [[String: Any]] ?? []
let windows = info.filter { ($0[kCGWindowOwnerPID as String] as? pid_t) == app.processIdentifier }
// Everything ScreenPrompt draws on screen (the overlay, and any dialog it shows) must be
// hidden from capture and above other apps. Off-screen helper windows are never drawn.
// The menu-bar icon is in the menu bar, which shows in every share anyway.
let shown = windows.filter {
    let bounds = $0[kCGWindowBounds as String] as? [String: CGFloat] ?? [:]
    let onScreen = $0[kCGWindowIsOnscreen as String] as? Bool ?? false
    return onScreen && (bounds["Width"] ?? 0) >= 150 && (bounds["Height"] ?? 0) >= 100
}
check(!shown.isEmpty, "overlay window on screen (\(windows.count) windows in total, \(shown.count) shown)")

for window in shown {
    let sharing = window[kCGWindowSharingState as String] as? Int ?? -1
    let layer = window[kCGWindowLayer as String] as? Int ?? -1
    let bounds = window[kCGWindowBounds as String] as? [String: CGFloat] ?? [:]
    let size = "\(Int(bounds["Width"] ?? 0))x\(Int(bounds["Height"] ?? 0)) at \(Int(bounds["X"] ?? 0)),\(Int(bounds["Y"] ?? 0))"
    print("      window \(window[kCGWindowNumber as String] ?? "?"): \(size)")
    check(sharing == 0, "sharing state 0 (hidden from capture), got \(sharing)")
    // The overlay sits at 25 (status level); a dialog runs at 8 (modal panel) while the
    // overlay steps down to 0 under it
    check(layer == 25 || layer == 8, "window layer 25 (overlay) or 8 (dialog), got \(layer)")
}

print(failures == 0 ? "All checks passed" : "\(failures) check(s) failed")
exit(failures == 0 ? 0 : 1)
