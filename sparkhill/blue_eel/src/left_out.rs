//! What a typed Sequence has that won't be practiced, said under its field on
//! Start a session and Practice settings (`components/sequence_note.rs`):
//! `settings::sequence_for_level` leaves out what Blue Eel has no letter
//! shapes for, and what belongs to another level than the one picked.

use crate::pages::start_session::Level;
use crate::settings::{entries, level_of, sequence_for_level};
use crate::state::known_expressions;

/// The entries of `sequence` that won't be practiced on `level`, or on any
/// level when it is `None`, in words; "" when nothing is left out.
#[must_use]
pub fn left_out(sequence: &str, level: Option<Level>) -> String {
    let known = known_expressions(entries(sequence));
    let mut unknown: Vec<&str> = Vec::new();
    for entry in entries(sequence) {
        if !unknown.contains(&entry) && !known.iter().any(|k| k == entry) {
            unknown.push(entry);
        }
    }
    let mut says = Vec::new();
    if !unknown.is_empty() {
        says.push(format!(
            "Left out: {}. Blue Eel has the letters a to z, their capitals, and words made of them.",
            unknown.join(", ")
        ));
    }
    if let Some(level) = level {
        let elsewhere: Vec<String> = known
            .iter()
            .filter(|expr| level_of(expr) != level.key())
            .map(|expr| format!("{expr} (a {})", level_of(expr)))
            .collect();
        if !elsewhere.is_empty() {
            says.push(format!(
                "Not practiced in {}: {}.",
                level.name(),
                elsewhere.join(", ")
            ));
        }
    }
    says.join(" ")
}

/// Why `sequence` can't be practiced on `level` (or on any level): something
/// was typed and all of it is left out. The practice would be the whole
/// course instead, which nobody asked for.
#[must_use]
pub fn refusal(sequence: &str, level: Option<Level>) -> Option<String> {
    let practiced = |level: Level| sequence_for_level(sequence, level.key()).is_some();
    entries(sequence).next()?;
    match level {
        Some(level) if !practiced(level) => Some(format!(
            "Nothing in this sequence can be practiced in {}. Change it or what to practice, or leave it empty for the whole course.",
            level.name()
        )),
        None if !Level::ALL.into_iter().any(practiced) => Some(
            "Nothing in this sequence can be practiced. Change it, or leave it empty for the whole course."
                .to_owned(),
        ),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_has_no_letter_shapes_is_named_once() {
        assert_eq!(
            left_out("b, 3, é, 3 c", None),
            "Left out: 3, é. Blue Eel has the letters a to z, their capitals, and words made of them."
        );
        assert!(left_out("b, h3llo", Some(Level::Letters)).starts_with("Left out: h3llo."));
    }

    #[test]
    fn what_belongs_to_another_level_is_named_with_its_own() {
        assert_eq!(
            left_out("b, Hello, B", Some(Level::Letters)),
            "Not practiced in Letters: Hello (a word), B (a capital)."
        );
        assert_eq!(
            left_out("b, hi", Some(Level::Words)),
            "Not practiced in Words: b (a letter)."
        );
        // Practice settings are for every level.
        assert_eq!(left_out("b, Hello, B", None), "");
    }

    #[test]
    fn nothing_is_said_of_a_sequence_practiced_whole() {
        for sequence in ["", " , ", "b, d d"] {
            assert_eq!(left_out(sequence, Some(Level::Letters)), "", "{sequence:?}");
            assert_eq!(refusal(sequence, Some(Level::Letters)), None);
            assert_eq!(refusal(sequence, None), None);
        }
    }

    #[test]
    fn a_sequence_with_nothing_to_practice_is_refused() {
        for level in Level::ALL {
            assert!(refusal("3, é", Some(level)).is_some_and(|why| why.contains(level.name())));
        }
        assert!(refusal("3, é", None).is_some());
        // One entry the level has is enough.
        assert_eq!(refusal("3, é, b", Some(Level::Letters)), None);
        assert!(refusal("3, é, b", Some(Level::Words)).is_some());
        assert_eq!(refusal("hi", None), None);
    }
}
