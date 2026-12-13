//! What each layer of the screen shows, as triangles in world units, from
//! the practice state and the stage. Plain functions, so the tests check
//! what is drawn without a window.

use crate::corridor::REACH;
use crate::ink::{Triangles, bar, dashes, dot, ribbon, rounded_rect};
use crate::practice::{Phase, Practice, View};
use crate::stage::{BASE_LINE, BEARD_LINE, CAP_LINE, MEAN_LINE, Stage};
use bevy::math::Vec2;

/// The layers of the screen, back to front.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, bevy::ecs::component::Component)]
pub enum Layer {
    /// The four guide lines.
    Guides,
    /// The lit stretches of the corridor.
    Lit,
    /// The demonstration.
    Demonstration,
    /// The learner's ink.
    Ink,
    /// Where each stroke starts.
    StartDots,
    /// Where each stroke ends.
    EndDots,
    /// The demonstration's pen tip, while it draws.
    Pen,
    /// The button under the stage.
    Button,
    /// The icon on the button.
    ButtonIcon,
}

impl Layer {
    /// Every layer, back to front.
    pub const ALL: [Layer; 9] = [
        Layer::Guides,
        Layer::Lit,
        Layer::Demonstration,
        Layer::Ink,
        Layer::StartDots,
        Layer::EndDots,
        Layer::Pen,
        Layer::Button,
        Layer::ButtonIcon,
    ];

    /// How far forward the layer is drawn.
    #[must_use]
    pub fn z(self) -> f32 {
        crate::num::f32_of(Layer::ALL.iter().position(|l| *l == self).unwrap_or(0))
    }
}

/// The widths of the learner's ink and of the demonstration, in line
/// units, as the canvas draws them (15 and 8 pixels on a 200-pixel line).
const INK: f32 = 7.5;
const DEMONSTRATION: f32 = 4.0;
/// The guide lines' widths, in logical pixels.
const GUIDE: f32 = 3.0;
const BEARD: f32 = 1.5;

/// The triangles `layer` shows for `practice` on `stage`.
#[must_use]
pub fn layer(layer: Layer, practice: &Practice, stage: &Stage) -> Triangles {
    let watching = practice.phase == Phase::Watching;
    let demonstrating = practice.view == View::Demonstration;
    let dots = match practice.view {
        View::Demonstration => !watching,
        View::Marks => true,
        View::Blank => false,
    };
    match layer {
        Layer::Guides => guides(stage),
        // Freeform keeps the letter hidden, so nothing lights up.
        Layer::Lit if practice.view != View::Blank => ribbons(
            stage,
            &practice.corridor.lit_runs(),
            2.0 * REACH * stage.scale,
            1.0,
        ),
        Layer::Demonstration if demonstrating => {
            let shown = if watching {
                practice.pen.drawn(&practice.demonstration).0
            } else {
                practice.demonstration.clone()
            };
            ribbons(stage, &shown, DEMONSTRATION * stage.scale, 0.6)
        }
        Layer::Ink => ribbons(stage, &practice.ink, INK * stage.scale, 0.45),
        Layer::StartDots | Layer::EndDots if dots => {
            ends(stage, practice, layer == Layer::StartDots)
        }
        Layer::Pen if watching && demonstrating => {
            match practice.pen.drawn(&practice.demonstration) {
                (_, Some(tip)) => dot(stage.to_world(tip), INK * stage.scale),
                _ => Triangles::default(),
            }
        }
        // Inside the web page its own buttons stand in for this one.
        Layer::Button if stage.bar > 0.0 => {
            let (middle, size) = stage.button();
            rounded_rect(middle, size, 8.0)
        }
        Layer::ButtonIcon if stage.bar > 0.0 => button_icon(stage, practice.phase),
        _ => Triangles::default(),
    }
}

/// The cap, mean (dashed), base and beard lines across the window.
fn guides(stage: &Stage) -> Triangles {
    let (left, right) = stage.line_ends();
    let line = |y: f32| {
        (
            stage.to_world(Vec2::new(left, y)),
            stage.to_world(Vec2::new(right, y)),
        )
    };
    let mut out = Triangles::default();
    let (a, b) = line(CAP_LINE);
    out.extend(bar(a, b, GUIDE));
    let (a, b) = line(MEAN_LINE);
    out.extend(dashes(a, b, GUIDE, 12.0, 8.0));
    let (a, b) = line(BASE_LINE);
    out.extend(bar(a, b, GUIDE));
    let (a, b) = line(BEARD_LINE);
    out.extend(bar(a, b, BEARD));
    out
}

/// Strokes in line units drawn as pen lines `width` pixels wide.
fn ribbons(stage: &Stage, strokes: &[Vec<Vec2>], width: f32, end: f32) -> Triangles {
    let mut out = Triangles::default();
    for stroke in strokes {
        let points: Vec<Vec2> = stroke.iter().map(|p| stage.to_world(*p)).collect();
        out.extend(ribbon(&points, width, end));
    }
    out
}

/// A dot where each demonstration stroke starts (or ends).
fn ends(stage: &Stage, practice: &Practice, starts: bool) -> Triangles {
    let mut out = Triangles::default();
    for stroke in &practice.demonstration {
        let at = if starts {
            stroke.first()
        } else {
            stroke.last()
        };
        if let Some(p) = at {
            out.extend(dot(stage.to_world(*p), 1.2 * INK * stage.scale));
        }
    }
    out
}

/// The phase's icon, centred on the button.
fn button_icon(stage: &Stage, phase: Phase) -> Triangles {
    let (middle, _) = stage.button();
    let mut out = Triangles::default();
    for stroke in icon(phase) {
        let points: Vec<Vec2> = stroke
            .iter()
            .map(|(x, y)| middle + Vec2::new(x - 12.0, 12.0 - y) * ICON_SCALE)
            .collect();
        if let Some(first) = points.first() {
            out.extend(dot(*first, 1.125 * ICON_SCALE));
        }
        for pair in points.windows(2) {
            out.extend(bar(pair[0], pair[1], 2.25 * ICON_SCALE));
            out.extend(dot(pair[1], 1.125 * ICON_SCALE));
        }
    }
    out
}

/// Logical pixels per icon grid unit: a 24-unit icon drawn 32 pixels tall.
const ICON_SCALE: f32 = 32.0 / 24.0;

/// The button's icon for each phase, as polylines on the jimhillr icon
/// grid (`design_system/icons/src/glyphs/`): Check to say Done, Chevron
/// right to skip the demonstration, Arrow right after a pass and Arrow
/// left to try again after a miss.
#[must_use]
pub fn icon(phase: Phase) -> Vec<Vec<(f32, f32)>> {
    match phase {
        // CHECK: M4.5 12.5L9.5 17.5L19.5 7
        Phase::Drawing => vec![vec![(4.5, 12.5), (9.5, 17.5), (19.5, 7.0)]],
        // CHEVRON_RIGHT: M9.5 5.5L16 12L9.5 18.5
        Phase::Watching => vec![vec![(9.5, 5.5), (16.0, 12.0), (9.5, 18.5)]],
        // ARROW_RIGHT: M4.5 12H19M13.5 6L19.5 12L13.5 18
        Phase::Passed => vec![
            vec![(4.5, 12.0), (19.0, 12.0)],
            vec![(13.5, 6.0), (19.5, 12.0), (13.5, 18.0)],
        ],
        // ARROW_LEFT: M19.5 12H5M10.5 6L4.5 12L10.5 18
        Phase::Missed => vec![
            vec![(19.5, 12.0), (5.0, 12.0)],
            vec![(10.5, 6.0), (4.5, 12.0), (10.5, 18.0)],
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sparkhill_tracing::letters::Letters;

    fn practice(word: &str) -> Practice {
        Practice::new(Letters::default(), word).unwrap_or_else(|| panic!("{word}"))
    }

    fn stage(p: &Practice) -> Stage {
        Stage::fit(
            crate::lesson::width(&p.demonstration),
            Vec2::new(390.0, 844.0),
            crate::stage::BAR,
        )
    }

    fn drawn(l: Layer, p: &Practice) -> usize {
        layer(l, p, &stage(p)).count()
    }

    #[test]
    fn while_watching_the_pen_draws_and_the_dots_wait() {
        let mut p = practice("b");
        assert_eq!(
            drawn(Layer::Demonstration, &p),
            0,
            "nothing drawn at the start"
        );
        p.tick(0.3);
        assert!(drawn(Layer::Demonstration, &p) > 0);
        assert!(drawn(Layer::Pen, &p) > 0);
        assert_eq!(drawn(Layer::StartDots, &p), 0);
        assert_eq!(drawn(Layer::Ink, &p), 0);
    }

    #[test]
    fn once_drawn_the_dots_show_where_each_stroke_starts_and_ends() {
        let mut p = practice("i");
        p.skip();
        assert_eq!(drawn(Layer::Pen, &p), 0);
        // i has two strokes: two start dots and two end dots.
        let one = crate::ink::dot(Vec2::ZERO, 1.0).count();
        assert_eq!(drawn(Layer::StartDots, &p), 2 * one);
        assert_eq!(drawn(Layer::EndDots, &p), 2 * one);
    }

    #[test]
    fn ink_and_the_lit_corridor_follow_the_pen() {
        let mut p = practice("o");
        p.skip();
        assert_eq!(drawn(Layer::Lit, &p), 0);
        let first = p.demonstration[0].clone();
        p.press(first[0]);
        for q in &first[1..first.len() / 2] {
            p.drag(*q);
        }
        assert!(drawn(Layer::Ink, &p) > 0);
        assert!(drawn(Layer::Lit, &p) > 0);
    }

    #[test]
    fn every_layer_is_well_formed_and_the_guides_and_button_always_show() {
        let mut p = practice("have");
        for _ in 0..3 {
            for l in Layer::ALL {
                let t = layer(l, &p, &stage(&p));
                assert_eq!(t.indices.len() % 3, 0);
                assert!(
                    t.indices.iter().all(|&i| (i as usize) < t.positions.len()),
                    "{l:?}"
                );
            }
            assert!(drawn(Layer::Guides, &p) > 0);
            assert!(drawn(Layer::Button, &p) > 0);
            assert!(drawn(Layer::ButtonIcon, &p) > 0);
            p.press_button();
        }
    }

    #[test]
    fn each_view_shows_only_its_own_layers() {
        let mut p = practice("i");
        p.skip();
        p.show_marks();
        assert_eq!(drawn(Layer::Demonstration, &p), 0);
        assert!(drawn(Layer::StartDots, &p) > 0);
        p.clear();
        assert_eq!(drawn(Layer::StartDots, &p), 0);
        let stem = p.demonstration[0].clone();
        p.press(stem[0]);
        p.drag(stem[1]);
        assert!(drawn(Layer::Ink, &p) > 0);
        assert_eq!(drawn(Layer::Lit, &p), 0, "freeform keeps the letter hidden");
    }

    #[test]
    fn inside_the_web_page_the_screen_draws_no_button() {
        let p = practice("b");
        let stage = Stage::fit(100.0, Vec2::new(390.0, 844.0), 0.0);
        assert_eq!(layer(Layer::Button, &p, &stage).count(), 0);
        assert_eq!(layer(Layer::ButtonIcon, &p, &stage).count(), 0);
        assert!(layer(Layer::Guides, &p, &stage).count() > 0);
    }

    #[test]
    fn the_layers_are_drawn_back_to_front() {
        assert!(Layer::Guides.z() < Layer::Lit.z());
        assert!(Layer::Lit.z() < Layer::Ink.z());
        assert!(Layer::Button.z() < Layer::ButtonIcon.z());
    }

    #[test]
    fn each_phase_has_its_own_icon_on_the_grid() {
        let icons: Vec<_> = [
            Phase::Watching,
            Phase::Drawing,
            Phase::Passed,
            Phase::Missed,
        ]
        .into_iter()
        .map(icon)
        .collect();
        for (i, a) in icons.iter().enumerate() {
            assert!(
                a.iter()
                    .flatten()
                    .all(|(x, y)| (2.0..=22.0).contains(x) && (2.0..=22.0).contains(y))
            );
            for b in &icons[i + 1..] {
                assert_ne!(a, b);
            }
        }
    }
}
