//! How the tracing checks agree with a labelled tracing: the one judgement
//! behind the counts Blue Eel's API Worker gives the experts for the
//! tracings they uploaded (`../../blue_eel_manage_worker/src/scorecard.rs`).
//! It judges as the experts' `compare` panel did when the tracing was saved:
//! `points`, and `curves` by the letters the tracing names.

use crate::labelled::LabelledTracing;
use crate::letters::Letters;
use crate::tracing_check::{Curves, Path, Points, TracingCheck};

/// The version of the checks: the hash of the files that decide a verdict
/// (`SOURCES` in this file's tests; raise it by hand if [`passed`] itself
/// changes what it asks). A kept result with another version is scored again,
/// so any change to a check reaches every tracing. A test fails, naming the
/// new value, when it is out of date.
pub const CHECKS: &str = "94bfe317d40265c0";

/// Whether each check passes a tracing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Passed {
    pub points: bool,
    pub curves: bool,
}

/// What each check says of `tracing`, traced over `letters`. A recording
/// that doesn't read passes neither.
#[must_use]
pub fn passed(tracing: &LabelledTracing, letters: Letters) -> Passed {
    serde_json::from_value::<Path>(tracing.recording.clone()).map_or_else(
        |_| Passed::default(),
        |recording| Passed {
            points: Points.verdict(&tracing.expression, &recording).passed(),
            curves: Curves(letters)
                .verdict(&tracing.expression, &recording)
                .passed(),
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::labelled::{Label, Wrong};
    use crate::letters::LetterSet;
    use crate::tracing_scorecard::cases;

    /// Every file that decides a verdict. The letter files themselves never
    /// change (`letters/versions.rs`); a new version is a new set.
    const SOURCES: [&str; 12] = [
        include_str!("../build.rs"),
        include_str!("letters/aligned.rs"),
        include_str!("letters/files.rs"),
        include_str!("letters/mod.rs"),
        include_str!("letters/svg.rs"),
        include_str!("patterns.json"),
        include_str!("patterns.rs"),
        include_str!("tracing_check/curves.rs"),
        include_str!("tracing_check/geometry.rs"),
        include_str!("tracing_check/mod.rs"),
        include_str!("tracing_check/paths.rs"),
        include_str!("tracing_check/points.rs"),
    ];

    /// FNV-1a, 64 bits, as `letters/versions.rs`: it only has to notice a
    /// change.
    fn hash() -> String {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        for byte in SOURCES.iter().flat_map(|s| s.bytes().chain([0])) {
            h ^= u64::from(byte);
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
        format!("{h:016x}")
    }

    #[test]
    fn the_checks_version_is_current() {
        assert_eq!(
            CHECKS,
            hash(),
            "a check changed: set CHECKS in src/agreement.rs to the value on \
             the right, and in ../blue_eel_manage_worker/perf/seed.sql, so the \
             uploaded tracings are scored again"
        );
    }

    /// `drawn` as an expert's saved tracing of `letter`.
    fn saved(letter: &str, drawn: &cases::Strokes, label: Label) -> LabelledTracing {
        let path: Vec<serde_json::Value> = cases::recording(drawn)
            .path
            .iter()
            .map(|p| match &p.kind {
                Some(kind) => serde_json::json!({"x": p.x, "y": p.y, "type": kind}),
                None => serde_json::json!({"x": p.x, "y": p.y}),
            })
            .collect();
        let json = serde_json::json!({
            "boundary": {"capLine": 0, "baseLine": 100},
            "path": path,
        });
        LabelledTracing::new(letter, "Tracing", label, &json.to_string())
            .unwrap_or_else(|| panic!("parses"))
    }

    #[test]
    fn each_check_judges_as_the_compare_panel_does() {
        let o = cases::strokes("o");
        let letters = Letters::of(LetterSet::Traced);
        let both = Passed {
            points: true,
            curves: true,
        };
        assert_eq!(passed(&saved("o", &o, Label::Right), letters), both);
        // Today's check misses an o drawn backwards; curves catches it.
        let backwards = saved("o", &cases::backwards(&o), Label::Wrong(Wrong::Direction));
        let only_points = Passed {
            points: true,
            curves: false,
        };
        assert_eq!(passed(&backwards, letters), only_points);
    }

    #[test]
    fn a_recording_that_does_not_read_passes_neither() {
        let mut tracing = saved("o", &cases::strokes("o"), Label::Right);
        tracing.recording = serde_json::json!({});
        assert_eq!(passed(&tracing, LetterSet::Ideal.into()), Passed::default());
    }
}
