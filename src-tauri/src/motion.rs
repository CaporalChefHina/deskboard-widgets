//! Smooth window moves: a widget glides to its new place instead of jumping (widgets
//! pushed aside while dragging, the drop onto the grid, expanding on hover). Also keeps
//! the moving widget above the others, which all live at the bottom of the window stack.

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use tauri::{Manager, Runtime, WebviewWindow};

use crate::placement::{Rect, slot_of, window_of};

/// Length of a glide, close to iOS home screen moves.
pub const GLIDE: Duration = Duration::from_millis(200);
/// One frame at 60 Hz. Only reached with [`FineClock`]: Windows rounds sleeps up to its
/// 15.6 ms clock tick, which made a 16 ms sleep last 31 ms (about 32 frames a second).
pub const FRAME: Duration = Duration::from_millis(15);

/// Raises the Windows clock resolution to 1 ms while alive, so sleeps in a glide or a
/// drag last what they ask. Windows counts the requests, so guards can overlap; the
/// resolution goes back to normal when the last one is dropped.
pub struct FineClock(());

impl FineClock {
    pub fn new() -> Self {
        #[cfg(windows)]
        // SAFETY: plain call, matched by `timeEndPeriod` in `drop`.
        unsafe {
            windows_sys::Win32::Media::timeBeginPeriod(1);
        }
        Self(())
    }
}

impl Default for FineClock {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for FineClock {
    fn drop(&mut self) {
        #[cfg(windows)]
        // SAFETY: matches the `timeBeginPeriod(1)` of `new`.
        unsafe {
            windows_sys::Win32::Media::timeEndPeriod(1);
        }
    }
}

/// Generation of the latest glide per window: a newer glide cancels the running one.
#[derive(Default)]
pub struct Motions(Mutex<HashMap<String, u64>>);

impl Motions {
    fn next(&self, label: &str) -> u64 {
        let mut map = self.0.lock().unwrap_or_else(|e| e.into_inner());
        let generation = map.entry(label.to_owned()).or_insert(0);
        *generation += 1;
        *generation
    }

    fn is_current(&self, label: &str, generation: u64) -> bool {
        self.0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(label)
            .is_some_and(|g| *g == generation)
    }
}

/// Ease-out cubic: fast start, gentle landing.
pub fn ease_out(t: f64) -> f64 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

/// Share of a motion of length `duration` done after `elapsed`, from 0 to 1.
pub fn progress(elapsed: Duration, duration: Duration) -> f64 {
    if duration.is_zero() {
        return 1.0;
    }
    (elapsed.as_secs_f64() / duration.as_secs_f64()).clamp(0.0, 1.0)
}

/// Rectangle `t` of the way from `from` to `to` (eased).
pub fn between(from: Rect, to: Rect, t: f64) -> Rect {
    let e = ease_out(t);
    Rect::new(
        lerp(from.x, to.x, e),
        lerp(from.y, to.y, e),
        lerp(from.width, to.width, e),
        lerp(from.height, to.height, e),
    )
}

/// Current place of a widget, in logical pixels: the slot (or expanded frame) its window
/// is drawn in, gap included. Every frame of this module is such a slot.
pub fn frame_of<R: Runtime>(window: &WebviewWindow<R>) -> Option<Rect> {
    let scale = window.scale_factor().ok()?;
    let position = window.outer_position().ok()?.to_logical::<f64>(scale);
    let size = window.outer_size().ok()?.to_logical::<f64>(scale);
    Some(slot_of(Rect::new(
        position.x,
        position.y,
        size.width,
        size.height,
    )))
}

/// Moves and resizes a window in one `SetWindowPos` (two separate calls lay the webview
/// out twice per frame), without waiting for the window's thread.
#[cfg(windows)]
fn set_frame<R: Runtime>(window: &WebviewWindow<R>, slot: Rect, resize: bool) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SWP_ASYNCWINDOWPOS, SWP_NOACTIVATE, SWP_NOSIZE, SWP_NOZORDER, SetWindowPos,
    };
    let frame = window_of(slot);
    let (Ok(hwnd), Ok(scale)) = (window.hwnd(), window.scale_factor()) else {
        return;
    };
    let mut flags = SWP_NOZORDER | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS;
    if !resize {
        flags |= SWP_NOSIZE;
    }
    let px = |v: f64| (v * scale).round() as i32;
    // SAFETY: a valid window handle from Tauri; only its position and size change.
    unsafe {
        SetWindowPos(
            hwnd.0 as _,
            std::ptr::null_mut(),
            px(frame.x),
            px(frame.y),
            px(frame.width),
            px(frame.height),
            flags,
        );
    }
}

#[cfg(not(windows))]
fn set_frame<R: Runtime>(window: &WebviewWindow<R>, slot: Rect, resize: bool) {
    let frame = window_of(slot);
    let _ = window.set_position(tauri::LogicalPosition::new(frame.x, frame.y));
    if resize {
        let _ = window.set_size(tauri::LogicalSize::new(frame.width, frame.height));
    }
}

/// Cancels any glide running on the window (a drag takes it over).
pub fn stop<R: Runtime>(window: &WebviewWindow<R>) {
    window.app_handle().state::<Motions>().next(window.label());
}

/// Puts a window at `to` (logical pixels) at once, cancelling any glide running on it.
pub fn jump<R: Runtime>(window: &WebviewWindow<R>, to: Rect) {
    stop(window);
    let resize = frame_of(window).is_none_or(|from| {
        (from.width - to.width).abs() > 0.5 || (from.height - to.height).abs() > 0.5
    });
    set_frame(window, to, resize);
}

/// Glides a window to `to` (logical pixels), cancelling any glide already running on it.
/// Resolves when the window has arrived, or as soon as a newer glide takes over.
pub async fn glide<R: Runtime>(window: WebviewWindow<R>, to: Rect, duration: Duration) {
    let label = window.label().to_owned();
    let app = window.app_handle().clone();
    let generation = app.state::<Motions>().next(&label);
    let Some(from) = frame_of(&window) else {
        return;
    };
    let resize = (from.width - to.width).abs() > 0.5 || (from.height - to.height).abs() > 0.5;
    let _clock = FineClock::new();
    let start = Instant::now();
    loop {
        tokio::time::sleep(FRAME).await;
        if !app.state::<Motions>().is_current(&label, generation) {
            return;
        }
        // Progress from the time elapsed: a late frame catches up instead of slowing
        // the whole glide down.
        let t = progress(start.elapsed(), duration);
        set_frame(&window, between(from, to, t), resize);
        if t >= 1.0 {
            return;
        }
    }
}

/// Puts every other widget window at the bottom of the stack, so `window` is drawn over
/// them (while it is dragged or expanded). Widgets stay below normal windows.
pub fn bring_forward<R: Runtime>(window: &WebviewWindow<R>) {
    for other in crate::windows::widget_windows(window.app_handle()) {
        if other.label() != window.label() {
            send_to_bottom(&other);
        }
    }
}

#[cfg(windows)]
fn send_to_bottom<R: Runtime>(window: &WebviewWindow<R>) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        HWND_BOTTOM, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SetWindowPos,
    };
    if let Ok(hwnd) = window.hwnd() {
        // SAFETY: a valid window handle from Tauri; only the z-order changes.
        unsafe {
            SetWindowPos(
                hwnd.0 as _,
                HWND_BOTTOM,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
        }
    }
}

#[cfg(not(windows))]
fn send_to_bottom<R: Runtime>(_window: &WebviewWindow<R>) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn easing_starts_fast_and_lands_exactly() {
        assert_eq!(ease_out(0.0), 0.0);
        assert_eq!(ease_out(1.0), 1.0);
        assert!(ease_out(0.5) > 0.5);
        assert_eq!(ease_out(2.0), 1.0);
    }

    #[test]
    fn progress_follows_the_clock_and_stops_at_the_end() {
        let d = Duration::from_millis(200);
        assert_eq!(progress(Duration::ZERO, d), 0.0);
        assert_eq!(progress(Duration::from_millis(100), d), 0.5);
        assert_eq!(progress(Duration::from_millis(500), d), 1.0);
        assert_eq!(progress(Duration::from_millis(1), Duration::ZERO), 1.0);
    }

    /// The frame sleep lasts about what it asks once the clock is fine (it lasted 31 ms
    /// with Windows' default 15.6 ms tick).
    #[cfg(windows)]
    #[tokio::test]
    async fn frames_last_their_length_with_the_fine_clock() {
        let _clock = FineClock::new();
        let mut lengths = Vec::new();
        for _ in 0..20 {
            let start = Instant::now();
            tokio::time::sleep(FRAME).await;
            lengths.push(start.elapsed());
        }
        lengths.sort();
        let median = lengths[lengths.len() / 2];
        assert!(
            median < Duration::from_millis(25),
            "median frame {median:?}"
        );
    }

    #[test]
    fn frames_go_from_start_to_target() {
        let from = Rect::new(0.0, 0.0, 100.0, 50.0);
        let to = Rect::new(200.0, 100.0, 100.0, 150.0);
        assert_eq!(between(from, to, 0.0), from);
        assert_eq!(between(from, to, 1.0), to);
        let mid = between(from, to, 0.5);
        assert!(mid.x > 100.0 && mid.x < 200.0);
    }
}
