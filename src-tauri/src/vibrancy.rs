//! Native glass for widgets: acrylic on Windows 11 (build 22000+), with rounded window
//! corners so the blur follows the widget's shape. Elsewhere the front draws a CSS
//! fallback. Toggled by `settings.vibrancy`.

use std::sync::atomic::{AtomicBool, Ordering};

use tauri::{Runtime, WebviewWindow};

const WINDOWS_11_FIRST_BUILD: u32 = 22_000;
/// Tint under the blur (RGBA): barely there, so the desktop shows through like liquid
/// glass; the widget's own background adds the theme colour (darker under the pointer).
const ACRYLIC_TINT: (u8, u8, u8, u8) = (18, 18, 20, 24);

/// Whether the last applied state was on, to avoid reapplying on every config save.
pub struct VibrancyState(AtomicBool);

impl Default for VibrancyState {
    fn default() -> Self {
        Self(AtomicBool::new(false))
    }
}

impl VibrancyState {
    /// Returns true when the requested state differs from the applied one.
    pub fn changed(&self, enabled: bool) -> bool {
        self.0.swap(enabled, Ordering::SeqCst) != enabled
    }
}

/// Windows build number from the registry (`CurrentBuildNumber`).
#[cfg(windows)]
pub fn windows_build() -> Option<u32> {
    use windows_sys::Win32::System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueW};

    let wide = |s: &str| s.encode_utf16().chain(Some(0)).collect::<Vec<u16>>();
    let key = wide(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion");
    let value = wide("CurrentBuildNumber");
    let mut buffer = [0u16; 32];
    let mut size = (buffer.len() * 2) as u32;
    // SAFETY: the buffer and its size are valid for the call; the value is a short string.
    let status = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            key.as_ptr(),
            value.as_ptr(),
            RRF_RT_REG_SZ,
            std::ptr::null_mut(),
            buffer.as_mut_ptr().cast(),
            &mut size,
        )
    };
    if status != 0 {
        return None;
    }
    let len = buffer.iter().position(|c| *c == 0).unwrap_or(buffer.len());
    String::from_utf16_lossy(&buffer[..len]).trim().parse().ok()
}

#[cfg(not(windows))]
pub fn windows_build() -> Option<u32> {
    None
}

pub fn is_supported_build(build: Option<u32>) -> bool {
    build.is_some_and(|b| b >= WINDOWS_11_FIRST_BUILD)
}

pub fn supported() -> bool {
    is_supported_build(windows_build())
}

#[cfg(windows)]
fn round_corners<R: Runtime>(window: &WebviewWindow<R>) {
    use windows_sys::Win32::Graphics::Dwm::{
        DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND, DwmSetWindowAttribute,
    };
    if let Ok(hwnd) = window.hwnd() {
        let preference = DWMWCP_ROUND;
        // SAFETY: valid window handle from Tauri; the attribute is a 4-byte enum.
        unsafe {
            DwmSetWindowAttribute(
                hwnd.0 as _,
                DWMWA_WINDOW_CORNER_PREFERENCE as u32,
                (&preference as *const i32).cast(),
                std::mem::size_of::<i32>() as u32,
            );
        }
    }
}

#[cfg(not(windows))]
fn round_corners<R: Runtime>(_window: &WebviewWindow<R>) {}

/// Applies or removes the glass on one widget window. Returns whether it is now active.
pub fn apply<R: Runtime>(window: &WebviewWindow<R>, enabled: bool) -> bool {
    if !enabled || !supported() {
        let _ = window_vibrancy::clear_acrylic(window);
        return false;
    }
    round_corners(window);
    match window_vibrancy::apply_acrylic(window, Some(ACRYLIC_TINT)) {
        Ok(()) => true,
        Err(e) => {
            eprintln!("acrylic unavailable on {}: {e}", window.label());
            false
        }
    }
}

#[tauri::command]
pub fn vibrancy_supported() -> bool {
    supported()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_windows_11_builds_get_acrylic() {
        assert!(!is_supported_build(None));
        assert!(!is_supported_build(Some(19_045))); // Windows 10 22H2
        assert!(is_supported_build(Some(22_000)));
        assert!(is_supported_build(Some(26_200)));
    }

    #[test]
    fn the_build_number_can_be_read() {
        if cfg!(windows) {
            assert!(windows_build().is_some_and(|b| b > 10_000));
        }
    }

    #[test]
    fn state_changes_are_detected_once() {
        let state = VibrancyState::default();
        assert!(state.changed(true));
        assert!(!state.changed(true));
        assert!(state.changed(false));
    }
}
