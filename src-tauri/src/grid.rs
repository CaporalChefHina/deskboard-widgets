//! The desktop grid widgets live on, as on iOS and macOS: one cell is one desktop icon,
//! widgets are a whole number of cells wide and high and snap to the cells.
//!
//! Everything is in logical pixels and pure, so placement is unit-tested.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::placement::Rect;

/// Size of a widget in desktop icon cells. Any whole size between [`GridSize::MIN`] and
/// [`GridSize::MAX`]: the widget is resized by its edges and snaps to the nearest one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct GridSize {
    pub cols: u32,
    pub rows: u32,
}

impl Default for GridSize {
    /// 4 × 2 cells, like the iPhone medium widget.
    fn default() -> Self {
        Self { cols: 4, rows: 2 }
    }
}

impl GridSize {
    /// Room for the title bar and one row of modules.
    pub const MIN: Self = Self { cols: 2, rows: 2 };
    /// Larger than any screen needs; the screen itself limits a resize further.
    pub const MAX: Self = Self { cols: 16, rows: 12 };

    pub const fn new(cols: u32, rows: u32) -> Self {
        Self { cols, rows }
    }

    /// The same size, brought within [`Self::MIN`] and [`Self::MAX`].
    pub fn clamped(self) -> Self {
        Self {
            cols: self.cols.clamp(Self::MIN.cols, Self::MAX.cols),
            rows: self.rows.clamp(Self::MIN.rows, Self::MAX.rows),
        }
    }

    /// The whole size closest to `width × height` pixels, within the bounds.
    pub fn nearest(width: f64, height: f64, cell: Cell) -> Self {
        let count = |pixels: f64, cell: f64| {
            let n = (pixels / cell).round();
            if n.is_finite() { n.max(0.0) as u32 } else { 0 }
        };
        Self::new(count(width, cell.width), count(height, cell.height)).clamped()
    }
}

/// Size of one desktop icon cell, in logical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct Cell {
    pub width: f64,
    pub height: f64,
}

/// Used when the desktop grid cannot be read: small icons at 100 % scale.
pub const DEFAULT_CELL: Cell = Cell {
    width: 96.0,
    height: 84.0,
};

impl Cell {
    pub fn new(width: f64, height: f64) -> Self {
        Self { width, height }
    }

    /// Pixel size of a widget of `size` cells.
    pub fn size_of(self, size: GridSize) -> (f64, f64) {
        (
            f64::from(size.cols) * self.width,
            f64::from(size.rows) * self.height,
        )
    }
}

/// Nearest grid position to `(x, y)` in the grid anchored at `area`'s top-left corner.
pub fn snap(x: f64, y: f64, area: Rect, cell: Cell) -> (f64, f64) {
    let col = ((x - area.x) / cell.width).round();
    let row = ((y - area.y) / cell.height).round();
    (area.x + col * cell.width, area.y + row * cell.height)
}

/// Like [`snap`], but keeps a widget of `size` entirely inside `area`.
pub fn snap_inside(x: f64, y: f64, area: Rect, size: (f64, f64), cell: Cell) -> (f64, f64) {
    let max_col = ((area.width - size.0) / cell.width).floor().max(0.0);
    let max_row = ((area.height - size.1) / cell.height).floor().max(0.0);
    let col = ((x - area.x) / cell.width).round().clamp(0.0, max_col);
    let row = ((y - area.y) / cell.height).round().clamp(0.0, max_row);
    (area.x + col * cell.width, area.y + row * cell.height)
}

pub fn overlaps(a: Rect, b: Rect) -> bool {
    // Strict: widgets sharing an edge do not overlap. A small tolerance absorbs rounding.
    const EPS: f64 = 0.5;
    a.x + a.width > b.x + EPS
        && b.x + b.width > a.x + EPS
        && a.y + a.height > b.y + EPS
        && b.y + b.height > a.y + EPS
}

/// Whether `candidate` lies inside `area` without overlapping any `occupied` rectangle.
pub fn fits(candidate: Rect, area: Rect, occupied: &[Rect]) -> bool {
    candidate.x >= area.x - 0.5
        && candidate.y >= area.y - 0.5
        && candidate.x + candidate.width <= area.x + area.width + 0.5
        && candidate.y + candidate.height <= area.y + area.height + 0.5
        && !occupied.iter().any(|o| overlaps(candidate, *o))
}

/// Every grid slot of `area` where a widget of `size` fits.
fn slots(area: Rect, size: (f64, f64), cell: Cell) -> impl Iterator<Item = Rect> {
    let cols = ((area.width - size.0) / cell.width).floor().max(-1.0) as i64;
    let rows = ((area.height - size.1) / cell.height).floor().max(-1.0) as i64;
    (0..=rows).flat_map(move |row| {
        (0..=cols).map(move |col| {
            Rect::new(
                area.x + col as f64 * cell.width,
                area.y + row as f64 * cell.height,
                size.0,
                size.1,
            )
        })
    })
}

/// First free slot, scanning rows from the top-left like iOS fills a home screen.
pub fn first_free_slot(
    area: Rect,
    size: (f64, f64),
    cell: Cell,
    occupied: &[Rect],
) -> Option<(f64, f64)> {
    slots(area, size, cell)
        .find(|r| fits(*r, area, occupied))
        .map(|r| (r.x, r.y))
}

/// Free slot for a new widget: the one covering the fewest of the `avoid` rectangles
/// (desktop icons), then the highest, then the rightmost. Windows lines its icons up from
/// the top-left corner, so a new widget starts from the top-right one.
pub fn roomiest_free_slot(
    area: Rect,
    size: (f64, f64),
    cell: Cell,
    occupied: &[Rect],
    avoid: &[Rect],
) -> Option<(f64, f64)> {
    let covered = |r: &Rect| avoid.iter().filter(|a| overlaps(*r, **a)).count();
    slots(area, size, cell)
        .filter(|r| fits(*r, area, occupied))
        .min_by(|a, b| {
            covered(a)
                .cmp(&covered(b))
                .then(a.y.total_cmp(&b.y))
                .then(b.x.total_cmp(&a.x))
        })
        .map(|r| (r.x, r.y))
}

/// Free slot closest to `(x, y)`, for a widget dropped on another one.
pub fn nearest_free_slot(
    x: f64,
    y: f64,
    area: Rect,
    size: (f64, f64),
    cell: Cell,
    occupied: &[Rect],
) -> Option<(f64, f64)> {
    slots(area, size, cell)
        .filter(|r| fits(*r, area, occupied))
        .min_by(|a, b| {
            let d = |r: &Rect| (r.x - x).powi(2) + (r.y - y).powi(2);
            d(a).total_cmp(&d(b))
        })
        .map(|r| (r.x, r.y))
}

#[cfg(test)]
mod tests {
    use super::*;

    const CELL: Cell = DEFAULT_CELL;
    const AREA: Rect = Rect {
        x: 0.0,
        y: 0.0,
        width: 1920.0,
        height: 1032.0,
    };

    #[test]
    fn sizes_are_whole_cells() {
        assert_eq!(CELL.size_of(GridSize::default()), (384.0, 168.0));
        assert_eq!(CELL.size_of(GridSize::new(3, 5)), (288.0, 420.0));
    }

    #[test]
    fn nearest_size_rounds_to_whole_cells() {
        assert_eq!(GridSize::nearest(380.0, 560.0, CELL), GridSize::new(4, 7));
        // 3.4 cells wide, 2.6 high.
        assert_eq!(GridSize::nearest(326.0, 218.0, CELL), GridSize::new(3, 3));
    }

    #[test]
    fn nearest_size_stays_within_the_bounds() {
        assert_eq!(GridSize::nearest(10.0, 10.0, CELL), GridSize::MIN);
        assert_eq!(GridSize::nearest(1e6, 1e6, CELL), GridSize::MAX);
        assert_eq!(GridSize::nearest(f64::NAN, -5.0, CELL), GridSize::MIN);
        assert_eq!(GridSize::new(0, 40).clamped(), GridSize::new(2, 12));
    }

    #[test]
    fn snaps_to_the_nearest_cell_from_the_area_origin() {
        assert_eq!(snap(140.0, 30.0, AREA, CELL), (96.0, 0.0));
        assert_eq!(snap(150.0, 50.0, AREA, CELL), (192.0, 84.0));
        let shifted = Rect::new(1920.0, 48.0, 1920.0, 1032.0);
        assert_eq!(snap(1930.0, 60.0, shifted, CELL), (1920.0, 48.0));
    }

    #[test]
    fn snap_inside_keeps_the_widget_on_the_area() {
        let size = CELL.size_of(GridSize::default());
        assert_eq!(snap_inside(-50.0, -50.0, AREA, size, CELL), (0.0, 0.0));
        // 1920 - 384 = 1536 = 16 cells: the last column a medium widget fits in.
        assert_eq!(snap_inside(1900.0, 20.0, AREA, size, CELL), (1536.0, 0.0));
        assert_eq!(snap_inside(140.0, 30.0, AREA, size, CELL), (96.0, 0.0));
    }

    #[test]
    fn first_free_slot_fills_rows_from_the_top_left() {
        let size = CELL.size_of(GridSize::default());
        assert_eq!(first_free_slot(AREA, size, CELL, &[]), Some((0.0, 0.0)));
        let taken = [Rect::new(0.0, 0.0, 384.0, 168.0)];
        assert_eq!(
            first_free_slot(AREA, size, CELL, &taken),
            Some((384.0, 0.0))
        );
    }

    #[test]
    fn a_full_area_has_no_free_slot() {
        let small = Rect::new(0.0, 0.0, 384.0, 168.0);
        let size = CELL.size_of(GridSize::default());
        assert_eq!(first_free_slot(small, size, CELL, &[small]), None);
        let tiny = Rect::new(0.0, 0.0, 100.0, 100.0);
        assert_eq!(first_free_slot(tiny, size, CELL, &[]), None);
    }

    #[test]
    fn widgets_sharing_an_edge_do_not_overlap() {
        let a = Rect::new(0.0, 0.0, 384.0, 168.0);
        let b = Rect::new(384.0, 0.0, 384.0, 168.0);
        assert!(!overlaps(a, b));
        assert!(overlaps(a, Rect::new(383.0, 0.0, 10.0, 10.0)));
    }

    #[test]
    fn nearest_free_slot_avoids_occupied_cells() {
        let size = CELL.size_of(GridSize::MIN);
        let taken = [Rect::new(192.0, 0.0, 192.0, 168.0)];
        // Dropped right on the occupied widget: the free slot just below it is the closest
        // (168 px away), closer than the one to its right (184 px).
        assert_eq!(
            nearest_free_slot(200.0, 0.0, AREA, size, CELL, &taken),
            Some((192.0, 168.0))
        );
        assert_eq!(
            nearest_free_slot(10.0, 10.0, AREA, size, CELL, &[]),
            Some((0.0, 0.0))
        );
    }
}
