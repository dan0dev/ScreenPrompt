// MIT License - Copyright (c) 2026 ScreenPrompt Contributors
// macOS window integration (experimental)
//
// Hiding from capture: macOS has no public API that guarantees it. NSWindow.sharingType
// = .none (what Tauri's content protection sets) asks capture apps to leave the window
// out. Tested on macOS 26.7.3: hidden from Zoom, Google Meet in Chrome and Microsoft
// Teams screen sharing. Apps that capture through ScreenCaptureKit may ignore it on
// macOS 15+, so treat every other app and macOS version as untested.

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{class, msg_send};
use std::ffi::CString;
use tauri::{AppHandle, Manager, WebviewWindow};

// NSWindowCollectionBehavior bits
const CAN_JOIN_ALL_SPACES: usize = 1 << 0;
const STATIONARY: usize = 1 << 4;
const IGNORES_CYCLE: usize = 1 << 6;
const FULL_SCREEN_AUXILIARY: usize = 1 << 8;

// NSStatusWindowLevel: above normal and floating windows, so the notes stay on top of
// other apps' always-on-top windows too, but below menus and the screen saver
const STATUS_WINDOW_LEVEL: isize = 25;

fn ns_window(window: &WebviewWindow) -> Result<*mut AnyObject, String> {
    window
        .ns_window()
        .map(|ptr| ptr as *mut AnyObject)
        .map_err(|e| format!("Failed to get NSWindow: {}", e))
}

/// Ask capture apps to leave the window out (NSWindow.sharingType = .none)
pub fn apply_capture_exclusion(window: &WebviewWindow) -> Result<(), String> {
    window
        .set_content_protected(true)
        .map_err(|e| format!("set_content_protected failed: {}", e))
}

/// Local builds only (see lib.rs): show the window in capture again, or hide it
pub fn set_capture_visible(window: &WebviewWindow, visible: bool) -> Result<(), String> {
    window
        .set_content_protected(!visible)
        .map_err(|e| format!("set_content_protected failed: {}", e))
}

/// Read back the window's sharingType (0 = none, 1 = readOnly), to check that nothing
/// (like hiding the Dock icon) has reset it
pub fn sharing_type(window: &WebviewWindow) -> Result<usize, String> {
    let ns = ns_window(window)?;
    Ok(unsafe { msg_send![ns, sharingType] })
}

/// Click-through: the window ignores the mouse, so clicks and scrolling reach the app behind
pub fn set_click_through(window: &WebviewWindow, enabled: bool) -> Result<(), String> {
    window
        .set_ignore_cursor_events(enabled)
        .map_err(|e| format!("set_ignore_cursor_events failed: {}", e))
}

/// Make the window behave like an overlay: on every Space, over full-screen apps, out of
/// the Cmd+` window cycle, and above floating windows. Must run on the main thread.
pub fn configure_overlay(window: &WebviewWindow) -> Result<(), String> {
    let ns = ns_window(window)?;
    let behavior = CAN_JOIN_ALL_SPACES | STATIONARY | IGNORES_CYCLE | FULL_SCREEN_AUXILIARY;
    unsafe {
        let _: () = msg_send![ns, setCollectionBehavior: behavior];
        let _: () = msg_send![ns, setLevel: STATUS_WINDOW_LEVEL];
    }
    Ok(())
}

fn ns_string(text: &str) -> Retained<AnyObject> {
    // NUL can't be in a C string; drop it rather than fail the dialog
    let c = CString::new(text.replace('\0', "")).unwrap_or_default();
    unsafe { msg_send![class!(NSString), stringWithUTF8String: c.as_ptr()] }
}

/// A plain info dialog (NSAlert) that is itself hidden from capture, like the overlay:
/// the first-run notice and "what's new" must not pop up in a screen share. Blocks
/// until dismissed; call it off the main thread (it hops there to run the alert).
pub fn show_info_dialog(app: &AppHandle, heading: String, content: String, button: String) -> Result<(), String> {
    let (tx, rx) = std::sync::mpsc::channel::<()>();
    let overlay = app.get_webview_window("main").and_then(|w| ns_window(&w).ok()).map(|p| p as usize);
    app.run_on_main_thread(move || {
        unsafe {
            // A modal alert runs at the modal-panel level (8), below the overlay (25):
            // drop the overlay to normal while it's open, so it can't cover the alert
            if let Some(ns) = overlay {
                let _: () = msg_send![ns as *mut AnyObject, setLevel: 0isize];
            }
            let alert: Retained<AnyObject> = msg_send![class!(NSAlert), new];
            let _: () = msg_send![&*alert, setMessageText: &*ns_string(&heading)];
            let _: () = msg_send![&*alert, setInformativeText: &*ns_string(&content)];
            let _: *mut AnyObject = msg_send![&*alert, addButtonWithTitle: &*ns_string(&button)];
            let window: *mut AnyObject = msg_send![&*alert, window];
            if !window.is_null() {
                let _: () = msg_send![window, setSharingType: 0usize];
            }
            // No Dock icon: bring the app forward, or the alert can open behind other apps
            let ns_app: *mut AnyObject = msg_send![class!(NSApplication), sharedApplication];
            let _: () = msg_send![ns_app, activateIgnoringOtherApps: true];
            let _: isize = msg_send![&*alert, runModal];
            if let Some(ns) = overlay {
                let _: () = msg_send![ns as *mut AnyObject, setLevel: STATUS_WINDOW_LEVEL];
            }
        }
        let _ = tx.send(());
    })
    .map_err(|e| format!("Failed to show dialog: {}", e))?;
    rx.recv().map_err(|e| format!("Dialog failed: {}", e))
}
