//! What a note, reply or state change must be before it is kept. Each
//! check answers the sentence the page shows when it fails.

use super::wire::{MAX_NAME, MAX_TEXT, TAGS};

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
    if let Some(_unknown) = tags.iter().find(|t| !TAGS.contains(&t.as_str())) {
        return Err("a tag is shape, order, direction, start point or size");
    }
    Ok(TAGS
        .iter()
        .filter(|t| tags.iter().any(|given| given == *t))
        .copied()
        .collect::<Vec<_>>()
        .join(","))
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
