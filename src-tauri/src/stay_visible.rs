//! Win+D ("show desktop") and Win+M minimize every window, widgets included. Widgets
//! belong to the desktop, so a minimized widget is restored at once, without taking the
//! focus, and goes back to the bottom of the window stack.

use std::time::Duration;

use tauri::{Runtime, Window};

/// Lets Windows finish minimizing before the widget is shown again.
const RESTORE_DELAY: Duration = Duration::from_millis(150);

/// Shows a minimized widget again, a moment after it was minimized.
pub fn restore_soon<R: Runtime>(window: &Window<R>) {
    let window = window.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(RESTORE_DELAY).await;
        if !window.is_minimized().unwrap_or(false) {
            return;
        }
        show_without_focus(&window);
        let _ = window.set_always_on_bottom(true);
    });
}

#[cfg(windows)]
fn show_without_focus<R: Runtime>(window: &Window<R>) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{SW_SHOWNOACTIVATE, ShowWindow};
    match window.hwnd() {
        // SAFETY: a valid window handle from Tauri; ShowWindow has no other requirement.
        Ok(hwnd) => unsafe {
            ShowWindow(hwnd.0 as _, SW_SHOWNOACTIVATE);
        },
        Err(_) => {
            let _ = window.unminimize();
        }
    }
}

#[cfg(not(windows))]
fn show_without_focus<R: Runtime>(window: &Window<R>) {
    let _ = window.unminimize();
}
