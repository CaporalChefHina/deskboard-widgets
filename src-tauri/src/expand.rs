//! Expanding a widget on hover: collapsed, a widget fills its grid slot; under the pointer
//! (or unlocked) it grows to show its other rows of modules, over its neighbours. It grows
//! downwards, or upwards when the screen ends below. While its editor is open it also
//! widens (leftwards at the right edge of the screen). The grid slot never changes: only
//! the window does, and it shrinks back onto the slot when collapsed.

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::Duration;

use tauri::{AppHandle, Manager};

use crate::config::ConfigStore;
use crate::config::schema::Widget;
use crate::error::{AppError, AppResult, ErrorCode};
use crate::grid::Cell;
use crate::layout::Screens;
use crate::placement::{Rect, WIDGET_GAP};
use crate::windows::{current_cell, screen_set, widget_label};
use crate::{memory, motion};

/// Slightly longer than a glide: the window unfolds. It starts as soon as the pointer
/// enters (no delay), so the widget still answers at once.
const UNFOLD: Duration = Duration::from_millis(240);

/// Size (logical pixels) asked by an expanded widget: its content's height, and a width
/// when it needs more room than its slot (editor open).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Wanted {
    pub height: f64,
    pub width: Option<f64>,
}

impl Wanted {
    pub fn height(height: f64) -> Self {
        Self {
            height,
            width: None,
        }
    }
}

/// What each expanded widget asked for.
#[derive(Default)]
pub struct Expanded(Mutex<HashMap<String, Wanted>>);

impl Expanded {
    pub fn get(&self, id: &str) -> Option<Wanted> {
        self.0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(id)
            .copied()
    }

    fn set(&self, id: &str, wanted: Option<Wanted>) {
        let mut map = self.0.lock().unwrap_or_else(|e| e.into_inner());
        match wanted {
            Some(h) => map.insert(id.to_owned(), h),
            None => map.remove(id),
        };
    }

    /// Forgets the expansion of a widget, returning what it had asked for.
    pub fn take(&self, id: &str) -> Option<Wanted> {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).remove(id)
    }
}

/// Where the expanded window goes: `wanted.height` high (at least the slot, at most the
/// screen), growing down from the slot, or up as far as needed to stay on screen; and
/// `wanted.width` wide if larger than the slot, growing right, or left at the screen edge.
pub fn expanded_frame(slot: Rect, wanted: Wanted, area: Rect) -> Rect {
    let height = wanted
        .height
        .max(slot.height)
        .min(area.height.max(slot.height));
    let bottom = area.y + area.height;
    let y = if slot.y + height <= bottom {
        slot.y
    } else {
        (bottom - height).max(area.y)
    };
    let width = wanted.width.map_or(slot.width, |w| {
        w.max(slot.width).min(area.width.max(slot.width))
    });
    let right = area.x + area.width;
    let x = if slot.x + width <= right {
        slot.x
    } else {
        (right - width).max(area.x)
    };
    Rect::new(x, y, width, height)
}

/// The window frame of a widget: its grid slot, or its expanded frame.
pub fn frame_for(widget: &Widget, cell: Cell, screens: &Screens, expanded: Option<Wanted>) -> Rect {
    let (width, height) = cell.size_of(widget.size);
    let slot = Rect::new(widget.window.x, widget.window.y, width, height);
    match expanded {
        Some(wanted) => expanded_frame(slot, wanted, screens.area_of(slot)),
        None => slot,
    }
}

/// Expands a widget to `height` (its whole content) and at least `width` if given, or
/// collapses it back onto its slot. Resolves once the window has finished moving.
#[tauri::command]
pub async fn set_expanded(
    app: AppHandle,
    id: String,
    expanded: bool,
    height: Option<f64>,
    width: Option<f64>,
) -> AppResult<()> {
    let window = app
        .get_webview_window(&widget_label(&id))
        .ok_or_else(|| AppError::with_detail(ErrorCode::WidgetNotFound, &id))?;
    let config = app.state::<ConfigStore>().get();
    let widget = config
        .widgets
        .iter()
        .find(|w| w.id == id)
        .ok_or_else(|| AppError::with_detail(ErrorCode::WidgetNotFound, &id))?;
    let wanted = height
        .filter(|h| expanded && h.is_finite() && *h > 0.0)
        // The page measures its window; the slot around it also holds the gap.
        .map(|height| Wanted {
            height: height + WIDGET_GAP,
            width: width
                .filter(|w| w.is_finite() && *w > 0.0)
                .map(|w| w + WIDGET_GAP),
        });
    app.state::<Expanded>().set(&id, wanted);
    if app.state::<crate::drag::DragState>().is_dragging(&id) {
        return Ok(()); // the drop re-expands it
    }
    if wanted.is_some() {
        motion::bring_forward(&window);
        memory::apply(&window, memory::Target::Normal);
    }
    let frame = frame_for(widget, current_cell(&app), &screen_set(&app), wanted);
    motion::glide(window.clone(), frame, UNFOLD).await;
    // Folded for good (no newer unfold asked meanwhile): back to a low memory target.
    if app.state::<Expanded>().get(&id).is_none() {
        memory::apply(&window, memory::Target::Low);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const AREA: Rect = Rect {
        x: 0.0,
        y: 0.0,
        width: 1920.0,
        height: 1032.0,
    };

    #[test]
    fn grows_downwards_when_there_is_room() {
        let slot = Rect::new(96.0, 84.0, 384.0, 168.0);
        assert_eq!(
            expanded_frame(slot, Wanted::height(300.0), AREA),
            Rect::new(96.0, 84.0, 384.0, 300.0)
        );
    }

    #[test]
    fn grows_upwards_at_the_bottom_of_the_screen() {
        let slot = Rect::new(0.0, 840.0, 384.0, 168.0);
        // 840 + 300 > 1032: the bottom edge stays on screen.
        assert_eq!(
            expanded_frame(slot, Wanted::height(300.0), AREA),
            Rect::new(0.0, 732.0, 384.0, 300.0)
        );
    }

    #[test]
    fn never_smaller_than_the_slot_nor_taller_than_the_screen() {
        let slot = Rect::new(0.0, 0.0, 384.0, 168.0);
        assert_eq!(
            expanded_frame(slot, Wanted::height(50.0), AREA).height,
            168.0
        );
        let tall = expanded_frame(slot, Wanted::height(5000.0), AREA);
        assert_eq!((tall.y, tall.height), (0.0, 1032.0));
    }

    #[test]
    fn widens_for_the_editor_leftwards_at_the_screen_edge() {
        let wanted = Wanted {
            height: 400.0,
            width: Some(440.0),
        };
        let slot = Rect::new(96.0, 84.0, 192.0, 168.0);
        assert_eq!(
            expanded_frame(slot, wanted, AREA),
            Rect::new(96.0, 84.0, 440.0, 400.0)
        );
        let at_edge = Rect::new(1728.0, 84.0, 192.0, 168.0);
        assert_eq!(expanded_frame(at_edge, wanted, AREA).x, 1480.0);
        // Never narrower than the slot.
        let wide = Rect::new(0.0, 0.0, 768.0, 336.0);
        assert_eq!(expanded_frame(wide, wanted, AREA).width, 768.0);
    }
}
