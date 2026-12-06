//! What the practice screen says after a miss, in a learner's words: one
//! short line for the reason that matters most, in place of "Try again!"
//! (phase 9 of the tracing accuracy plan, SPRK-012).
//!
//! The words are proposals for the domain experts to review
//! (`issues/letter-shapes-expert-review.md` covers the shapes; the words go
//! to the same experts). Until they agree, only the `curves` and `compare`
//! choices of the `tracing-check` mode show them.

use super::Reason;

/// What a miss with no more useful reason says.
pub const TRY_AGAIN: &str = "Try again!";

/// The line for the most useful of `reasons`: a missing or extra stroke
/// first, then order, direction, where a stroke starts, shape, size and
/// place on the lines.
pub fn hint(reasons: &[Reason]) -> &'static str {
    reasons
        .iter()
        .min_by_key(|r| rank(**r))
        .map_or(TRY_AGAIN, |r| words(*r))
}

fn rank(reason: Reason) -> u8 {
    match reason {
        Reason::StrokeCount { .. } => 0,
        Reason::Order { .. } => 1,
        Reason::Direction { .. } => 2,
        Reason::StrokeEnds => 3,
        Reason::Shape { .. } => 4,
        Reason::Size => 5,
        Reason::OffTheLines => 6,
        Reason::TooLittleInk | Reason::Unreadable => 7,
    }
}

fn words(reason: Reason) -> &'static str {
    match reason {
        Reason::StrokeCount { drawn, want } if drawn < want => "Draw every line of the letter!",
        Reason::StrokeCount { .. } => "Fewer lines this time!",
        Reason::Order { .. } => "Draw the lines in order!",
        Reason::Direction { .. } => "Start at the other end!",
        Reason::StrokeEnds => "Start where the letter starts!",
        Reason::Shape { .. } => "Stay on the letter!",
        Reason::Size => "Make it fill the lines!",
        Reason::OffTheLines => "Sit it on the lines!",
        Reason::TooLittleInk | Reason::Unreadable => TRY_AGAIN,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_miss_says_what_to_change_most() {
        assert_eq!(
            hint(&[Reason::Size, Reason::Direction { stroke: 1 }]),
            "Start at the other end!"
        );
        assert_eq!(
            hint(&[
                Reason::Shape { stroke: Some(2) },
                Reason::StrokeCount { drawn: 1, want: 2 }
            ]),
            "Draw every line of the letter!"
        );
        assert_eq!(
            hint(&[Reason::StrokeCount { drawn: 3, want: 2 }]),
            "Fewer lines this time!"
        );
    }

    #[test]
    fn nothing_useful_to_say_is_still_try_again() {
        assert_eq!(hint(&[]), TRY_AGAIN);
        assert_eq!(hint(&[Reason::TooLittleInk]), TRY_AGAIN);
        assert_eq!(hint(&[Reason::Unreadable]), TRY_AGAIN);
    }

    #[test]
    fn every_line_is_short_enough_for_a_young_reader() {
        let all = [
            Reason::StrokeCount { drawn: 1, want: 2 },
            Reason::StrokeCount { drawn: 3, want: 2 },
            Reason::Order { stroke: 1 },
            Reason::Direction { stroke: 1 },
            Reason::StrokeEnds,
            Reason::Shape { stroke: None },
            Reason::Size,
            Reason::OffTheLines,
        ];
        for r in all {
            let line = hint(&[r]);
            assert!(line.split_whitespace().count() <= 6, "{line}");
            assert_ne!(line, TRY_AGAIN, "{r:?}");
        }
    }
}
