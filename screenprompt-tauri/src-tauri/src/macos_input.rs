// MIT License - Copyright (c) 2026 ScreenPrompt Contributors
// macOS (experimental): the locked-mode input tap, the counterpart of the Windows
// keyboard_hook.rs and mouse_hook.rs. Installed only while the overlay is locked.
//
// - Esc unlocks (emits "emergency-unlock") and still reaches the app you're in.
// - Cmd+click (or Ctrl+click) on the lock button unlocks; the click is kept from the
//   app behind. Every other click passes through.
// - Cmd+scroll (or Ctrl+scroll) over the overlay scrolls the notes (emits
//   "locked-scroll" with a Windows-style wheel delta) and is kept from the app behind.
//   Plain scrolling passes through.
// - Nothing is intercepted while the overlay is hidden, and nothing is logged or stored.
//
// A CGEventTap that can hold events back needs the Accessibility permission (System
// Settings > Privacy & Security > Accessibility). Without it, install_tap asks macOS to
// show the permission prompt and returns an error; the lock shortcut still unlocks.

use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};
use tauri::{AppHandle, Emitter, WebviewWindow};

type CFTypeRef = *const c_void;
type CFMachPortRef = *mut c_void;
type CFRunLoopRef = *mut c_void;
type CFRunLoopSourceRef = *mut c_void;
type CGEventRef = *mut c_void;
type CGEventTapProxy = *mut c_void;

#[repr(C)]
#[derive(Clone, Copy)]
struct CGPoint {
    x: f64,
    y: f64,
}

type TapCallback =
    extern "C" fn(CGEventTapProxy, u32, CGEventRef, *mut c_void) -> CGEventRef;

#[link(name = "ApplicationServices", kind = "framework")]
extern "C" {
    fn CGEventTapCreate(
        tap: u32,
        place: u32,
        options: u32,
        events_of_interest: u64,
        callback: TapCallback,
        user_info: *mut c_void,
    ) -> CFMachPortRef;
    fn CGEventTapEnable(tap: CFMachPortRef, enable: bool);
    fn CGEventGetLocation(event: CGEventRef) -> CGPoint;
    fn CGEventGetFlags(event: CGEventRef) -> u64;
    fn CGEventGetIntegerValueField(event: CGEventRef, field: u32) -> i64;
    fn AXIsProcessTrustedWithOptions(options: CFTypeRef) -> bool;
    static kAXTrustedCheckOptionPrompt: CFTypeRef;
}

#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    fn CFMachPortCreateRunLoopSource(
        allocator: CFTypeRef,
        port: CFMachPortRef,
        order: isize,
    ) -> CFRunLoopSourceRef;
    fn CFMachPortInvalidate(port: CFMachPortRef);
    fn CFRunLoopGetCurrent() -> CFRunLoopRef;
    fn CFRunLoopAddSource(rl: CFRunLoopRef, source: CFRunLoopSourceRef, mode: CFTypeRef);
    fn CFRunLoopRun();
    fn CFRunLoopStop(rl: CFRunLoopRef);
    fn CFRelease(cf: CFTypeRef);
    fn CFDictionaryCreate(
        allocator: CFTypeRef,
        keys: *const CFTypeRef,
        values: *const CFTypeRef,
        count: isize,
        key_callbacks: *const c_void,
        value_callbacks: *const c_void,
    ) -> CFTypeRef;
    static kCFRunLoopCommonModes: CFTypeRef;
    static kCFBooleanTrue: CFTypeRef;
    static kCFTypeDictionaryKeyCallBacks: c_void;
    static kCFTypeDictionaryValueCallBacks: c_void;
}

const SESSION_EVENT_TAP: u32 = 1;
const HEAD_INSERT_EVENT_TAP: u32 = 0;
const TAP_OPTION_DEFAULT: u32 = 0;

const LEFT_MOUSE_DOWN: u32 = 1;
const LEFT_MOUSE_UP: u32 = 2;
const KEY_DOWN: u32 = 10;
const SCROLL_WHEEL: u32 = 22;
const TAP_DISABLED_BY_TIMEOUT: u32 = 0xFFFF_FFFE;
const TAP_DISABLED_BY_USER_INPUT: u32 = 0xFFFF_FFFF;

const FLAG_CONTROL: u64 = 0x0004_0000;
const FLAG_COMMAND: u64 = 0x0010_0000;

const FIELD_KEYCODE: u32 = 9;
const FIELD_SCROLL_DELTA_AXIS_1: u32 = 11; // lines (mouse wheel)
const FIELD_SCROLL_POINT_DELTA_AXIS_1: u32 = 96; // points (trackpad)
const FIELD_SCROLL_IS_CONTINUOUS: u32 = 88;

const KEYCODE_ESCAPE: i64 = 53;

// The frontend scrolls 3 lines per 120 "wheel delta", the Windows convention
const WHEEL_DELTA_PER_LINE: f64 = 40.0;
// Trackpad points per Windows-style line, roughly one line of notes text
const POINTS_PER_LINE: f64 = 28.0;

static TAP: AtomicUsize = AtomicUsize::new(0);
static RUN_LOOP: AtomicUsize = AtomicUsize::new(0);
static INSTALL_LOCK: OnceLock<Mutex<()>> = OnceLock::new();
static APP_HANDLE: OnceLock<Mutex<Option<AppHandle>>> = OnceLock::new();

// Window frame in global points (top-left origin, like CGEvent locations), and the
// backing scale, so the frontend's physical-pixel unlock zone can be converted
static WIN_X: AtomicI32 = AtomicI32::new(0);
static WIN_Y: AtomicI32 = AtomicI32::new(0);
static WIN_W: AtomicI32 = AtomicI32::new(0);
static WIN_H: AtomicI32 = AtomicI32::new(0);
static SCALE_BITS: AtomicU64 = AtomicU64::new(0x3FF0_0000_0000_0000); // 1.0
static VISIBLE: AtomicBool = AtomicBool::new(true);

// Lock button bounds in physical pixels relative to the window (sent by BottomBar)
static UNLOCK_X: AtomicI32 = AtomicI32::new(0);
static UNLOCK_Y: AtomicI32 = AtomicI32::new(0);
static UNLOCK_W: AtomicI32 = AtomicI32::new(0);
static UNLOCK_H: AtomicI32 = AtomicI32::new(0);

// Set when a button-down is held back, so its button-up is held back too
static SWALLOW_UP: AtomicBool = AtomicBool::new(false);

// Whether the Accessibility prompt was already shown this launch
static PROMPTED: AtomicBool = AtomicBool::new(false);

fn install_lock() -> &'static Mutex<()> {
    INSTALL_LOCK.get_or_init(|| Mutex::new(()))
}

fn app_handle() -> &'static Mutex<Option<AppHandle>> {
    APP_HANDLE.get_or_init(|| Mutex::new(None))
}

fn emit<S: serde::Serialize + Clone>(event: &str, payload: S) {
    if let Ok(guard) = app_handle().lock() {
        if let Some(ref handle) = *guard {
            let _ = handle.emit(event, payload);
        }
    }
}

fn scale() -> f64 {
    f64::from_bits(SCALE_BITS.load(Ordering::Relaxed))
}

/// Record the window's frame. Called on install and whenever it moves or resizes
/// (on the main thread, where reading the frame is safe).
pub fn update_frame(window: &WebviewWindow) {
    let (Ok(pos), Ok(size), Ok(factor)) =
        (window.outer_position(), window.outer_size(), window.scale_factor())
    else {
        return;
    };
    if factor <= 0.0 {
        return;
    }
    WIN_X.store((pos.x as f64 / factor).round() as i32, Ordering::Relaxed);
    WIN_Y.store((pos.y as f64 / factor).round() as i32, Ordering::Relaxed);
    WIN_W.store((size.width as f64 / factor).round() as i32, Ordering::Relaxed);
    WIN_H.store((size.height as f64 / factor).round() as i32, Ordering::Relaxed);
    SCALE_BITS.store(factor.to_bits(), Ordering::Relaxed);
}

pub fn set_visible(visible: bool) {
    VISIBLE.store(visible, Ordering::Relaxed);
}

pub fn set_unlock_zone(x: i32, y: i32, width: i32, height: i32) {
    UNLOCK_X.store(x, Ordering::Relaxed);
    UNLOCK_Y.store(y, Ordering::Relaxed);
    UNLOCK_W.store(width, Ordering::Relaxed);
    UNLOCK_H.store(height, Ordering::Relaxed);
}

fn in_rect(pt: CGPoint, x: f64, y: f64, w: f64, h: f64) -> bool {
    w > 0.0 && h > 0.0 && pt.x >= x && pt.x <= x + w && pt.y >= y && pt.y <= y + h
}

fn over_window(pt: CGPoint) -> bool {
    in_rect(
        pt,
        WIN_X.load(Ordering::Relaxed) as f64,
        WIN_Y.load(Ordering::Relaxed) as f64,
        WIN_W.load(Ordering::Relaxed) as f64,
        WIN_H.load(Ordering::Relaxed) as f64,
    )
}

fn over_unlock_zone(pt: CGPoint) -> bool {
    let s = scale();
    in_rect(
        pt,
        WIN_X.load(Ordering::Relaxed) as f64 + UNLOCK_X.load(Ordering::Relaxed) as f64 / s,
        WIN_Y.load(Ordering::Relaxed) as f64 + UNLOCK_Y.load(Ordering::Relaxed) as f64 / s,
        UNLOCK_W.load(Ordering::Relaxed) as f64 / s,
        UNLOCK_H.load(Ordering::Relaxed) as f64 / s,
    )
}

/// A scroll event as the Windows-style wheel delta the frontend expects (120 = 3 lines).
/// Trackpads (continuous) report points, mouse wheels whole lines.
fn wheel_delta(continuous: bool, points: i64, lines: i64) -> i32 {
    let lines = if continuous {
        points as f64 / POINTS_PER_LINE
    } else {
        lines as f64
    };
    (lines * WHEEL_DELTA_PER_LINE).round() as i32
}

fn modifier_held(event: CGEventRef) -> bool {
    unsafe { CGEventGetFlags(event) & (FLAG_COMMAND | FLAG_CONTROL) != 0 }
}

extern "C" fn tap_callback(
    _proxy: CGEventTapProxy,
    event_type: u32,
    event: CGEventRef,
    _user_info: *mut c_void,
) -> CGEventRef {
    // macOS switches a slow or interrupted tap off; switch it back on
    if event_type == TAP_DISABLED_BY_TIMEOUT || event_type == TAP_DISABLED_BY_USER_INPUT {
        let tap = TAP.load(Ordering::Relaxed);
        if tap != 0 {
            unsafe { CGEventTapEnable(tap as CFMachPortRef, true) };
        }
        return event;
    }

    match event_type {
        KEY_DOWN => {
            let keycode = unsafe { CGEventGetIntegerValueField(event, FIELD_KEYCODE) };
            if keycode == KEYCODE_ESCAPE {
                emit("emergency-unlock", ());
            }
            event // Esc still reaches the app you're in
        }
        LEFT_MOUSE_UP => {
            if SWALLOW_UP.swap(false, Ordering::Relaxed) {
                std::ptr::null_mut()
            } else {
                event
            }
        }
        LEFT_MOUSE_DOWN => {
            if VISIBLE.load(Ordering::Relaxed) && modifier_held(event) {
                let pt = unsafe { CGEventGetLocation(event) };
                if over_unlock_zone(pt) {
                    emit("emergency-unlock", ());
                    SWALLOW_UP.store(true, Ordering::Relaxed);
                    return std::ptr::null_mut();
                }
            }
            event
        }
        SCROLL_WHEEL => {
            if VISIBLE.load(Ordering::Relaxed) && modifier_held(event) {
                let pt = unsafe { CGEventGetLocation(event) };
                if over_window(pt) {
                    let (continuous, points, lines) = unsafe {
                        (
                            CGEventGetIntegerValueField(event, FIELD_SCROLL_IS_CONTINUOUS) != 0,
                            CGEventGetIntegerValueField(event, FIELD_SCROLL_POINT_DELTA_AXIS_1),
                            CGEventGetIntegerValueField(event, FIELD_SCROLL_DELTA_AXIS_1),
                        )
                    };
                    let delta = wheel_delta(continuous, points, lines);
                    if delta != 0 {
                        emit("locked-scroll", delta);
                    }
                    return std::ptr::null_mut();
                }
            }
            event
        }
        _ => event,
    }
}

/// Whether ScreenPrompt may watch input, optionally asking macOS to show the prompt
pub fn accessibility_trusted(prompt: bool) -> bool {
    // The prompt is a system window, and it would show in a screen share: ask once per
    // launch at most (the first lock), never again on every lock
    let prompt = prompt && !PROMPTED.swap(true, Ordering::Relaxed);
    unsafe {
        if !prompt {
            return AXIsProcessTrustedWithOptions(std::ptr::null());
        }
        let keys = [kAXTrustedCheckOptionPrompt];
        let values = [kCFBooleanTrue];
        let options = CFDictionaryCreate(
            std::ptr::null(),
            keys.as_ptr(),
            values.as_ptr(),
            1,
            &kCFTypeDictionaryKeyCallBacks as *const c_void,
            &kCFTypeDictionaryValueCallBacks as *const c_void,
        );
        let trusted = AXIsProcessTrustedWithOptions(options);
        if !options.is_null() {
            CFRelease(options);
        }
        trusted
    }
}

pub fn install_tap(window: &WebviewWindow, app: AppHandle) -> Result<(), String> {
    let _guard = install_lock().lock().map_err(|e| format!("Lock error: {}", e))?;
    if TAP.load(Ordering::Relaxed) != 0 {
        return Ok(());
    }

    update_frame(window);
    *app_handle().lock().map_err(|e| format!("Lock error: {}", e))? = Some(app);

    if !accessibility_trusted(true) {
        return Err("Accessibility permission needed (System Settings > Privacy & Security > Accessibility)".into());
    }

    let (tx, rx) = std::sync::mpsc::channel::<Result<(), String>>();
    std::thread::spawn(move || unsafe {
        let mask = (1u64 << LEFT_MOUSE_DOWN)
            | (1u64 << LEFT_MOUSE_UP)
            | (1u64 << KEY_DOWN)
            | (1u64 << SCROLL_WHEEL);
        let tap = CGEventTapCreate(
            SESSION_EVENT_TAP,
            HEAD_INSERT_EVENT_TAP,
            TAP_OPTION_DEFAULT,
            mask,
            tap_callback,
            std::ptr::null_mut(),
        );
        if tap.is_null() {
            let _ = tx.send(Err("CGEventTapCreate failed (Accessibility permission?)".into()));
            return;
        }
        let source = CFMachPortCreateRunLoopSource(std::ptr::null(), tap, 0);
        let run_loop = CFRunLoopGetCurrent();
        CFRunLoopAddSource(run_loop, source, kCFRunLoopCommonModes);
        CGEventTapEnable(tap, true);
        TAP.store(tap as usize, Ordering::Relaxed);
        RUN_LOOP.store(run_loop as usize, Ordering::Relaxed);
        let _ = tx.send(Ok(()));

        CFRunLoopRun(); // Until uninstall_tap stops it

        CFMachPortInvalidate(tap);
        CFRelease(source as CFTypeRef);
        CFRelease(tap as CFTypeRef);
    });

    rx.recv()
        .map_err(|e| format!("Tap thread communication error: {}", e))?
}

pub fn uninstall_tap() -> Result<(), String> {
    let _guard = install_lock().lock().map_err(|e| format!("Lock error: {}", e))?;
    let tap = TAP.swap(0, Ordering::Relaxed);
    let run_loop = RUN_LOOP.swap(0, Ordering::Relaxed);
    SWALLOW_UP.store(false, Ordering::Relaxed);
    if tap != 0 {
        unsafe { CGEventTapEnable(tap as CFMachPortRef, false) };
    }
    if run_loop != 0 {
        unsafe { CFRunLoopStop(run_loop as CFRunLoopRef) };
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pt(x: f64, y: f64) -> CGPoint {
        CGPoint { x, y }
    }

    // The atomics are shared, so everything that sets them runs in one test
    #[test]
    fn hit_testing_follows_window_scale_and_zone() {
        // Window at (100, 200) points, 400x200, on a 2x (Retina) display
        WIN_X.store(100, Ordering::Relaxed);
        WIN_Y.store(200, Ordering::Relaxed);
        WIN_W.store(400, Ordering::Relaxed);
        WIN_H.store(200, Ordering::Relaxed);
        SCALE_BITS.store(2.0f64.to_bits(), Ordering::Relaxed);
        // Lock button at (360, 170)..(392, 194) CSS px = physical px / 2
        set_unlock_zone(720, 340, 64, 48);

        assert!(over_window(pt(100.0, 200.0)));
        assert!(over_window(pt(500.0, 400.0)));
        assert!(!over_window(pt(99.0, 250.0)));
        assert!(!over_window(pt(300.0, 401.0)));

        assert!(over_unlock_zone(pt(460.0, 370.0))); // 100+360, 200+170
        assert!(over_unlock_zone(pt(492.0, 394.0)));
        assert!(!over_unlock_zone(pt(459.0, 380.0)));
        assert!(!over_unlock_zone(pt(480.0, 395.0)));

        // At 1x the same physical zone is twice as large in points
        SCALE_BITS.store(1.0f64.to_bits(), Ordering::Relaxed);
        assert!(over_unlock_zone(pt(100.0 + 760.0, 200.0 + 360.0)));

        // No zone reported yet: Cmd+click never unlocks by accident
        set_unlock_zone(0, 0, 0, 0);
        assert!(!over_unlock_zone(pt(460.0, 370.0)));
    }

    #[test]
    fn wheel_notches_scroll_one_line_each() {
        // One notch up = 40, so the frontend scrolls -40/120*3 = -1 line
        assert_eq!(wheel_delta(false, 0, 1), 40);
        assert_eq!(wheel_delta(false, 0, -3), -120);
    }

    #[test]
    fn trackpad_points_scroll_about_as_far() {
        assert_eq!(wheel_delta(true, 28, 0), 40);
        assert_eq!(wheel_delta(true, -56, 0), -80);
        assert_eq!(wheel_delta(true, 0, 0), 0);
    }
}
