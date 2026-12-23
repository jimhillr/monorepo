//! What a note, reply or state change must be before it is kept. Each
//! check answers the sentence the page shows when it fails.

use sparkhill_tracing::modes::declared;

use super::wire::{COURSE_WORDS, MAX_NAME, MAX_TEXT, PRACTICE_TAGS, Practice, TAGS};

/// A lettering version's key: `v` and up to four digits (`v2`).
pub fn version(key: &str) -> Result<(), &'static str> {
    let digits = key.strip_prefix('v').unwrap_or_default();
    if !digits.is_empty() && digits.len() <= 4 && digits.chars().all(|c| c.is_ascii_digit()) {
        Ok(())
    } else {
        Err("that isn't a lettering version")
    }
}

/// One letter, a to z or A to Z.
pub fn letter(letter: &str) -> Result<(), &'static str> {
    let mut chars = letter.chars();
    match (chars.next(), chars.next()) {
        (Some(c), None) if c.is_ascii_alphabetic() => Ok(()),
        _ => Err("feedback is about one letter, a to z or A to Z"),
    }
}

/// The tags, each one of [`TAGS`], each once, in [`TAGS`] order, joined
/// with `,` as they are stored.
pub fn tags(tags: &[String]) -> Result<String, &'static str> {
    known(&TAGS, tags).ok_or("a tag is shape, order, direction, start point or size")
}

/// A practice note's tags, each one of [`PRACTICE_TAGS`], as [`tags`]
/// stores a letter's.
pub fn practice_tags(tags: &[String]) -> Result<String, &'static str> {
    known(&PRACTICE_TAGS, tags).ok_or(
        "a practice note is about the check, feedback while drawing, hints, shapes, look or something else",
    )
}

/// `given`, each once, in `tags` order, joined with `,`; `None` when one
/// isn't in `tags`.
fn known(tags: &[&str], given: &[String]) -> Option<String> {
    given.iter().all(|g| tags.contains(&g.as_str())).then(|| {
        tags.iter()
            .filter(|t| given.iter().any(|g| g == *t))
            .copied()
            .collect::<Vec<_>>()
            .join(",")
    })
}

/// The setup beside a practice note: only modes and choices Blue Eel
/// declares, and on screen only one letter or one of the course's words,
/// so nothing an expert typed (a learner's name, say) can be kept.
pub fn practice(practice: &Practice) -> Result<(), &'static str> {
    let modes_known = practice.modes.iter().all(|(mode, choice)| {
        declared(mode).is_some_and(|m| m.choices.iter().any(|(key, _)| key == choice))
    });
    if !modes_known {
        return Err("that isn't a Practice lab choice");
    }
    match practice.on_screen.as_deref() {
        Some(shown) if letter(shown).is_err() && !COURSE_WORDS.contains(&shown) => {
            Err("a practice note names only a letter or one of the course's words")
        }
        _ => Ok(()),
    }
}

/// The note or reply, trimmed: not empty and at most [`MAX_TEXT`]
/// characters.
pub fn text(text: &str) -> Result<String, &'static str> {
    let text = text.trim();
    if text.is_empty() {
        Err("write something first")
    } else if text.chars().count() > MAX_TEXT {
        Err("keep it under 2,000 characters")
    } else {
        Ok(text.to_owned())
    }
}

/// The name the author's notes show: trimmed, one line, at most
/// [`MAX_NAME`] characters, or "An expert" when there is none.
#[must_use]
pub fn name(name: &str) -> String {
    let one_line: String = name
        .chars()
        .filter(|c| !c.is_control())
        .take(MAX_NAME)
        .collect();
    let trimmed = one_line.trim();
    if trimmed.is_empty() {
        "An expert".to_owned()
    } else {
        trimmed.to_owned()
    }
}

/// A short ID for a new row from what makes it unique (FNV-1a, 64 bits).
/// Not a secret: it only names the row. The same note sent twice in one
/// second gets the same ID, and the database refuses the second.
#[must_use]
pub fn id(parts: &[&str]) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for part in parts {
        for byte in part.bytes().chain([0]) {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x0100_0000_01b3);
        }
    }
    format!("{hash:016x}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_are_v_and_digits() {
        for good in ["v0", "v2", "v10"] {
            assert!(version(good).is_ok(), "{good}");
        }
        for bad in ["", "v", "2", "v2 ", "V2", "v-1", "v12345", "ideal"] {
            assert!(version(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn a_letter_is_one_ascii_letter() {
        assert!(letter("a").is_ok() && letter("Z").is_ok());
        for bad in ["", "ab", "1", "é", " "] {
            assert!(letter(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn tags_are_known_once_and_in_order() {
        let given = ["size", "shape", "size"].map(String::from);
        assert_eq!(tags(&given), Ok("shape,size".to_owned()));
        assert_eq!(tags(&[]), Ok(String::new()));
        assert!(tags(&["color".to_owned()]).is_err());
    }

    #[test]
    fn a_practice_note_has_its_own_tags() {
        let given = ["look", "check"].map(String::from);
        assert_eq!(practice_tags(&given), Ok("check,look".to_owned()));
        assert!(practice_tags(&["order".to_owned()]).is_err());
        assert!(tags(&["hints".to_owned()]).is_err());
    }

    #[test]
    fn text_is_trimmed_and_bounded() {
        assert_eq!(
            text("  the tail is short \n"),
            Ok("the tail is short".into())
        );
        assert!(text(" \n ").is_err());
        assert!(text(&"x".repeat(MAX_TEXT)).is_ok());
        assert!(text(&"x".repeat(MAX_TEXT + 1)).is_err());
    }

    #[test]
    fn names_are_one_short_line() {
        assert_eq!(name(" Ana "), "Ana");
        assert_eq!(name("Ana\nJim"), "AnaJim");
        assert_eq!(name(""), "An expert");
        assert_eq!(name(&"n".repeat(99)).chars().count(), MAX_NAME);
    }

    #[test]
    fn ids_differ_by_any_part() {
        assert_eq!(id(&["a", "b"]), id(&["a", "b"]));
        assert_ne!(id(&["a", "b"]), id(&["ab", ""]));
        assert_eq!(id(&["x"]).len(), 16);
    }
}
