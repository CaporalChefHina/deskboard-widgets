//! Rectangles in logical pixels, and whether a widget can still be grabbed on a screen.
//!
//! Monitors are given by their work area (without the taskbar).

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl Rect {
    pub fn new(x: f64, y: f64, width: f64, height: f64) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    fn intersection(&self, other: &Rect) -> Option<Rect> {
        let left = self.x.max(other.x);
        let top = self.y.max(other.y);
        let right = (self.x + self.width).min(other.x + other.width);
        let bottom = (self.y + self.height).min(other.y + other.height);
        (right > left && bottom > top).then(|| Rect::new(left, top, right - left, bottom - top))
    }
}

/// Height of the strip at the top of a widget that must stay grabbable (its header).
pub const GRAB_STRIP_HEIGHT: f64 = 32.0;
/// Minimum grabbable width of that strip on some screen.
pub const MIN_VISIBLE_WIDTH: f64 = 64.0;

/// True if the user can still grab the widget header on one of the screens.
pub fn is_reachable(window: Rect, monitors: &[Rect]) -> bool {
    let strip = Rect::new(window.x, window.y, window.width, GRAB_STRIP_HEIGHT);
    monitors.iter().any(|m| {
        strip
            .intersection(m)
            .is_some_and(|i| i.width >= MIN_VISIBLE_WIDTH.min(window.width))
    })
}

/// Empty space between two neighbouring widgets (logical pixels). Each window is drawn
/// half of it inside its grid slot on every side; the slot itself does not change.
pub const WIDGET_GAP: f64 = 8.0;

/// The window drawn for a grid slot (or an expanded frame): the slot minus the gap.
pub fn window_of(slot: Rect) -> Rect {
    let inset = WIDGET_GAP / 2.0;
    Rect::new(
        slot.x + inset,
        slot.y + inset,
        (slot.width - WIDGET_GAP).max(1.0),
        (slot.height - WIDGET_GAP).max(1.0),
    )
}

/// The grid slot (or expanded frame) a window is drawn in: the inverse of [`window_of`].
pub fn slot_of(window: Rect) -> Rect {
    let inset = WIDGET_GAP / 2.0;
    Rect::new(
        window.x - inset,
        window.y - inset,
        window.width + WIDGET_GAP,
        window.height + WIDGET_GAP,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_window_sits_inside_its_slot_with_half_the_gap_on_each_side() {
        let slot = Rect::new(96.0, 84.0, 384.0, 168.0);
        let window = window_of(slot);
        assert_eq!(window, Rect::new(100.0, 88.0, 376.0, 160.0));
        assert_eq!(slot_of(window), slot);
    }

    #[test]
    fn neighbouring_windows_leave_the_whole_gap_between_them() {
        let left = window_of(Rect::new(0.0, 0.0, 384.0, 168.0));
        let right = window_of(Rect::new(384.0, 0.0, 384.0, 168.0));
        assert_eq!(right.x - (left.x + left.width), WIDGET_GAP);
    }

    const MAIN: Rect = Rect {
        x: 0.0,
        y: 0.0,
        width: 1920.0,
        height: 1040.0,
    };
    // Second screen on the left, slightly higher.
    const LEFT: Rect = Rect {
        x: -1280.0,
        y: -200.0,
        width: 1280.0,
        height: 984.0,
    };

    #[test]
    fn a_widget_on_any_screen_is_reachable() {
        assert!(is_reachable(
            Rect::new(100.0, 100.0, 380.0, 560.0),
            &[MAIN, LEFT]
        ));
        assert!(is_reachable(
            Rect::new(-900.0, -100.0, 380.0, 560.0),
            &[MAIN, LEFT]
        ));
    }

    #[test]
    fn a_widget_on_an_unplugged_screen_is_not() {
        assert!(!is_reachable(
            Rect::new(-900.0, -100.0, 380.0, 560.0),
            &[MAIN]
        ));
    }

    #[test]
    fn a_widget_whose_header_is_above_the_screen_is_not() {
        assert!(!is_reachable(
            Rect::new(100.0, -40.0, 380.0, 560.0),
            &[MAIN]
        ));
    }

    #[test]
    fn a_sliver_too_thin_to_grab_does_not_count() {
        assert!(!is_reachable(
            Rect::new(1900.0, 100.0, 380.0, 560.0),
            &[MAIN]
        ));
        assert!(is_reachable(
            Rect::new(1800.0, 100.0, 380.0, 560.0),
            &[MAIN]
        ));
    }
}
