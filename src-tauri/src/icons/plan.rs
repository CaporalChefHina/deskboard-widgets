//! Where desktop icons covered by a widget go, as on the iOS home screen: each one moves
//! to the free icon cell nearest to it, and stays there. Pure, in the ListView's own
//! coordinates (physical pixels), so it is unit-tested.

use crate::grid::overlaps;
use crate::placement::Rect;

/// The desktop icon grid: cell `(col, row)` starts at `origin + (col, row) × spacing`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct IconGrid {
    pub origin: (f64, f64),
    pub spacing: (f64, f64),
}

impl IconGrid {
    /// The grid the icons sit on, from one icon's position (icons are aligned to the grid).
    pub fn through(position: (f64, f64), spacing: (f64, f64)) -> Self {
        Self {
            origin: (
                position.0.rem_euclid(spacing.0),
                position.1.rem_euclid(spacing.1),
            ),
            spacing,
        }
    }

    fn cell_at(&self, col: i64, row: i64) -> Rect {
        Rect::new(
            self.origin.0 + col as f64 * self.spacing.0,
            self.origin.1 + row as f64 * self.spacing.1,
            self.spacing.0,
            self.spacing.1,
        )
    }

    /// Grid cell nearest to an icon position.
    fn index_of(&self, position: (f64, f64)) -> (i64, i64) {
        (
            ((position.0 - self.origin.0) / self.spacing.0).round() as i64,
            ((position.1 - self.origin.1) / self.spacing.1).round() as i64,
        )
    }

    fn cell_of(&self, position: (f64, f64)) -> Rect {
        let (col, row) = self.index_of(position);
        self.cell_at(col, row)
    }

    /// Every cell lying entirely inside `area`.
    fn cells_in(&self, area: Rect) -> impl Iterator<Item = (i64, i64)> + '_ {
        let first = |start: f64, origin: f64, step: f64| ((start - origin) / step).ceil() as i64;
        let last = |end: f64, origin: f64, step: f64| ((end - origin) / step).floor() as i64 - 1;
        let (c0, c1) = (
            first(area.x, self.origin.0, self.spacing.0),
            last(area.x + area.width, self.origin.0, self.spacing.0),
        );
        let (r0, r1) = (
            first(area.y, self.origin.1, self.spacing.1),
            last(area.y + area.height, self.origin.1, self.spacing.1),
        );
        (r0..=r1).flat_map(move |row| (c0..=c1).map(move |col| (col, row)))
    }
}

fn center(rect: Rect) -> (f64, f64) {
    (rect.x + rect.width / 2.0, rect.y + rect.height / 2.0)
}

fn contains(rect: Rect, point: (f64, f64)) -> bool {
    point.0 >= rect.x
        && point.0 < rect.x + rect.width
        && point.1 >= rect.y
        && point.1 < rect.y + rect.height
}

/// New position of every icon: an icon whose cell has its centre under a widget goes to
/// the free cell nearest to it (on a screen, under no widget, holding no other icon);
/// every other icon stays. An icon with nowhere to go stays too.
pub fn plan(
    icons: &[(f64, f64)],
    grid: IconGrid,
    areas: &[Rect],
    widgets: &[Rect],
) -> Vec<(f64, f64)> {
    let covered = |p: (f64, f64)| {
        let c = center(grid.cell_of(p));
        widgets.iter().any(|w| contains(*w, c))
    };
    let mut taken: std::collections::HashSet<(i64, i64)> = icons
        .iter()
        .filter(|p| !covered(**p))
        .map(|p| grid.index_of(*p))
        .collect();
    let free: Vec<(i64, i64)> = areas
        .iter()
        .flat_map(|a| grid.cells_in(*a))
        .filter(|(c, r)| !widgets.iter().any(|w| overlaps(*w, grid.cell_at(*c, *r))))
        .collect();
    let mut result = icons.to_vec();
    for (i, position) in icons.iter().enumerate() {
        if !covered(*position) {
            continue;
        }
        let here = grid.cell_of(*position);
        let nearest = free
            .iter()
            .filter(|index| !taken.contains(index))
            .min_by(|a, b| {
                let d = |(c, r): &(i64, i64)| {
                    let cell = grid.cell_at(*c, *r);
                    (cell.x - here.x).powi(2) + (cell.y - here.y).powi(2)
                };
                d(a).total_cmp(&d(b))
            })
            .copied();
        if let Some((col, row)) = nearest {
            taken.insert((col, row));
            let cell = grid.cell_at(col, row);
            // Same place inside its new cell as inside the old one.
            result[i] = (
                cell.x + (position.0 - here.x),
                cell.y + (position.1 - here.y),
            );
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    const SPACING: (f64, f64) = (96.0, 84.0);
    const GRID: IconGrid = IconGrid {
        origin: (0.0, 0.0),
        spacing: SPACING,
    };
    const SCREEN: Rect = Rect {
        x: 0.0,
        y: 0.0,
        width: 960.0,
        height: 840.0,
    };

    #[test]
    fn the_grid_goes_through_any_icon() {
        let grid = IconGrid::through((206.0, 170.0), SPACING);
        assert_eq!(grid.origin, (14.0, 2.0));
    }

    #[test]
    fn icons_out_of_the_way_stay() {
        let icons = [(0.0, 0.0), (96.0, 84.0)];
        let widget = Rect::new(480.0, 420.0, 384.0, 168.0);
        assert_eq!(plan(&icons, GRID, &[SCREEN], &[widget]), icons.to_vec());
    }

    #[test]
    fn a_covered_icon_moves_to_the_nearest_free_cell() {
        // A 4 × 2 widget on columns 1-4, rows 0-1; the icon was at column 2, row 1.
        let widget = Rect::new(96.0, 0.0, 384.0, 168.0);
        let moved = plan(&[(192.0, 84.0)], GRID, &[SCREEN], &[widget]);
        // Column 2, row 2: right below the widget, 84 px away (column 0 is 192 px away).
        assert_eq!(moved, vec![(192.0, 168.0)]);
    }

    #[test]
    fn two_covered_icons_never_share_a_cell_nor_take_an_icons_cell() {
        let widget = Rect::new(96.0, 0.0, 384.0, 168.0);
        let icons = [(192.0, 84.0), (288.0, 84.0), (192.0, 168.0)];
        let moved = plan(&icons, GRID, &[SCREEN], &[widget]);
        assert_eq!(moved[2], (192.0, 168.0)); // not covered: stays
        assert_ne!(moved[0], moved[1]);
        for p in &moved[..2] {
            assert_ne!(*p, (192.0, 168.0));
            let c = center(GRID.cell_of(*p));
            assert!(!contains(widget, c), "{p:?} still under the widget");
        }
    }

    #[test]
    fn keeps_the_icon_offset_inside_its_cell() {
        let grid = IconGrid::through((206.0, 86.0), SPACING);
        let widget = Rect::new(110.0, 2.0, 384.0, 168.0);
        let moved = plan(&[(206.0, 86.0)], grid, &[SCREEN], &[widget]);
        assert_eq!(moved, vec![(206.0, 170.0)]);
    }

    #[test]
    fn never_moves_an_icon_off_the_screens() {
        // The whole screen is covered but one cell, at the bottom right.
        let widget = Rect::new(0.0, 0.0, 960.0, 756.0);
        let wide = Rect::new(0.0, 756.0, 864.0, 84.0);
        let moved = plan(&[(0.0, 0.0)], GRID, &[SCREEN], &[widget, wide]);
        assert_eq!(moved, vec![(864.0, 756.0)]);
        // No free cell at all: the icon stays where it is.
        let all = Rect::new(0.0, 0.0, 960.0, 840.0);
        assert_eq!(
            plan(&[(0.0, 0.0)], GRID, &[SCREEN], &[all]),
            vec![(0.0, 0.0)]
        );
    }
}
