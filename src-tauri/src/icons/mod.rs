//! Moving the Windows desktop icons out from under the widgets.
//!
//! The icons live in a ListView owned by Explorer. Its positions are read and written
//! with ListView messages whose `POINT` must sit in Explorer's memory, so a small buffer
//! is allocated there for the time of a session.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use tauri::{AppHandle, Manager, Runtime};

use crate::motion::{self, FineClock, ease_out};
use crate::placement::Rect;

pub use plan::{IconGrid, plan};

mod plan;

/// Length of an icon glide, like the widget glides.
const GLIDE: Duration = motion::GLIDE;

/// Generation of the latest icon animation: a newer one stops the running one.
#[derive(Default)]
pub struct IconMotion(AtomicU64);

/// The icon positions when a gesture started, so icons pushed aside while a widget
/// passes over them come back when it moves on (as on iOS), and stay where they are
/// once it is dropped.
pub struct IconSession {
    homes: Vec<(f64, f64)>,
    grid: IconGrid,
    /// Screen position of the ListView's client origin (physical pixels).
    origin: (f64, f64),
    /// Monitor work areas, in ListView coordinates.
    areas: Vec<Rect>,
}

impl IconSession {
    /// Reads the desktop icons. `None` when there are none, when the desktop cannot be
    /// read, or when Windows arranges the icons itself ("Auto arrange icons").
    pub fn begin<R: Runtime>(app: &AppHandle<R>) -> Option<Self> {
        let list = win::DesktopList::open()?;
        let homes = list.positions();
        let first = *homes.first()?;
        let spacing = list.spacing()?;
        let origin = list.origin();
        let areas = app
            .available_monitors()
            .ok()?
            .iter()
            .map(|m| {
                let area = m.work_area();
                Rect::new(
                    f64::from(area.position.x) - origin.0,
                    f64::from(area.position.y) - origin.1,
                    f64::from(area.size.width),
                    f64::from(area.size.height),
                )
            })
            .collect();
        Some(Self {
            grid: IconGrid::through(first, spacing),
            homes,
            origin,
            areas,
        })
    }

    /// Moves the icons under `widgets` (screen rectangles in physical pixels) to the free
    /// cells nearest to them, gliding, and puts back the others pushed earlier in the
    /// session.
    pub fn arrange<R: Runtime>(&self, app: &AppHandle<R>, widgets: &[Rect]) {
        let local: Vec<Rect> = widgets
            .iter()
            .map(|w| Rect::new(w.x - self.origin.0, w.y - self.origin.1, w.width, w.height))
            .collect();
        let targets = plan(&self.homes, self.grid, &self.areas, &local);
        let generation = app.state::<IconMotion>().0.fetch_add(1, Ordering::SeqCst) + 1;
        let app = app.clone();
        std::thread::spawn(move || glide(&app, generation, &targets));
    }
}

/// An icon to move: its index, from, to (ListView coordinates).
type Move = (usize, (f64, f64), (f64, f64));

/// Moves every icon from where it is now to `targets`, unless a newer glide starts.
fn glide<R: Runtime>(app: &AppHandle<R>, generation: u64, targets: &[(f64, f64)]) {
    let Some(list) = win::DesktopList::open() else {
        return;
    };
    let now = list.positions();
    let moves: Vec<Move> = now
        .iter()
        .zip(targets)
        .enumerate()
        .filter(|(_, (from, to))| (from.0 - to.0).abs() >= 1.0 || (from.1 - to.1).abs() >= 1.0)
        .map(|(i, (from, to))| (i, *from, *to))
        .collect();
    if moves.is_empty() {
        return;
    }
    let current = || app.state::<IconMotion>().0.load(Ordering::SeqCst) == generation;
    let _clock = FineClock::new();
    let start = Instant::now();
    loop {
        std::thread::sleep(motion::FRAME);
        if !current() {
            return;
        }
        let t = motion::progress(start.elapsed(), GLIDE);
        let e = ease_out(t);
        for (i, from, to) in &moves {
            let x = from.0 + (to.0 - from.0) * e;
            let y = from.1 + (to.1 - from.1) * e;
            list.set_position(*i, (x, y));
        }
        if t >= 1.0 {
            return;
        }
    }
}

/// Screen rectangles (physical pixels) of the widgets `ids` on the logical `slots`, each
/// scaled like its own window (Tauri places a window with its monitor's scale).
pub fn physical_slots<R: Runtime>(app: &AppHandle<R>, ids: &[String], slots: &[Rect]) -> Vec<Rect> {
    let fallback = app
        .primary_monitor()
        .ok()
        .flatten()
        .map_or(1.0, |m| m.scale_factor());
    ids.iter()
        .zip(slots)
        .map(|(id, slot)| {
            let scale = app
                .get_webview_window(&crate::windows::widget_label(id))
                .and_then(|w| w.scale_factor().ok())
                .unwrap_or(fallback);
            Rect::new(
                slot.x * scale,
                slot.y * scale,
                slot.width * scale,
                slot.height * scale,
            )
        })
        .collect()
}

/// Screen rectangles (logical pixels, primary screen scale) of the desktop icons, read
/// only. Empty when the desktop cannot be read or Windows arranges the icons itself.
pub fn desktop_icons<R: Runtime>(app: &AppHandle<R>) -> Vec<Rect> {
    let Some(list) = win::DesktopList::open() else {
        return Vec::new();
    };
    let Some(spacing) = list.spacing() else {
        return Vec::new();
    };
    let origin = list.origin();
    let scale = app
        .primary_monitor()
        .ok()
        .flatten()
        .map_or(1.0, |m| m.scale_factor());
    list.positions()
        .into_iter()
        .map(|(x, y)| {
            Rect::new(
                (x + origin.0) / scale,
                (y + origin.1) / scale,
                spacing.0 / scale,
                spacing.1 / scale,
            )
        })
        .collect()
}

/// Clears the icons from under every widget of `config` at once (a widget created, the
/// widgets restored at start).
pub fn clear_under<R: Runtime>(app: &AppHandle<R>, config: &crate::config::schema::Config) {
    let Some(session) = IconSession::begin(app) else {
        return;
    };
    let cell = crate::windows::current_cell(app);
    let ids: Vec<String> = config.widgets.iter().map(|w| w.id.clone()).collect();
    let slots: Vec<Rect> = config
        .widgets
        .iter()
        .map(|w| {
            let (width, height) = cell.size_of(w.size);
            Rect::new(w.window.x, w.window.y, width, height)
        })
        .collect();
    session.arrange(app, &physical_slots(app, &ids, &slots));
}

#[cfg(windows)]
mod win {
    use std::ffi::c_void;
    use std::ptr::{null, null_mut};

    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, HWND, LPARAM, POINT, WPARAM};
    use windows_sys::Win32::Graphics::Gdi::ClientToScreen;
    use windows_sys::Win32::System::Diagnostics::Debug::{ReadProcessMemory, WriteProcessMemory};
    use windows_sys::Win32::System::Memory::{
        MEM_COMMIT, MEM_RELEASE, MEM_RESERVE, PAGE_READWRITE, VirtualAllocEx, VirtualFreeEx,
    };
    use windows_sys::Win32::System::Threading::{
        OpenProcess, PROCESS_VM_OPERATION, PROCESS_VM_READ, PROCESS_VM_WRITE,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GWL_STYLE, GetWindowLongPtrW, GetWindowThreadProcessId, SMTO_ABORTIFHUNG,
        SendMessageTimeoutW,
    };

    const LVM_FIRST: u32 = 0x1000;
    const LVM_GETITEMCOUNT: u32 = LVM_FIRST + 4;
    const LVM_GETITEMPOSITION: u32 = LVM_FIRST + 16;
    const LVM_SETITEMPOSITION32: u32 = LVM_FIRST + 49;
    const LVM_GETITEMSPACING: u32 = LVM_FIRST + 51;
    const LVS_AUTOARRANGE: isize = 0x0100;
    /// Explorer answers in a few milliseconds; a hung shell must not hang a drag.
    const TIMEOUT_MS: u32 = 200;

    /// The desktop ListView, with a `POINT` buffer in Explorer's memory.
    pub struct DesktopList {
        list: HWND,
        process: HANDLE,
        buffer: *mut c_void,
    }

    impl DesktopList {
        pub fn open() -> Option<Self> {
            let list = crate::desktop::desktop_list()?;
            // SAFETY: plain Win32 calls on a window handle; every handle and allocation
            // is released in `drop`, or right here when the next step fails.
            unsafe {
                if GetWindowLongPtrW(list, GWL_STYLE) as isize & LVS_AUTOARRANGE != 0 {
                    return None; // Windows places the icons itself.
                }
                let mut pid = 0u32;
                GetWindowThreadProcessId(list, &mut pid);
                if pid == 0 {
                    return None;
                }
                let process = OpenProcess(
                    PROCESS_VM_OPERATION | PROCESS_VM_READ | PROCESS_VM_WRITE,
                    0,
                    pid,
                );
                if process.is_null() {
                    return None;
                }
                let buffer = VirtualAllocEx(
                    process,
                    null(),
                    std::mem::size_of::<POINT>(),
                    MEM_COMMIT | MEM_RESERVE,
                    PAGE_READWRITE,
                );
                if buffer.is_null() {
                    CloseHandle(process);
                    return None;
                }
                Some(Self {
                    list,
                    process,
                    buffer,
                })
            }
        }

        fn send(&self, message: u32, wparam: WPARAM, lparam: LPARAM) -> Option<isize> {
            let mut result = 0usize;
            // SAFETY: the ListView messages used here take no pointer, or one into
            // `self.buffer`, which lives in the ListView's own process.
            let ok = unsafe {
                SendMessageTimeoutW(
                    self.list,
                    message,
                    wparam,
                    lparam,
                    SMTO_ABORTIFHUNG,
                    TIMEOUT_MS,
                    &mut result,
                )
            };
            (ok != 0).then_some(result as isize)
        }

        /// Icon spacing (one desktop grid cell), in physical pixels.
        pub fn spacing(&self) -> Option<(f64, f64)> {
            let spacing = self.send(LVM_GETITEMSPACING, 0, 0)? as u32;
            let (w, h) = (spacing & 0xFFFF, spacing >> 16);
            (w > 0 && h > 0).then(|| (f64::from(w), f64::from(h)))
        }

        /// Screen position of the ListView's client origin.
        pub fn origin(&self) -> (f64, f64) {
            let mut point = POINT { x: 0, y: 0 };
            // SAFETY: writes into a local POINT.
            unsafe { ClientToScreen(self.list, &mut point) };
            (f64::from(point.x), f64::from(point.y))
        }

        /// Position of every icon, in ListView coordinates.
        pub fn positions(&self) -> Vec<(f64, f64)> {
            let count = self.send(LVM_GETITEMCOUNT, 0, 0).unwrap_or(0).max(0) as usize;
            (0..count)
                .map_while(|i| {
                    self.send(LVM_GETITEMPOSITION, i, self.buffer as LPARAM)?;
                    let mut point = POINT { x: 0, y: 0 };
                    // SAFETY: reads one POINT from the buffer allocated in `open`.
                    let ok = unsafe {
                        ReadProcessMemory(
                            self.process,
                            self.buffer,
                            (&mut point as *mut POINT).cast(),
                            std::mem::size_of::<POINT>(),
                            null_mut(),
                        )
                    };
                    (ok != 0).then(|| (f64::from(point.x), f64::from(point.y)))
                })
                .collect()
        }

        pub fn set_position(&self, index: usize, at: (f64, f64)) {
            let point = POINT {
                x: at.0.round() as i32,
                y: at.1.round() as i32,
            };
            // SAFETY: writes one POINT into the buffer allocated in `open`.
            let ok = unsafe {
                WriteProcessMemory(
                    self.process,
                    self.buffer,
                    (&point as *const POINT).cast(),
                    std::mem::size_of::<POINT>(),
                    null_mut(),
                )
            };
            if ok != 0 {
                self.send(LVM_SETITEMPOSITION32, index, self.buffer as LPARAM);
            }
        }
    }

    impl Drop for DesktopList {
        fn drop(&mut self) {
            // SAFETY: releases what `open` allocated and opened.
            unsafe {
                VirtualFreeEx(self.process, self.buffer, 0, MEM_RELEASE);
                CloseHandle(self.process);
            }
        }
    }
}

#[cfg(not(windows))]
mod win {
    pub struct DesktopList;

    impl DesktopList {
        pub fn open() -> Option<Self> {
            None
        }
        pub fn spacing(&self) -> Option<(f64, f64)> {
            None
        }
        pub fn origin(&self) -> (f64, f64) {
            (0.0, 0.0)
        }
        pub fn positions(&self) -> Vec<(f64, f64)> {
            Vec::new()
        }
        pub fn set_position(&self, _index: usize, _at: (f64, f64)) {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Runs against the real desktop of the machine, read only: checks that the icons can
    /// be read across processes, and that what is read is plausible.
    #[test]
    fn reading_the_desktop_icons_is_safe() {
        let Some(list) = win::DesktopList::open() else {
            return; // no Explorer desktop, or icons arranged automatically
        };
        let positions = list.positions();
        let spacing = list.spacing();
        eprintln!(
            "{} desktop icons, spacing {spacing:?}, origin {:?}",
            positions.len(),
            list.origin()
        );
        if let Some((w, h)) = spacing {
            assert!(w >= 16.0 && h >= 16.0);
        }
        for (x, y) in positions {
            assert!(x.is_finite() && y.is_finite());
        }
    }
}
