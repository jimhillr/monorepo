use super::{Occasion, PIECES, seasonal_html};

const CSS: &str = include_str!("../../css/seasons.css");

/// The longest a page may move by itself with no way to stop it
/// (WCAG 2.2.2), in milliseconds.
const LONGEST: u32 = 5000;

#[test]
fn special_days_win_over_their_season() {
    for (month, day, occasion) in [
        (12, 1, Occasion::Winter),
        (12, 30, Occasion::Winter),
        (12, 31, Occasion::NewYear),
        (1, 1, Occasion::NewYear),
        (1, 2, Occasion::Winter),
        (2, 13, Occasion::Winter),
        (2, 14, Occasion::ValentinesDay),
        (2, 29, Occasion::Winter),
        (3, 1, Occasion::Spring),
        (5, 31, Occasion::Spring),
        (6, 1, Occasion::Summer),
        (7, 4, Occasion::IndependenceDay),
        (8, 31, Occasion::Summer),
        (9, 1, Occasion::Autumn),
        (10, 31, Occasion::Halloween),
        (11, 30, Occasion::Autumn),
    ] {
        assert_eq!(Occasion::on(month, day), occasion, "{month}/{day}");
    }
}

#[test]
fn every_occasion_has_its_own_name_and_shape() {
    for (i, a) in Occasion::ALL.iter().enumerate() {
        for b in &Occasion::ALL[i + 1..] {
            assert_ne!(a.as_str(), b.as_str());
            assert_ne!(a.shape(), b.shape(), "{a:?} {b:?}");
        }
    }
}

#[test]
fn the_layer_is_hidden_from_screen_readers_and_has_no_inline_style() {
    let html = seasonal_html(Occasion::Winter);
    assert!(html.contains("aria-hidden=\"true\""));
    assert!(html.contains("class=\"ds-seasonal ds-seasonal-winter\""));
    assert_eq!(html.matches("<svg").count(), PIECES);
    assert!(!html.contains("style="), "blocked by a strict CSP");
}

/// `--<name>: <n>ms` in the rule that places piece `nth`.
fn milliseconds(nth: usize, name: &str) -> u32 {
    CSS.split_once(&format!(":nth-child({nth}) {{"))
        .and_then(|(_, rest)| rest.split_once('}'))
        .and_then(|(rule, _)| rule.split_once(&format!("--{name}: ")))
        .and_then(|(_, rest)| rest.split_once("ms"))
        .and_then(|(n, _)| n.parse().ok())
        .unwrap_or_else(|| panic!("piece {nth} has no --{name}"))
}

#[test]
fn everything_is_still_within_five_seconds() {
    for nth in 1..=PIECES {
        let ends = milliseconds(nth, "wait") + milliseconds(nth, "fall");
        assert!(ends < LONGEST, "piece {nth} moves for {ends} ms");
    }
    assert!(!CSS.contains(&format!(":nth-child({})", PIECES + 1)));
    assert!(!CSS.contains("infinite"));
}
