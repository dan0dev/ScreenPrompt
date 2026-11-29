// MIT License - Copyright (c) 2026 ScreenPrompt Contributors

#[cfg(windows)]
mod dialog;
#[cfg(windows)]
mod windows_api;
#[cfg(windows)]
mod mouse_hook;
#[cfg(windows)]
mod keyboard_hook;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
mod macos_input;

use tauri::{Manager, WebviewWindow};

#[cfg(not(any(windows, target_os = "macos")))]
const UNSUPPORTED: &str = "ScreenPrompt runs on Windows and (experimentally) macOS";

#[tauri::command]
fn show_ethical_notice() -> String {
    #[cfg(target_os = "macos")]
    let platform_note = "macOS SUPPORT IS EXPERIMENTAL\n\
     Hiding from screen sharing was tested on macOS 26.7.3 with Zoom, Google Meet\n\
     in Chrome and Microsoft Teams. macOS has no guaranteed way to hide a window,\n\
     so other apps, other macOS versions and future updates may show it.\n\
     Test your own setup before you rely on it.\n\n";
    #[cfg(not(target_os = "macos"))]
    let platform_note = "";

    let notice = "ScreenPrompt is intended for legitimate use only, such as:\n\
     - Presentations and meetings\n\
     - Content creation\n\
     - Personal productivity\n\n\
     DO NOT use this software for:\n\
     - Cheating on exams or assessments\n\
     - Violating academic integrity policies\n\
     - Breaking terms of service of any platform\n\
     - Any illegal activities\n\n\
     You are solely responsible for how you use this software.\n\n\
     Your notes never leave this computer. No data collection, no telemetry.\n\
     {network}\n\n\
     By clicking OK, you acknowledge that you understand and agree to use\n\
     this software responsibly and ethically.";

    // macOS (experimental) doesn't check for updates, so it makes no requests at all
    #[cfg(target_os = "macos")]
    let network = "The macOS version makes no network requests (no update checks yet).";
    #[cfg(not(target_os = "macos"))]
    let network = "The only network request is the update check against GitHub releases,\n\
     which you can turn off in Settings.";

    format!("{}{}", platform_note, notice.replace("{network}", network))
}

#[tauri::command]
fn apply_capture_exclusion(window: WebviewWindow) -> Result<(), String> {
    #[cfg(windows)]
    return windows_api::apply_capture_exclusion(window);
    #[cfg(target_os = "macos")]
    return macos::apply_capture_exclusion(&window);
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        let _ = window;
        Err(UNSUPPORTED.to_string())
    }
}

/// Official releases are built by GitHub Actions, which sets GITHUB_ACTIONS=true;
/// read at compile time (build.rs rebuilds when it changes)
fn official_release() -> bool {
    option_env!("GITHUB_ACTIONS") == Some("true")
}

/// Local builds only (dev, or built on your own PC), for screenshots of the app
/// itself: the official release refuses, so the app users install can never be
/// made to show up in a screen share
#[tauri::command]
fn set_capture_visible(window: WebviewWindow, visible: bool) -> Result<(), String> {
    if official_release() {
        return Err("Not available in official releases".to_string());
    }
    #[cfg(windows)]
    return windows_api::set_capture_visible(window, visible);
    #[cfg(target_os = "macos")]
    return macos::set_capture_visible(&window, visible);
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        let _ = (window, visible);
        Err(UNSUPPORTED.to_string())
    }
}

#[tauri::command]
fn set_click_through(window: WebviewWindow, enabled: bool) -> Result<(), String> {
    #[cfg(windows)]
    return windows_api::set_click_through(window, enabled);
    #[cfg(target_os = "macos")]
    return macos::set_click_through(&window, enabled);
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        let _ = (window, enabled);
        Err(UNSUPPORTED.to_string())
    }
}

/// Locked-mode mouse handling (Windows: low-level mouse hook; macOS: the input tap,
/// which also covers Esc)
#[tauri::command]
fn install_scroll_hook(window: WebviewWindow) -> Result<(), String> {
    #[cfg(windows)]
    return mouse_hook::install_hook(window);
    #[cfg(target_os = "macos")]
    {
        let app = window.app_handle().clone();
        macos_input::install_tap(&window, app)
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        let _ = window;
        Err(UNSUPPORTED.to_string())
    }
}

#[tauri::command]
fn uninstall_scroll_hook() -> Result<(), String> {
    #[cfg(windows)]
    return mouse_hook::uninstall_hook();
    #[cfg(target_os = "macos")]
    return macos_input::uninstall_tap();
    #[cfg(not(any(windows, target_os = "macos")))]
    Ok(())
}

#[tauri::command]
fn set_unlock_zone(x: i32, y: i32, width: i32, height: i32) {
    #[cfg(windows)]
    mouse_hook::set_unlock_zone(x, y, width, height);
    #[cfg(target_os = "macos")]
    macos_input::set_unlock_zone(x, y, width, height);
    #[cfg(not(any(windows, target_os = "macos")))]
    let _ = (x, y, width, height);
}

/// Esc to unlock (Windows: low-level keyboard hook; macOS: already part of the input
/// tap installed by install_scroll_hook, so nothing to do here)
#[tauri::command]
fn install_keyboard_hook(app_handle: tauri::AppHandle) -> Result<(), String> {
    #[cfg(windows)]
    return keyboard_hook::install_hook(app_handle);
    #[cfg(not(windows))]
    {
        let _ = app_handle;
        Ok(())
    }
}

#[tauri::command]
fn uninstall_keyboard_hook() -> Result<(), String> {
    #[cfg(windows)]
    return keyboard_hook::uninstall_hook();
    #[cfg(not(windows))]
    Ok(())
}

/// The overlay was shown or hidden. macOS: the input tap leaves clicks and scrolling
/// alone while hidden, and hiding from capture is applied again after showing
#[tauri::command]
fn set_overlay_visible(window: WebviewWindow, visible: bool) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        macos_input::set_visible(visible);
        if visible {
            macos::apply_capture_exclusion(&window)?;
            macos::configure_overlay(&window)?;
        }
    }
    #[cfg(not(target_os = "macos"))]
    let _ = (window, visible);
    Ok(())
}

/// macOS: whether the window still asks to be left out of capture (sharingType = .none)
#[tauri::command]
fn capture_exclusion_status(window: WebviewWindow) -> Result<String, String> {
    #[cfg(target_os = "macos")]
    return macos::sharing_type(&window).map(|t| if t == 0 { "hidden".into() } else { format!("visible ({})", t) });
    #[cfg(not(target_os = "macos"))]
    {
        let _ = window;
        Ok("hidden".into())
    }
}

/// macOS: whether ScreenPrompt has the Accessibility permission (Esc, Cmd+click and
/// Cmd+scroll while locked need it). Always true elsewhere.
#[tauri::command]
fn input_permission_granted() -> bool {
    #[cfg(target_os = "macos")]
    return macos_input::accessibility_trusted(false);
    #[cfg(not(target_os = "macos"))]
    true
}

/// The native, capture-excluded info dialog ("what's new"; on macOS the first-run
/// notice too). Windows: a task dialog with links; macOS: an alert, links as text.
#[tauri::command]
async fn show_info_dialog(
    window: WebviewWindow,
    title: String,
    heading: String,
    content: String,
    footer: String,
    button: String,
) -> Result<(), String> {
    #[cfg(windows)]
    {
        let owner = window.hwnd().map_err(|e| format!("Failed to get HWND: {}", e))?.0 as isize;
        // The dialog runs its own modal loop; keep it off the main thread
        tauri::async_runtime::spawn_blocking(move || {
            dialog::show_info(owner, &title, &heading, &content, &footer, &button)
        })
        .await
        .map_err(|e| format!("Dialog thread failed: {}", e))?
    }
    #[cfg(target_os = "macos")]
    {
        let _ = (title, footer);
        let app = window.app_handle().clone();
        tauri::async_runtime::spawn_blocking(move || macos::show_info_dialog(&app, heading, content, button))
            .await
            .map_err(|e| format!("Dialog thread failed: {}", e))?
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        let _ = (window, title, heading, content, footer, button);
        Err(UNSUPPORTED.to_string())
    }
}

#[tauri::command]
fn detect_keyboard_layout() -> String {
    #[cfg(windows)]
    {
        // GetKeyboardLayout returns the active input locale for the current thread.
        // The low word is the language identifier.
        // Hungarian: 0x040E, English-US: 0x0409, English-UK: 0x0809
        use windows::Win32::UI::Input::KeyboardAndMouse::GetKeyboardLayout;
        let hkl = unsafe { GetKeyboardLayout(0) };
        let lang_id = (hkl.0 as u32) & 0xFFFF;
        if lang_id == 0x040E {
            "hu".to_string()
        } else {
            "en".to_string()
        }
    }
    #[cfg(not(windows))]
    {
        "en".to_string()
    }
}

/// Runs the downloaded installer as an in-place update: `/UPDATE` installs over the current
/// version instead of uninstalling it first, `/P` shows only a progress bar, and `/R` starts
/// ScreenPrompt again when it's done. The installer closes the running app itself if it is still
/// open. These switches come from Tauri's NSIS installer template.
#[tauri::command]
fn launch_update_installer(path: String) -> Result<(), String> {
    std::process::Command::new(&path)
        .args(["/P", "/UPDATE", "/R"])
        .spawn()
        .map_err(|e| format!("Failed to launch installer: {}", e))?;
    Ok(())
}

#[tauri::command]
fn check_windows_version() -> Result<String, String> {
    #[cfg(windows)]
    {
        windows_api::check_windows_version()
    }
    #[cfg(not(windows))]
    {
        Err("ScreenPrompt only supports Windows 10 Build 2004+ or Windows 11".to_string())
    }
}

/// macOS (experimental): no Dock icon (like the Windows overlay has no taskbar button),
/// a menu-bar icon instead, overlay window behavior and hiding from capture.
/// The activation policy is set first: changing it later can reset sharingType.
#[cfg(target_os = "macos")]
fn setup_macos(app: &mut tauri::App, window: &WebviewWindow) {
    use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
    use tauri::tray::TrayIconBuilder;
    use tauri::Emitter;

    app.set_activation_policy(tauri::ActivationPolicy::Accessory);

    if let Err(e) = macos::configure_overlay(window) {
        log::error!("Failed to configure overlay window: {}", e);
    }
    if let Err(e) = macos::apply_capture_exclusion(window) {
        log::error!("Failed to apply capture exclusion: {}", e);
    }

    // The input tap needs the window's frame in screen points; keep it current
    let tracked = window.clone();
    window.on_window_event(move |event| {
        if matches!(
            event,
            tauri::WindowEvent::Moved(_)
                | tauri::WindowEvent::Resized(_)
                | tauri::WindowEvent::ScaleFactorChanged { .. }
        ) {
            macos_input::update_frame(&tracked);
        }
    });

    // App menu. Replaces Tauri's default one: its Quit ends the app at once, skipping
    // the frontend's save of the last keystrokes, and its Close Window (Cmd+W) and
    // Minimize (Cmd+M) would lose an overlay that has no Dock icon to come back from.
    // Edit stays: the web view's Cmd+C / Cmd+V / Cmd+A need those menu items.
    let app_menu = (|| -> tauri::Result<Menu<tauri::Wry>> {
        use tauri::menu::Submenu;
        let handle = app.handle();
        let screenprompt = Submenu::with_items(
            handle,
            "ScreenPrompt",
            true,
            &[&MenuItem::with_id(handle, "app-quit", "Quit ScreenPrompt", true, Some("CmdOrCtrl+Q"))?],
        )?;
        let edit = Submenu::with_items(
            handle,
            "Edit",
            true,
            &[
                &PredefinedMenuItem::undo(handle, None)?,
                &PredefinedMenuItem::redo(handle, None)?,
                &PredefinedMenuItem::separator(handle)?,
                &PredefinedMenuItem::cut(handle, None)?,
                &PredefinedMenuItem::copy(handle, None)?,
                &PredefinedMenuItem::paste(handle, None)?,
                &PredefinedMenuItem::select_all(handle, None)?,
            ],
        )?;
        Menu::with_items(handle, &[&screenprompt, &edit])
    })();
    match app_menu {
        Ok(menu) => {
            if let Err(e) = app.set_menu(menu) {
                log::error!("Failed to set app menu: {}", e);
            }
            app.on_menu_event(|app, event| {
                if event.id().as_ref() == "app-quit" {
                    let _ = app.emit("tray-quit", ());
                }
            });
        }
        Err(e) => log::error!("Failed to build app menu: {}", e),
    }

    // Menu-bar icon: the way back to a hidden or locked overlay, and the way to quit
    // (there's no Dock icon or menu bar to do it from)
    let menu = (|| -> tauri::Result<Menu<tauri::Wry>> {
        let handle = app.handle();
        Menu::with_items(
            handle,
            &[
                &MenuItem::with_id(handle, "toggle", "Show / Hide ScreenPrompt", true, None::<&str>)?,
                &MenuItem::with_id(handle, "unlock", "Unlock", true, None::<&str>)?,
                &PredefinedMenuItem::separator(handle)?,
                &MenuItem::with_id(handle, "quit", "Quit ScreenPrompt", true, None::<&str>)?,
            ],
        )
    })();
    let menu = match menu {
        Ok(menu) => menu,
        Err(e) => {
            log::error!("Failed to build tray menu: {}", e);
            return;
        }
    };

    let mut tray = TrayIconBuilder::with_id("main")
        .tooltip("ScreenPrompt (experimental)")
        .menu(&menu)
        .show_menu_on_left_click(true)
        .on_menu_event(|app, event| {
            // The frontend owns this state (lock, visibility, unsaved text), so it acts
            let _ = match event.id().as_ref() {
                "toggle" => app.emit("tray-toggle-visibility", ()),
                "unlock" => app.emit("emergency-unlock", ()),
                "quit" => app.emit("tray-quit", ()),
                _ => Ok(()),
            };
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    if let Err(e) = tray.build(app) {
        log::error!("Failed to create menu-bar icon: {}", e);
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(
            tauri_plugin_store::Builder::default()
                .build()
        )
        .setup(|app| {
            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }

            // Get the main window
            let window = app.get_webview_window("main").unwrap();

            // Apply Windows-specific settings
            #[cfg(windows)]
            {
                // Apply capture exclusion after window is ready
                if let Err(e) = windows_api::apply_capture_exclusion(window.clone()) {
                    log::error!("Failed to apply capture exclusion: {}", e);
                }
            }

            #[cfg(target_os = "macos")]
            setup_macos(app, &window);

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            show_ethical_notice,
            check_windows_version,
            apply_capture_exclusion,
            set_capture_visible,
            set_click_through,
            install_scroll_hook,
            uninstall_scroll_hook,
            set_unlock_zone,
            install_keyboard_hook,
            uninstall_keyboard_hook,
            launch_update_installer,
            show_info_dialog,
            detect_keyboard_layout,
            set_overlay_visible,
            capture_exclusion_status,
            input_permission_granted,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notice_has_no_placeholder_left() {
        let notice = show_ethical_notice();
        assert!(!notice.contains("{network}"));
        assert!(notice.contains("DO NOT use this software for"));
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn macos_notice_says_experimental_and_no_network() {
        let notice = show_ethical_notice();
        assert!(notice.starts_with("macOS SUPPORT IS EXPERIMENTAL"));
        assert!(notice.contains("macOS 26.7.3"));
        assert!(notice.contains("makes no network requests"));
        assert!(!notice.contains("turn off in Settings"));
    }
}
