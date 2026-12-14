//! Where the practice line sits on the screen: the guide lines in line
//! units (as `sparkhill_tracing`'s demonstration lays a word out, y down,
//! the cap line at 0 and the base line at 100) fitted into the window, with
//! room below for the Done button. Bevy's world has y up and its origin in
//! the middle of the window.

use bevy::math::Vec2;

/// The top of the writing area, in line units.
pub const TOP: f32 = -10.0;
/// The cap line, where capitals and tall letters reach.
pub const CAP_LINE: f32 = 0.0;
/// The dashed mean line, where small letters reach.
pub const MEAN_LINE: f32 = 50.0;
/// The base line every letter sits on.
pub const BASE_LINE: f32 = 100.0;
/// The beard line, where tails (g, j, p, q, y) reach.
pub const BEARD_LINE: f32 = 150.0;
/// The bottom of the writing area, in line units.
pub const BOTTOM: f32 = 160.0;

/// Space kept left and right of the word, in line units.
const SIDE: f32 = 20.0;
/// The narrowest word the stage is fitted for, so one thin letter (an l or
/// an i) isn't drawn huge.
const NARROWEST: f32 = 100.0;
/// Space around the stage, in logical pixels.
pub const MARGIN: f32 = 16.0;
/// Height of the bar under the stage that holds the Done button, in
/// logical pixels.
pub const BAR: f32 = 76.0;

/// How line units map to the world for one window size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stage {
    /// Logical pixels per line unit.
    pub scale: f32,
    /// The point, in line units, drawn at the middle of the stage.
    pub centre: Vec2,
    /// How far above the window's middle the stage's middle is, in pixels,
    /// to leave the bar below it.
    pub lift: f32,
    /// The window's size, in logical pixels.
    pub window: Vec2,
    /// Height of the bar under the stage for the button, in logical
    /// pixels: [`BAR`] on its own, 0 inside the web page, whose own
    /// buttons stand in for it.
    pub bar: f32,
}

impl Stage {
    /// Fits a word `width` line units wide into `window` (logical pixels),
    /// above a bar `bar` pixels tall.
    #[must_use]
    pub fn fit(width: f32, window: Vec2, bar: f32) -> Stage {
        let wide = width.max(NARROWEST) + 2.0 * SIDE;
        let tall = BOTTOM - TOP;
        let room = Vec2::new(
            (window.x - 2.0 * MARGIN).max(1.0),
            (window.y - 2.0 * MARGIN - bar).max(1.0),
        );
        Stage {
            scale: (room.x / wide).min(room.y / tall).max(0.01),
            centre: Vec2::new(width / 2.0, f32::midpoint(TOP, BOTTOM)),
            lift: bar / 2.0,
            window,
            bar,
        }
    }

    /// The world position of a point in line units.
    #[must_use]
    pub fn to_world(&self, p: Vec2) -> Vec2 {
        Vec2::new(
            (p.x - self.centre.x) * self.scale,
            -(p.y - self.centre.y) * self.scale + self.lift,
        )
    }

    /// The point in line units under a world position.
    #[must_use]
    pub fn to_units(&self, w: Vec2) -> Vec2 {
        Vec2::new(
            w.x / self.scale + self.centre.x,
            -(w.y - self.lift) / self.scale + self.centre.y,
        )
    }

    /// The world position of a point in window coordinates (logical
    /// pixels from the top left, as Bevy reports the cursor and touches).
    #[must_use]
    pub fn window_to_world(&self, p: Vec2) -> Vec2 {
        Vec2::new(p.x - self.window.x / 2.0, self.window.y / 2.0 - p.y)
    }

    /// The left and right ends of the guide lines, in line units: the
    /// whole width of the window.
    #[must_use]
    pub fn line_ends(&self) -> (f32, f32) {
        let half = self.window.x / 2.0 / self.scale;
        (self.centre.x - half, self.centre.x + half)
    }

    /// The Done button's middle and size, in world units.
    #[must_use]
    pub fn button(&self) -> (Vec2, Vec2) {
        let size = Vec2::new((self.window.x - 2.0 * MARGIN).clamp(1.0, 480.0), 52.0);
        let middle = Vec2::new(0.0, -self.window.y / 2.0 + MARGIN + size.y / 2.0);
        (middle, size)
    }

    /// Whether a world position is on the Done button.
    #[must_use]
    pub fn on_button(&self, w: Vec2) -> bool {
        if self.bar <= 0.0 {
            return false;
        }
        let (middle, size) = self.button();
        (w - middle).abs().cmple(size / 2.0).all()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PHONE: Vec2 = Vec2::new(390.0, 844.0);
    const DESKTOP: Vec2 = Vec2::new(1280.0, 800.0);

    #[test]
    fn a_point_comes_back_from_the_world_unchanged() {
        let stage = Stage::fit(240.0, DESKTOP, BAR);
        for p in [Vec2::ZERO, Vec2::new(240.0, 100.0), Vec2::new(-5.0, 150.0)] {
            let back = stage.to_units(stage.to_world(p));
            assert!((back - p).length() < 1e-3, "{p} came back as {back}");
        }
    }

    #[test]
    fn the_word_and_its_lines_fit_inside_the_window_above_the_bar() {
        for window in [PHONE, DESKTOP, Vec2::new(844.0, 390.0)] {
            for width in [30.0, 90.0, 400.0] {
                let stage = Stage::fit(width, window, BAR);
                let top_left = stage.to_world(Vec2::new(0.0, TOP));
                let bottom_right = stage.to_world(Vec2::new(width, BOTTOM));
                assert!(top_left.x >= -window.x / 2.0 + MARGIN - 1e-3);
                assert!(bottom_right.x <= window.x / 2.0 - MARGIN + 1e-3);
                assert!(top_left.y <= window.y / 2.0 - MARGIN + 1e-3);
                let (button, size) = stage.button();
                assert!(
                    bottom_right.y >= button.y + size.y / 2.0 - 1e-3,
                    "{width} in {window}: the stage runs into the button"
                );
            }
        }
    }

    #[test]
    fn y_runs_up_in_the_world_and_down_in_line_units() {
        let stage = Stage::fit(100.0, PHONE, BAR);
        assert!(
            stage.to_world(Vec2::new(0.0, CAP_LINE)).y
                > stage.to_world(Vec2::new(0.0, BASE_LINE)).y
        );
    }

    #[test]
    fn the_cursor_maps_to_the_world_from_the_top_left() {
        let stage = Stage::fit(100.0, PHONE, BAR);
        assert_eq!(stage.window_to_world(PHONE / 2.0), Vec2::ZERO);
        assert_eq!(stage.window_to_world(Vec2::ZERO), Vec2::new(-195.0, 422.0));
    }

    #[test]
    fn the_button_is_hit_only_inside_it() {
        let stage = Stage::fit(100.0, PHONE, BAR);
        let (middle, size) = stage.button();
        assert!(stage.on_button(middle));
        assert!(stage.on_button(middle + size / 2.0 - Vec2::ONE));
        assert!(!stage.on_button(middle + Vec2::new(0.0, size.y)));
        assert!(!stage.on_button(Vec2::ZERO));
    }

    #[test]
    fn inside_the_web_page_there_is_no_bar_and_no_button_to_hit() {
        let stage = Stage::fit(100.0, PHONE, 0.0);
        let with_bar = Stage::fit(100.0, PHONE, BAR);
        assert!(!stage.on_button(stage.button().0));
        assert!(stage.scale >= with_bar.scale);
        assert!(stage.lift.abs() < f32::EPSILON);
    }

    #[test]
    fn the_guide_lines_cross_the_whole_window() {
        let stage = Stage::fit(100.0, DESKTOP, BAR);
        let (left, right) = stage.line_ends();
        assert!((stage.to_world(Vec2::new(left, 0.0)).x + DESKTOP.x / 2.0).abs() < 1e-3);
        assert!((stage.to_world(Vec2::new(right, 0.0)).x - DESKTOP.x / 2.0).abs() < 1e-3);
    }
}
