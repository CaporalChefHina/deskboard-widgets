//! Moving an unlocked widget by its title bar, as on the iOS home screen: the widget
//! follows the pointer, snaps to the grid slot under it, and the widgets in its way glide
//! aside (see [`layout::reflow`]). Positions are saved once, on drop.
//!
//! The front only says when the button goes down on the title bar (`start_drag`); this
//! loop then follows the cursor until the button is released, so a pointer that leaves
//! the window or a lost mouse capture cannot leave a drag half done.

use std::sync::Mutex;
use std::time::Duration;

use tauri::{AppHandle, Manager, PhysicalPosition};

use crate::config::{ConfigStore, on_config_changed};
use crate::edit_mode::is_widget_editing;
use crate::error::{AppError, AppResult, ErrorCode};
use crate::expand::{Expanded, expanded_frame};
use crate::grid::Cell;
use crate::icons::{IconSession, physical_slots};
use crate::layout::{self, Placed};
use crate::motion::{self, GLIDE};
use crate::placement::{Rect, WIDGET_GAP, window_of};
use crate::windows::{current_cell, placed, screen_set, widget_label};

/// Cursor polling while dragging: faster than a 60 Hz frame, so the widget keeps up.
pub(crate) const TICK: Duration = Duration::from_millis(8);
/// Pointer travel (physical pixels) before a press on the title bar becomes a drag.
const DRAG_THRESHOLD: f64 = 4.0;

/// Id of the widget being dragged or resized: one gesture at a time.
#[derive(Default)]
pub struct DragState(Mutex<Option<String>>);

impl DragState {
    pub(crate) fn begin(&self, id: &str) -> bool {
        let mut current = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if current.is_some() {
            return false;
        }
        *current = Some(id.to_owned());
        true
    }

    pub fn is_dragging(&self, id: &str) -> bool {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).as_deref() == Some(id)
    }

    pub(crate) fn end(&self) {
        *self.0.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }
}

/// Whether the primary mouse button is held down.
#[cfg(windows)]
pub(crate) fn primary_button_down() -> bool {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        GetAsyncKeyState, VK_LBUTTON, VK_RBUTTON,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_SWAPBUTTON};
    // SAFETY: plain state queries without pointers.
    unsafe {
        let key = if GetSystemMetrics(SM_SWAPBUTTON) != 0 {
            VK_RBUTTON
        } else {
            VK_LBUTTON
        };
        GetAsyncKeyState(i32::from(key)) < 0
    }
}

#[cfg(not(windows))]
pub(crate) fn primary_button_down() -> bool {
    false
}

/// Starts following the cursor with an unlocked widget. Returns at once; the drag runs
/// until the mouse button is released. A press that does not move is just a click.
#[tauri::command]
pub async fn start_drag(app: AppHandle, id: String) -> AppResult<()> {
    if !is_widget_editing(&app, &id) {
        return Ok(());
    }
    let window = app
        .get_webview_window(&widget_label(&id))
        .ok_or_else(|| AppError::with_detail(ErrorCode::WidgetNotFound, &id))?;
    let config = app.state::<ConfigStore>().get();
    let Some(index) = config.widgets.iter().position(|w| w.id == id) else {
        return Err(AppError::with_detail(ErrorCode::WidgetNotFound, &id));
    };
    let (Ok(cursor), Ok(origin)) = (app.cursor_position(), window.outer_position()) else {
        return Ok(());
    };
    if !app.state::<DragState>().begin(&id) {
        return Ok(());
    }
    let ids: Vec<String> = config.widgets.iter().map(|w| w.id.clone()).collect();
    let homes: Vec<Placed> = config.widgets.iter().map(placed).collect();
    let offset = (
        cursor.x - f64::from(origin.x),
        cursor.y - f64::from(origin.y),
    );
    tauri::async_runtime::spawn(async move {
        follow(&app, &window, index, &ids, &homes, cursor, offset).await;
        app.state::<DragState>().end();
    });
    Ok(())
}

async fn follow(
    app: &AppHandle,
    window: &tauri::WebviewWindow,
    index: usize,
    ids: &[String],
    homes: &[Placed],
    start: PhysicalPosition<f64>,
    offset: (f64, f64),
) {
    let screens = screen_set(app);
    let cell = current_cell(app);
    let windows: Vec<Option<tauri::WebviewWindow>> = ids
        .iter()
        .map(|id| app.get_webview_window(&widget_label(id)))
        .collect();
    let mut positions: Vec<(f64, f64)> = homes.iter().map(|p| (p.x, p.y)).collect();
    let mut moving = false;
    let mut icons: Option<IconSession> = None;
    let _clock = motion::FineClock::new();
    while primary_button_down() {
        tokio::time::sleep(TICK).await;
        let Ok(cursor) = app.cursor_position() else {
            continue;
        };
        if !moving {
            if (cursor.x - start.x).hypot(cursor.y - start.y) < DRAG_THRESHOLD {
                continue;
            }
            moving = true;
            icons = IconSession::begin(app);
            motion::stop(window);
            motion::bring_forward(window);
            // An expanded widget is carried folded, the size of the slot it looks for.
            let (w, h) = cell.size_of(homes[index].size);
            let drawn = window_of(Rect::new(0.0, 0.0, w, h));
            let _ = window.set_size(tauri::LogicalSize::new(drawn.width, drawn.height));
        }
        let (px, py) = (cursor.x - offset.0, cursor.y - offset.1);
        let _ = window.set_position(PhysicalPosition::new(px.round() as i32, py.round() as i32));
        let scale = window.scale_factor().unwrap_or(1.0);
        // The window is drawn inside its slot: the slot starts half a gap before it.
        let held = (px / scale - WIDGET_GAP / 2.0, py / scale - WIDGET_GAP / 2.0);
        let next = layout::reflow(index, held, homes, &screens, cell);
        for (i, (now, before)) in next.iter().zip(&positions).enumerate() {
            if i == index || now == before {
                continue;
            }
            if let Some(Some(other)) = windows.get(i) {
                let (w, h) = cell.size_of(homes[i].size);
                let to = Rect::new(now.0, now.1, w, h);
                tauri::async_runtime::spawn(motion::glide(other.clone(), to, GLIDE));
            }
        }
        if let Some(icons) = icons.as_ref().filter(|_| next != positions) {
            icons.arrange(app, &physical_slots(app, ids, &slots(homes, &next, cell)));
        }
        positions = next;
    }
    if !moving {
        return;
    }
    let (w, h) = cell.size_of(homes[index].size);
    let (x, y) = positions[index];
    let slot = Rect::new(x, y, w, h);
    // Still unlocked or hovered: it unfolds again where it landed.
    let frame = match app.state::<Expanded>().get(&ids[index]) {
        Some(wanted) => expanded_frame(slot, wanted, screens.area_of(slot)),
        None => slot,
    };
    motion::glide(window.clone(), frame, GLIDE).await;
    save(app, ids, &positions);
}

/// Grid slots of the widgets at `positions` (logical pixels).
pub(crate) fn slots(homes: &[Placed], positions: &[(f64, f64)], cell: Cell) -> Vec<Rect> {
    homes
        .iter()
        .zip(positions)
        .map(|(home, (x, y))| {
            let (w, h) = cell.size_of(home.size);
            Rect::new(*x, *y, w, h)
        })
        .collect()
}

/// Saves the dropped layout. The windows are already in place, so applying it moves
/// nothing.
fn save(app: &AppHandle, ids: &[String], positions: &[(f64, f64)]) {
    let result = app.state::<ConfigStore>().update(|config| {
        for widget in &mut config.widgets {
            if let Some(i) = ids.iter().position(|id| *id == widget.id) {
                (widget.window.x, widget.window.y) = positions[i];
            }
        }
    });
    match result {
        Ok(saved) => on_config_changed(app, &saved),
        Err(e) => eprintln!("could not save the widget positions: {e}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_drag_at_a_time() {
        let state = DragState::default();
        assert!(state.begin("a"));
        assert!(!state.begin("b"));
        state.end();
        assert!(state.begin("b"));
    }
}
