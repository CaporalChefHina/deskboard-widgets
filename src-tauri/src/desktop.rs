//! Reads the Windows desktop icon grid, so widgets measure in desktop icons.

use crate::grid::Cell;

/// The desktop ListView holding the icons, owned by Explorer. `None` when there is no
/// Explorer shell.
#[cfg(windows)]
pub fn desktop_list() -> Option<windows_sys::Win32::Foundation::HWND> {
    use std::ptr::null;
    use windows_sys::Win32::Foundation::{HWND, LPARAM};
    use windows_sys::Win32::UI::WindowsAndMessaging::{EnumWindows, FindWindowExW, FindWindowW};
    use windows_sys::core::BOOL;

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(Some(0)).collect()
    }

    unsafe extern "system" fn find_def_view(hwnd: HWND, out: LPARAM) -> BOOL {
        let class = wide("SHELLDLL_DefView");
        // SAFETY: plain Win32 lookups on window handles given by EnumWindows.
        let view = unsafe { FindWindowExW(hwnd, std::ptr::null_mut(), class.as_ptr(), null()) };
        if view.is_null() {
            return 1; // keep enumerating
        }
        // SAFETY: `out` points to the HWND owned by the caller for the whole enumeration.
        unsafe { *(out as *mut HWND) = view };
        0
    }

    // SAFETY: read-only window lookups.
    unsafe {
        let progman = FindWindowW(wide("Progman").as_ptr(), null());
        let def_view_class = wide("SHELLDLL_DefView");
        let mut view = FindWindowExW(
            progman,
            std::ptr::null_mut(),
            def_view_class.as_ptr(),
            null(),
        );
        if view.is_null() {
            // After some shell events the icons move under a WorkerW window.
            EnumWindows(Some(find_def_view), &mut view as *mut HWND as LPARAM);
        }
        if view.is_null() {
            return None;
        }
        let list = FindWindowExW(
            view,
            std::ptr::null_mut(),
            wide("SysListView32").as_ptr(),
            null(),
        );
        (!list.is_null()).then_some(list)
    }
}

/// Spacing between desktop icons, in physical pixels, read from the desktop ListView.
/// `None` when the desktop cannot be found (no Explorer shell, other OS).
#[cfg(windows)]
pub fn icon_spacing_physical() -> Option<(u32, u32)> {
    use windows_sys::Win32::UI::WindowsAndMessaging::SendMessageW;
    const LVM_GETITEMSPACING: u32 = 0x1000 + 51;
    let list = desktop_list()?;
    // SAFETY: the message carries no pointer, so it is safe across processes.
    let spacing = unsafe { SendMessageW(list, LVM_GETITEMSPACING, 0, 0) } as u32;
    let (w, h) = (spacing & 0xFFFF, spacing >> 16);
    (w > 0 && h > 0).then_some((w, h))
}

#[cfg(not(windows))]
pub fn icon_spacing_physical() -> Option<(u32, u32)> {
    None
}

/// Desktop icon cell in logical pixels, for a primary screen at `scale`.
pub fn detect_cell(scale: f64) -> Option<Cell> {
    let (w, h) = icon_spacing_physical()?;
    let scale = if scale > 0.0 { scale } else { 1.0 };
    Some(Cell::new(f64::from(w) / scale, f64::from(h) / scale))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Runs against the real desktop of the machine; only checks it does not crash and
    /// that a value, when found, is plausible.
    #[test]
    fn reading_the_desktop_grid_is_safe() {
        if let Some(cell) = detect_cell(1.0) {
            eprintln!("desktop cell: {cell:?}");
            assert!(cell.width >= 16.0 && cell.height >= 16.0, "{cell:?}");
        }
    }
}
