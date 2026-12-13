//! Resizing an unlocked widget by an edge or a corner: the window follows the pointer
//! freely, the widgets in the way of the size it would snap to glide aside (see
//! [`layout::reflow`]), and on release it snaps to the nearest whole number of cells.
//!
//! As for a drag, the front only says which edges were grabbed (`start_resize`); this
//! loop then follows the cursor until the button is released.

use serde::Deserialize;
use ts_rs::TS;

use tauri::{AppHandle, Manager};

use crate::config::{ConfigStore, on_config_changed};
use crate::drag::{DragState, TICK, primary_button_down};
use crate::edit_mode::is_widget_editing;
use crate::error::{AppError, AppResult, ErrorCode};
use crate::expand::{Expanded, expanded_frame};
use crate::grid::{Cell, GridSize};
use crate::icons::{IconSession, physical_slots};
use crate::layout::{self, Placed};
use crate::motion::{self, GLIDE};
use crate::placement::Rect;
use crate::windows::{current_cell, placed, screen_set, widget_label};

/// The edges a resize moves: one edge, or two for a corner.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, TS)]
#[serde(default)]
#[ts(export)]
pub struct Edges {
    pub left: bool,
    pub right: bool,
    pub top: bool,
    pub bottom: bool,
}

impl Edges {
    fn is_valid(self) -> bool {
        (self.left || self.right || self.top || self.bottom)
            && !(self.left && self.right)
            && !(self.top && self.bottom)
    }
}

/// One side of a resize: where the moving edge may go, given the fixed edge `anchor`.
/// `growing` is true when the moving edge is after the anchor (right or bottom).
fn moving_edge(edge: f64, anchor: f64, growing: bool, min: f64, max: f64, area: (f64, f64)) -> f64 {
    let (start, end) = area;
    if growing {
        edge.clamp(anchor + min, (anchor + max).min(end).max(anchor + min))
    } else {
        edge.clamp((anchor - max).max(start).min(anchor - min), anchor - min)
    }
}

/// Window frame while resizing: the grabbed edges follow `edges_at` (where each grabbed
/// edge should be, in logical pixels), the other edges stay where `from` has them. Never
/// smaller than [`GridSize::MIN`], never larger than [`GridSize::MAX`] nor `area`.
pub fn resizing_frame(from: Rect, edges: Edges, at: (f64, f64), area: Rect, cell: Cell) -> Rect {
    let (min_w, min_h) = cell.size_of(GridSize::MIN);
    let (max_w, max_h) = cell.size_of(GridSize::MAX);
    let horizontal = (area.x, area.x + area.width);
    let vertical = (area.y, area.y + area.height);
    let (mut left, mut right) = (from.x, from.x + from.width);
    let (mut top, mut bottom) = (from.y, from.y + from.height);
    if edges.right {
        right = moving_edge(at.0, left, true, min_w, max_w, horizontal);
    } else if edges.left {
        left = moving_edge(at.0, right, false, min_w, max_w, horizontal);
    }
    if edges.bottom {
        bottom = moving_edge(at.1, top, true, min_h, max_h, vertical);
    } else if edges.top {
        top = moving_edge(at.1, bottom, false, min_h, max_h, vertical);
    }
    Rect::new(left, top, right - left, bottom - top)
}

/// The grid slot a resized widget snaps to: the grabbed edges go to the whole size
/// nearest to where `frame` has them, the other edges stay where `slot` has them, and the
/// slot stays on `area`.
pub fn snapped(slot: Rect, edges: Edges, frame: Rect, area: Rect, cell: Cell) -> (Rect, GridSize) {
    let width = if edges.right {
        frame.x + frame.width - slot.x
    } else if edges.left {
        slot.x + slot.width - frame.x
    } else {
        slot.width
    };
    let height = if edges.bottom {
        frame.y + frame.height - slot.y
    } else if edges.top {
        slot.y + slot.height - frame.y
    } else {
        slot.height
    };
    let nearest = GridSize::nearest(width, height, cell);
    let fit = |room: f64, size: f64| (room / size + 0.01).floor().max(0.0) as u32;
    let room_w = if edges.left {
        slot.x + slot.width - area.x
    } else {
        area.x + area.width - slot.x
    };
    let room_h = if edges.top {
        slot.y + slot.height - area.y
    } else {
        area.y + area.height - slot.y
    };
    let size = GridSize::new(
        nearest
            .cols
            .min(fit(room_w, cell.width).max(GridSize::MIN.cols)),
        nearest
            .rows
            .min(fit(room_h, cell.height).max(GridSize::MIN.rows)),
    );
    let (width, height) = cell.size_of(size);
    let x = if edges.left {
        slot.x + slot.width - width
    } else {
        slot.x
    };
    let y = if edges.top {
        slot.y + slot.height - height
    } else {
        slot.y
    };
    (Rect::new(x, y, width, height), size)
}

/// Starts resizing an unlocked widget by `edges`. Returns at once; the resize runs until
/// the mouse button is released.
#[tauri::command]
pub async fn start_resize(app: AppHandle, id: String, edges: Edges) -> AppResult<()> {
    if !edges.is_valid() || !is_widget_editing(&app, &id) {
        return Ok(());
    }
    let window = app
        .get_webview_window(&widget_label(&id))
        .ok_or_else(|| AppError::with_detail(ErrorCode::WidgetNotFound, &id))?;
    let config = app.state::<ConfigStore>().get();
    let Some(index) = config.widgets.iter().position(|w| w.id == id) else {
        return Err(AppError::with_detail(ErrorCode::WidgetNotFound, &id));
    };
    let (Ok(cursor), Some(from)) = (app.cursor_position(), motion::frame_of(&window)) else {
        return Ok(());
    };
    if !app.state::<DragState>().begin(&id) {
        return Ok(());
    }
    let ids: Vec<String> = config.widgets.iter().map(|w| w.id.clone()).collect();
    let homes: Vec<Placed> = config.widgets.iter().map(placed).collect();
    let scale = window.scale_factor().unwrap_or(1.0);
    // Distance from the pointer to the edges it grabbed, kept for the whole resize so the
    // edge does not jump under the pointer.
    let (cx, cy) = (cursor.x / scale, cursor.y / scale);
    let offset = (
        cx - if edges.left {
            from.x
        } else {
            from.x + from.width
        },
        cy - if edges.top {
            from.y
        } else {
            from.y + from.height
        },
    );
    tauri::async_runtime::spawn(async move {
        let resize = Resize {
            index,
            edges,
            from,
            offset,
        };
        follow(&app, &window, &resize, &ids, &homes).await;
        app.state::<DragState>().end();
    });
    Ok(())
}

struct Resize {
    index: usize,
    edges: Edges,
    /// Window frame when the resize started (the expanded frame if it was expanded).
    from: Rect,
    offset: (f64, f64),
}

async fn follow(
    app: &AppHandle,
    window: &tauri::WebviewWindow,
    resize: &Resize,
    ids: &[String],
    homes: &[Placed],
) {
    let screens = screen_set(app);
    let cell = current_cell(app);
    let home = homes[resize.index];
    let (w, h) = cell.size_of(home.size);
    let slot = Rect::new(home.x, home.y, w, h);
    let area = screens.area_of(slot);
    let windows: Vec<Option<tauri::WebviewWindow>> = ids
        .iter()
        .map(|id| app.get_webview_window(&widget_label(id)))
        .collect();
    let mut positions: Vec<(f64, f64)> = homes.iter().map(|p| (p.x, p.y)).collect();
    let mut target = (slot, home.size);
    let icons = IconSession::begin(app);
    let _clock = motion::FineClock::new();
    motion::stop(window);
    motion::bring_forward(window);
    while primary_button_down() {
        tokio::time::sleep(TICK).await;
        let Ok(cursor) = app.cursor_position() else {
            continue;
        };
        let scale = window.scale_factor().unwrap_or(1.0);
        let at = (
            cursor.x / scale - resize.offset.0,
            cursor.y / scale - resize.offset.1,
        );
        let frame = resizing_frame(resize.from, resize.edges, at, area, cell);
        motion::jump(window, frame);
        let next = snapped(slot, resize.edges, frame, area, cell);
        if next == target {
            continue;
        }
        target = next;
        let (rect, size) = next;
        let mut resized = homes.to_vec();
        resized[resize.index] = Placed {
            x: rect.x,
            y: rect.y,
            size,
        };
        let now = layout::reflow(resize.index, (rect.x, rect.y), &resized, &screens, cell);
        for (i, (to, before)) in now.iter().zip(&positions).enumerate() {
            if i == resize.index || to == before {
                continue;
            }
            if let Some(Some(other)) = windows.get(i) {
                let (w, h) = cell.size_of(homes[i].size);
                let to = Rect::new(to.0, to.1, w, h);
                tauri::async_runtime::spawn(motion::glide(other.clone(), to, GLIDE));
            }
        }
        if let Some(icons) = &icons {
            let boxes = crate::drag::slots(&resized, &now, cell);
            icons.arrange(app, &physical_slots(app, ids, &boxes));
        }
        positions = now;
    }
    let (rect, size) = target;
    // Still unlocked: it unfolds again at its new size.
    let frame = match app.state::<Expanded>().get(&ids[resize.index]) {
        Some(wanted) => expanded_frame(rect, wanted, area),
        None => rect,
    };
    motion::glide(window.clone(), frame, GLIDE).await;
    if (rect, size) != (slot, home.size) {
        save(app, ids, &positions, resize.index, size);
    }
}

/// Saves the new size and the layout around it.
fn save(app: &AppHandle, ids: &[String], positions: &[(f64, f64)], index: usize, size: GridSize) {
    let result = app.state::<ConfigStore>().update(|config| {
        for widget in &mut config.widgets {
            if let Some(i) = ids.iter().position(|id| *id == widget.id) {
                (widget.window.x, widget.window.y) = positions[i];
                if i == index {
                    widget.size = size;
                }
            }
        }
    });
    match result {
        Ok(saved) => on_config_changed(app, &saved),
        Err(e) => eprintln!("could not save the widget size: {e}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::DEFAULT_CELL as CELL;

    const AREA: Rect = Rect {
        x: 0.0,
        y: 0.0,
        width: 1920.0,
        height: 1032.0,
    };
    /// A 4 × 2 widget at column 2, row 2.
    const SLOT: Rect = Rect {
        x: 192.0,
        y: 168.0,
        width: 384.0,
        height: 168.0,
    };

    fn edges(left: bool, right: bool, top: bool, bottom: bool) -> Edges {
        Edges {
            left,
            right,
            top,
            bottom,
        }
    }

    #[test]
    fn the_bottom_right_corner_follows_the_pointer() {
        let frame = resizing_frame(
            SLOT,
            edges(false, true, false, true),
            (700.0, 400.0),
            AREA,
            CELL,
        );
        assert_eq!(frame, Rect::new(192.0, 168.0, 508.0, 232.0));
    }

    #[test]
    fn the_left_edge_moves_and_the_right_edge_stays() {
        let frame = resizing_frame(
            SLOT,
            edges(true, false, false, false),
            (100.0, 0.0),
            AREA,
            CELL,
        );
        assert_eq!(frame, Rect::new(100.0, 168.0, 476.0, 168.0));
    }

    #[test]
    fn never_smaller_than_the_minimum_nor_off_the_screen() {
        let tiny = resizing_frame(
            SLOT,
            edges(false, true, false, true),
            (0.0, 0.0),
            AREA,
            CELL,
        );
        assert_eq!((tiny.width, tiny.height), CELL.size_of(GridSize::MIN));
        let wide = resizing_frame(
            SLOT,
            edges(true, false, true, false),
            (-500.0, -500.0),
            AREA,
            CELL,
        );
        assert_eq!((wide.x, wide.y), (0.0, 0.0));
        assert_eq!(wide.x + wide.width, SLOT.x + SLOT.width);
    }

    #[test]
    fn snaps_to_the_nearest_whole_size() {
        // 508 × 232 px ≈ 5.3 × 2.8 cells.
        let frame = Rect::new(192.0, 168.0, 508.0, 232.0);
        let (rect, size) = snapped(SLOT, edges(false, true, false, true), frame, AREA, CELL);
        assert_eq!(size, GridSize::new(5, 3));
        assert_eq!(rect, Rect::new(192.0, 168.0, 480.0, 252.0));
    }

    #[test]
    fn a_widget_resized_by_its_left_edge_keeps_its_right_edge_on_the_grid() {
        let frame = Rect::new(100.0, 168.0, 476.0, 168.0);
        let (rect, size) = snapped(SLOT, edges(true, false, false, false), frame, AREA, CELL);
        assert_eq!(size, GridSize::new(5, 2));
        assert_eq!(rect.x + rect.width, SLOT.x + SLOT.width);
        assert_eq!(rect.x, 96.0);
    }

    #[test]
    fn the_snapped_size_never_runs_off_the_screen() {
        // Right edge dragged 0.6 cell short of the screen edge, which is not on the grid.
        let area = Rect::new(0.0, 0.0, 1000.0, 1032.0);
        let frame = Rect::new(192.0, 168.0, 808.0 - 10.0, 168.0);
        let (rect, _) = snapped(SLOT, edges(false, true, false, false), frame, area, CELL);
        assert!(rect.x + rect.width <= area.width);
    }

    #[test]
    fn an_expanded_widget_resized_sideways_keeps_its_rows() {
        // Unlocked, the window is unfolded to 300 px; only the right edge was grabbed.
        let frame = Rect::new(192.0, 168.0, 600.0, 300.0);
        let (_, size) = snapped(SLOT, edges(false, true, false, false), frame, AREA, CELL);
        assert_eq!(size, GridSize::new(6, 2));
    }

    #[test]
    fn opposite_edges_together_are_refused() {
        assert!(!edges(true, true, false, false).is_valid());
        assert!(!Edges::default().is_valid());
        assert!(edges(false, true, false, true).is_valid());
    }
}
