//! The book's shape and how a page turns, with no browser in it, so it can
//! be tested anywhere.
//!
//! Pages are numbered from 0 (the front cover). Open flat, a view shows two
//! pages: `[-|0]`, `[1|2]`, `[3|4]` … `[27|-]`. On an upright phone a view
//! is one page.

/// How many pages show at once.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layout {
    /// One page, for an upright phone.
    Single,
    /// Two facing pages.
    Spread,
}

/// Which side of the fold a page lies on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
}

/// How one page is drawn at one moment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pose {
    pub page: usize,
    pub side: Side,
    /// Degrees turned about the fold: 0 lies flat.
    pub angle: f64,
    /// The page in the air, drawn over the others.
    pub turning: bool,
}

/// Everything drawn at one moment.
#[derive(Debug, Clone, PartialEq)]
pub struct Scene {
    pub poses: Vec<Pose>,
    /// How far the book sits from the middle, in page widths: a closed book
    /// is centered on its cover, an open one on its fold.
    pub shift: f64,
}

impl Layout {
    /// How many views a book of `pages` pages has.
    #[must_use]
    pub fn views(self, pages: usize) -> usize {
        match self {
            Layout::Single => pages,
            Layout::Spread => pages / 2 + 1,
        }
    }

    /// The view that shows `page`.
    #[must_use]
    pub fn view_of(self, page: usize) -> usize {
        match self {
            Layout::Single => page,
            Layout::Spread => page.div_ceil(2),
        }
    }

    /// The left and right pages of a view.
    #[must_use]
    pub fn pages(self, view: usize, pages: usize) -> [Option<usize>; 2] {
        match self {
            Layout::Single => [None, Some(view).filter(|p| *p < pages)],
            Layout::Spread => [
                (2 * view).checked_sub(1).filter(|p| *p < pages),
                Some(2 * view).filter(|p| *p < pages),
            ],
        }
    }

    /// The first page a view shows, which the address remembers.
    #[must_use]
    pub fn first_page(self, view: usize) -> usize {
        match self {
            Layout::Single => view,
            Layout::Spread => (2 * view).saturating_sub(1),
        }
    }

    fn shift(self, view: usize, pages: usize) -> f64 {
        match self {
            Layout::Single => 0.0,
            Layout::Spread if view == 0 => -0.5,
            Layout::Spread if view + 1 == self.views(pages) => 0.5,
            Layout::Spread => 0.0,
        }
    }

    /// The book lying still at `view`.
    #[must_use]
    pub fn still(self, view: usize, pages: usize) -> Scene {
        let [left, right] = self.pages(view, pages);
        let flat = |page, side| Pose {
            page,
            side,
            angle: 0.0,
            turning: false,
        };
        Scene {
            poses: left
                .map(|p| flat(p, Side::Left))
                .into_iter()
                .chain(right.map(|p| flat(p, Side::Right)))
                .collect(),
            shift: self.shift(view, pages),
        }
    }

    /// The book part way between `view` and the next one: `progress` 0 is
    /// `view` lying still, 1 is `view + 1`. Turning back runs it in reverse.
    #[must_use]
    pub fn between(self, view: usize, progress: f64, pages: usize) -> Scene {
        let progress = progress.clamp(0.0, 1.0);
        let [left, front] = self.pages(view, pages);
        let [back, right] = self.pages(view + 1, pages);
        let mut poses = Vec::new();
        let mut add = |page: Option<usize>, side, angle, turning| {
            if let Some(page) = page {
                poses.push(Pose {
                    page,
                    side,
                    angle,
                    turning,
                });
            }
        };
        add(left, Side::Left, 0.0, false);
        add(right, Side::Right, 0.0, false);
        add(front, Side::Right, -180.0 * progress, true);
        add(back, Side::Left, 180.0 - 180.0 * progress, true);
        let (from, to) = (self.shift(view, pages), self.shift(view + 1, pages));
        Scene {
            poses,
            shift: from + (to - from) * progress,
        }
    }
}

/// Where a drag is going.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Forward,
    Back,
}

/// The least a finger moves, in pixels, before it is a drag and not a tap.
pub const TAP_SLOP: f64 = 8.0;

/// How far a turn has gone when the finger has moved `dx` pixels over a page
/// `width` pixels wide, as [`Layout::between`]'s progress.
#[must_use]
pub fn drag_progress(direction: Direction, dx: f64, width: f64) -> f64 {
    let moved = (dx / width.max(1.0) / 1.2).clamp(-1.0, 1.0);
    match direction {
        Direction::Forward => (-moved).max(0.0),
        Direction::Back => 1.0 - moved.max(0.0),
    }
}

/// Whether letting go finishes the turn: past a third of the way, or a quick
/// flick (`speed` in pixels a millisecond, positive to the right).
#[must_use]
pub fn finishes(direction: Direction, progress: f64, speed: f64) -> bool {
    match direction {
        Direction::Forward => speed < -0.35 || (progress > 0.33 && speed < 0.35),
        Direction::Back => speed > 0.35 || (progress < 0.67 && speed > -0.35),
    }
}

/// Ease in and out, 0 to 1.
#[must_use]
pub fn ease(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// What the page counter says, counting from 1.
#[must_use]
pub fn label(layout: Layout, view: usize, pages: usize) -> String {
    match layout.pages(view, pages) {
        [None, Some(0)] => "Front cover".into(),
        [_, None] => "Back cover".into(),
        [None, Some(p)] if p + 1 == pages => "Back cover".into(),
        [Some(a), Some(b)] => format!("Pages {} and {} of {pages}", a + 1, b + 1),
        [None, Some(p)] => format!("Page {} of {pages}", p + 1),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGES: usize = 28;

    #[test]
    fn a_spread_pairs_facing_pages() {
        let l = Layout::Spread;
        assert_eq!(l.views(PAGES), 15);
        assert_eq!(l.pages(0, PAGES), [None, Some(0)]);
        assert_eq!(l.pages(1, PAGES), [Some(1), Some(2)]);
        assert_eq!(l.pages(13, PAGES), [Some(25), Some(26)]);
        assert_eq!(l.pages(14, PAGES), [Some(27), None]);
    }

    #[test]
    fn every_page_is_in_the_view_that_claims_it() {
        for layout in [Layout::Single, Layout::Spread] {
            for page in 0..PAGES {
                let view = layout.view_of(page);
                assert!(view < layout.views(PAGES));
                assert!(layout.pages(view, PAGES).contains(&Some(page)));
            }
        }
    }

    #[test]
    fn a_turn_starts_and_ends_lying_still() {
        for layout in [Layout::Single, Layout::Spread] {
            for view in 0..layout.views(PAGES) - 1 {
                for (progress, at) in [(0.0, view), (1.0, view + 1)] {
                    let scene = layout.between(view, progress, PAGES);
                    let still = layout.still(at, PAGES);
                    assert!((scene.shift - still.shift).abs() < 1e-9);
                    // What faces the reader is exactly the still view.
                    for pose in &still.poses {
                        assert!(
                            scene
                                .poses
                                .iter()
                                .any(|p| p.page == pose.page && p.angle.abs() < 90.0),
                            "page {} at view {at}",
                            pose.page
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn a_drag_follows_the_finger_both_ways() {
        assert!((drag_progress(Direction::Forward, 0.0, 100.0)).abs() < 1e-9);
        assert!((drag_progress(Direction::Forward, -60.0, 100.0) - 0.5).abs() < 1e-9);
        assert!((drag_progress(Direction::Back, 60.0, 100.0) - 0.5).abs() < 1e-9);
        assert!((drag_progress(Direction::Back, 500.0, 100.0)).abs() < 1e-9);
        // Dragging the other way does nothing.
        assert!((drag_progress(Direction::Forward, 60.0, 100.0)).abs() < 1e-9);
    }

    #[test]
    fn letting_go_finishes_or_falls_back() {
        assert!(finishes(Direction::Forward, 0.5, 0.0));
        assert!(!finishes(Direction::Forward, 0.2, 0.0));
        assert!(finishes(Direction::Forward, 0.1, -1.0));
        assert!(!finishes(Direction::Forward, 0.6, 1.0));
        assert!(finishes(Direction::Back, 0.5, 0.0));
        assert!(!finishes(Direction::Back, 0.9, 0.0));
    }

    #[test]
    fn labels_name_covers_and_pages() {
        assert_eq!(label(Layout::Spread, 0, PAGES), "Front cover");
        assert_eq!(label(Layout::Spread, 1, PAGES), "Pages 2 and 3 of 28");
        assert_eq!(label(Layout::Spread, 14, PAGES), "Back cover");
        assert_eq!(label(Layout::Single, 5, PAGES), "Page 6 of 28");
        assert_eq!(label(Layout::Single, 27, PAGES), "Back cover");
    }
}
