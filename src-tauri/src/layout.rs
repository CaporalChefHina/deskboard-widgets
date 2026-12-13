//! Where every widget goes: snapped to the icon grid of its screen, brought back if no
//! screen shows it, and never overlapping another widget. Pure, so it is unit-tested.

use crate::grid::{self, Cell, GridSize};
use crate::placement::{self, Rect};

/// What the layout needs to know about a widget.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Placed {
    pub x: f64,
    pub y: f64,
    pub size: GridSize,
}

/// The screens, as work areas in logical pixels.
#[derive(Debug, Clone)]
pub struct Screens {
    pub all: Vec<Rect>,
    pub primary: Rect,
}

impl Screens {
    /// Work area a widget at `rect` belongs to, or the primary one.
    pub fn area_of(&self, rect: Rect) -> Rect {
        self.area_for(rect).unwrap_or(self.primary)
    }

    /// Work area containing the point, or the one the rectangle overlaps most.
    fn area_for(&self, rect: Rect) -> Option<Rect> {
        let (cx, cy) = (rect.x + rect.width / 2.0, rect.y + rect.height / 2.0);
        self.all
            .iter()
            .copied()
            .find(|a| cx >= a.x && cx < a.x + a.width && cy >= a.y && cy < a.y + a.height)
            .or_else(|| {
                placement::is_reachable(rect, &self.all)
                    .then(|| {
                        self.all
                            .iter()
                            .copied()
                            .find(|a| placement::is_reachable(rect, &[*a]))
                    })
                    .flatten()
            })
    }
}

fn rect_of(p: Placed, cell: Cell) -> Rect {
    let (w, h) = cell.size_of(p.size);
    Rect::new(p.x, p.y, w, h)
}

/// Final position of one widget, given the widgets already placed.
pub fn place(widget: Placed, screens: &Screens, cell: Cell, others: &[Rect]) -> (f64, f64) {
    let size = cell.size_of(widget.size);
    let primary_slot = || grid::first_free_slot(screens.primary, size, cell, others);
    let Some(area) = screens.area_for(rect_of(widget, cell)) else {
        // No screen shows it anymore (unplugged): first free slot of the primary screen.
        return primary_slot().unwrap_or((screens.primary.x, screens.primary.y));
    };
    let (x, y) = grid::snap(widget.x, widget.y, area, cell);
    grid::nearest_free_slot(x, y, area, size, cell, others)
        .or_else(primary_slot)
        // Every screen is full: overlap rather than lose the widget.
        .unwrap_or((area.x, area.y))
}

/// Positions of every widget, in order: earlier widgets keep their spot.
pub fn arrange(widgets: &[Placed], screens: &Screens, cell: Cell) -> Vec<(f64, f64)> {
    let mut placed: Vec<Rect> = Vec::with_capacity(widgets.len());
    widgets
        .iter()
        .map(|w| {
            let (x, y) = place(*w, screens, cell, &placed);
            let (width, height) = cell.size_of(w.size);
            placed.push(Rect::new(x, y, width, height));
            (x, y)
        })
        .collect()
}

/// Where every widget goes while `dragged` is held at `at`, as on iOS: the dragged widget
/// takes the grid slot under it, a widget in its way takes the place it left (a swap) or
/// else the free slot nearest its home, and every other widget stays at home. Computed from the home positions each time, so
/// a widget pushed aside comes back when the dragged one moves on.
///
/// When the widgets in the way cannot all move, the dragged widget goes to the free slot
/// nearest to `at` instead and nobody moves.
pub fn reflow(
    dragged: usize,
    at: (f64, f64),
    homes: &[Placed],
    screens: &Screens,
    cell: Cell,
) -> Vec<(f64, f64)> {
    let mut positions: Vec<(f64, f64)> = homes.iter().map(|p| (p.x, p.y)).collect();
    let Some(held) = homes.get(dragged) else {
        return positions;
    };
    let size = cell.size_of(held.size);
    let moved = Placed {
        x: at.0,
        y: at.1,
        ..*held
    };
    let area = screens
        .area_for(rect_of(moved, cell))
        .unwrap_or(screens.primary);
    let (tx, ty) = grid::snap_inside(at.0, at.1, area, size, cell);
    let target = Rect::new(tx, ty, size.0, size.1);

    let in_way = |i: usize| i != dragged && grid::overlaps(rect_of(homes[i], cell), target);
    let mut occupied: Vec<Rect> = std::iter::once(target)
        .chain(
            (0..homes.len())
                .filter(|&i| i != dragged && !in_way(i))
                .map(|i| rect_of(homes[i], cell)),
        )
        .collect();
    let mut pushed = true;
    for i in (0..homes.len()).filter(|&i| in_way(i)) {
        let home = homes[i];
        let other_size = cell.size_of(home.size);
        let other_area = screens.area_for(rect_of(home, cell)).unwrap_or(area);
        let swap = Rect::new(held.x, held.y, other_size.0, other_size.1);
        let slot = if grid::fits(swap, other_area, &occupied) {
            Some((held.x, held.y))
        } else {
            grid::nearest_free_slot(home.x, home.y, other_area, other_size, cell, &occupied)
        };
        let Some((x, y)) = slot else {
            pushed = false;
            break;
        };
        occupied.push(Rect::new(x, y, other_size.0, other_size.1));
        positions[i] = (x, y);
    }
    if pushed {
        positions[dragged] = (tx, ty);
        return positions;
    }
    // Not enough room to push: keep everyone home, drop on the nearest free slot.
    let homes_only: Vec<Rect> = (0..homes.len())
        .filter(|&i| i != dragged)
        .map(|i| rect_of(homes[i], cell))
        .collect();
    let mut positions: Vec<(f64, f64)> = homes.iter().map(|p| (p.x, p.y)).collect();
    positions[dragged] =
        grid::nearest_free_slot(tx, ty, area, size, cell, &homes_only).unwrap_or((held.x, held.y));
    positions
}

/// Where a new widget of `size` goes: the free slot of the primary screen that covers the
/// fewest desktop `icons` (logical rectangles; empty when they cannot be read), from the
/// top-right corner.
pub fn slot_for_new(
    size: GridSize,
    existing: &[Placed],
    screens: &Screens,
    cell: Cell,
    icons: &[Rect],
) -> (f64, f64) {
    let others: Vec<Rect> = existing.iter().map(|p| rect_of(*p, cell)).collect();
    grid::roomiest_free_slot(screens.primary, cell.size_of(size), cell, &others, icons)
        .unwrap_or((screens.primary.x, screens.primary.y))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::DEFAULT_CELL as CELL;

    fn screens() -> Screens {
        let main = Rect::new(0.0, 0.0, 1920.0, 1032.0);
        let right = Rect::new(1920.0, 0.0, 1920.0, 1032.0);
        Screens {
            all: vec![main, right],
            primary: main,
        }
    }

    fn medium(x: f64, y: f64) -> Placed {
        Placed {
            x,
            y,
            size: GridSize::default(),
        }
    }

    #[test]
    fn widgets_snap_to_the_grid_of_their_screen() {
        assert_eq!(
            arrange(
                &[medium(110.0, 90.0), medium(1950.0, 10.0)],
                &screens(),
                CELL
            ),
            vec![(96.0, 84.0), (1920.0, 0.0)]
        );
    }

    #[test]
    fn an_overlapping_widget_moves_to_the_nearest_free_slot() {
        let positions = arrange(&[medium(0.0, 0.0), medium(96.0, 0.0)], &screens(), CELL);
        assert_eq!(positions[0], (0.0, 0.0));
        assert_ne!(positions[1], (96.0, 0.0));
        let (x, y) = positions[1];
        assert!(x >= 384.0 || y >= 168.0, "{positions:?}");
    }

    #[test]
    fn a_widget_on_an_unplugged_screen_comes_back_to_a_free_slot_of_the_primary() {
        let one_screen = Screens {
            all: vec![Rect::new(0.0, 0.0, 1920.0, 1032.0)],
            primary: Rect::new(0.0, 0.0, 1920.0, 1032.0),
        };
        let positions = arrange(
            &[medium(0.0, 0.0), medium(2500.0, 300.0)],
            &one_screen,
            CELL,
        );
        assert_eq!(positions[1].1, 0.0);
        assert!(positions[1].0 >= 384.0);
    }

    fn small(x: f64, y: f64) -> Placed {
        Placed {
            x,
            y,
            size: GridSize::MIN,
        }
    }

    fn rects(homes: &[Placed], positions: &[(f64, f64)]) -> Vec<Rect> {
        homes
            .iter()
            .zip(positions)
            .map(|(p, (x, y))| {
                let (w, h) = CELL.size_of(p.size);
                Rect::new(*x, *y, w, h)
            })
            .collect()
    }

    fn assert_no_overlap(rects: &[Rect]) {
        for (i, a) in rects.iter().enumerate() {
            for b in &rects[i + 1..] {
                assert!(!grid::overlaps(*a, *b), "{a:?} overlaps {b:?}");
            }
        }
    }

    #[test]
    fn dragging_over_free_space_moves_nobody_else() {
        let homes = [medium(0.0, 0.0), medium(0.0, 168.0)];
        let positions = reflow(0, (1000.0, 500.0), &homes, &screens(), CELL);
        assert_eq!(positions[1], (0.0, 168.0));
        assert_eq!(positions[0], (960.0, 504.0));
    }

    #[test]
    fn a_widget_in_the_way_moves_aside_and_comes_back() {
        let homes = [small(0.0, 0.0), small(192.0, 0.0), small(0.0, 168.0)];
        let positions = reflow(0, (200.0, 10.0), &homes, &screens(), CELL);
        assert_eq!(positions[0], (192.0, 0.0));
        assert_ne!(positions[1], (192.0, 0.0));
        assert_eq!(positions[2], (0.0, 168.0));
        assert_no_overlap(&rects(&homes, &positions));
        // Moving on: the pushed widget goes back home.
        let positions = reflow(0, (800.0, 400.0), &homes, &screens(), CELL);
        assert_eq!(positions[1], (192.0, 0.0));
    }

    #[test]
    fn a_pushed_widget_takes_the_free_slot_nearest_its_home() {
        let homes = [small(0.0, 0.0), small(192.0, 0.0)];
        let positions = reflow(0, (192.0, 0.0), &homes, &screens(), CELL);
        // The dragged widget's own home is now free and right next door.
        assert_eq!(positions[1], (0.0, 0.0));
    }

    #[test]
    fn without_room_to_push_the_dragged_widget_takes_the_nearest_free_slot() {
        // Room for three small widgets: the medium one cannot move out of the way.
        let strip = Rect::new(0.0, 0.0, 576.0, 168.0);
        let one = Screens {
            all: vec![strip],
            primary: strip,
        };
        let homes = [small(0.0, 0.0), medium(192.0, 0.0)];
        let positions = reflow(0, (192.0, 0.0), &homes, &one, CELL);
        assert_eq!(positions, vec![(0.0, 0.0), (192.0, 0.0)]);
    }

    /// A column of desktop icons down the left edge, as Windows lines them up.
    fn icon_column(count: u32) -> Vec<Rect> {
        (0..count)
            .map(|i| Rect::new(0.0, f64::from(i) * CELL.height, CELL.width, CELL.height))
            .collect()
    }

    #[test]
    fn new_widgets_start_from_the_top_right_corner() {
        // 1920 wide: 20 columns of 96; a 2-column widget starts at column 18.
        assert_eq!(
            slot_for_new(GridSize::MIN, &[], &screens(), CELL, &[]),
            (1728.0, 0.0)
        );
    }

    #[test]
    fn new_widgets_take_the_next_free_slot_leftwards() {
        let existing = [Placed {
            x: 1728.0,
            y: 0.0,
            size: GridSize::MIN,
        }];
        assert_eq!(
            slot_for_new(GridSize::MIN, &existing, &screens(), CELL, &[]),
            (1536.0, 0.0)
        );
    }

    #[test]
    fn new_widgets_avoid_the_desktop_icons() {
        let icons = icon_column(12);
        let (x, y) = slot_for_new(GridSize::default(), &[], &screens(), CELL, &icons);
        let size = CELL.size_of(GridSize::default());
        let slot = Rect::new(x, y, size.0, size.1);
        assert!(icons.iter().all(|i| !grid::overlaps(slot, *i)));
    }

    #[test]
    fn a_crowded_desktop_gets_the_slot_covering_the_fewest_icons() {
        // Icons everywhere on a small screen, except one cell at the bottom right.
        let area = Rect::new(0.0, 0.0, 4.0 * CELL.width, 2.0 * CELL.height);
        let small = Screens {
            all: vec![area],
            primary: area,
        };
        let icons: Vec<Rect> = (0..4)
            .flat_map(|c| (0..2).map(move |r| (c, r)))
            .filter(|&(c, r)| (c, r) != (3, 1))
            .map(|(c, r)| {
                Rect::new(
                    f64::from(c) * CELL.width,
                    f64::from(r) * CELL.height,
                    CELL.width,
                    CELL.height,
                )
            })
            .collect();
        assert_eq!(
            slot_for_new(GridSize::new(2, 1), &[], &small, CELL, &icons),
            (192.0, 84.0)
        );
    }
}
