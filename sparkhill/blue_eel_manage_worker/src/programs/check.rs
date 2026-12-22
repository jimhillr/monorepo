//! What a program's name, letters and words, and technique must be
//! before the Worker keeps them. Each check answers the sentence Blue Eel
//! shows when it fails.

use super::wire::MAX_PRACTICE;

/// The techniques a program may name, as Blue Eel's `technique.rs` does.
pub const TECHNIQUES: [&str; 3] = ["Tracing", "Pattern", "Freeform"];

/// The longest letter or word kept.
const MAX_WORD: usize = 12;

/// A program's name as typed, trimmed: 1 to 40 letters, digits, spaces,
/// hyphens, apostrophes or full stops.
///
/// # Errors
///
/// The sentence Blue Eel shows.
pub fn name(typed: &str) -> Result<String, &'static str> {
    let name = typed.trim();
    let count = name.chars().count();
    if (1..=40).contains(&count)
        && name
            .chars()
            .all(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '\'' | '.'))
    {
        Ok(name.to_owned())
    } else {
        Err("a program's name is 1 to 40 letters, digits or spaces, such as \"Week 3 letters\"")
    }
}

/// The letters and words as typed: trimmed, in order, each once, every
/// one Blue Eel has a pattern for, 1 to [`MAX_PRACTICE`] of them.
///
/// # Errors
///
/// The sentence Blue Eel shows.
pub fn practice(typed: &[String]) -> Result<Vec<String>, &'static str> {
    let mut kept: Vec<String> = Vec::new();
    for word in typed {
        let word = word.trim();
        if word.is_empty() {
            continue;
        }
        let known = word.chars().count() <= MAX_WORD
            && word.chars().all(|c| c.is_ascii_alphabetic())
            && sparkhill_tracing::patterns::patterns(word).is_some();
        if !known {
            return Err("use letters a to z and A to Z, and words Blue Eel can draw");
        }
        if !kept.iter().any(|k| k == word) {
            kept.push(word.to_owned());
        }
    }
    if kept.is_empty() {
        return Err("pick at least one letter or word");
    }
    if kept.len() > MAX_PRACTICE {
        return Err("a program holds up to 30 letters and words");
    }
    Ok(kept)
}

/// A technique as sent: one of [`TECHNIQUES`], or empty for the
/// learner's own.
///
/// # Errors
///
/// The sentence Blue Eel shows.
pub fn technique(sent: &str) -> Result<&'static str, &'static str> {
    if sent.is_empty() {
        return Ok("");
    }
    TECHNIQUES
        .iter()
        .find(|&&t| t == sent)
        .copied()
        .ok_or("pick Tracing, Pattern or Freeform, or leave it to the learner")
}

/// How the letters and words are kept: comma separated.
#[must_use]
pub fn kept(practice: &[String]) -> String {
    practice.join(",")
}

/// The letters and words as [`kept`] wrote them.
#[must_use]
pub fn read(kept: &str) -> Vec<String> {
    kept.split(',')
        .filter(|w| !w.is_empty())
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(list: &[&str]) -> Vec<String> {
        list.iter().map(|w| (*w).to_owned()).collect()
    }

    #[test]
    fn a_name_is_short_and_plain() {
        assert_eq!(name("  Week 3 letters ").unwrap(), "Week 3 letters");
        assert!(name("").is_err());
        assert!(name(&"a".repeat(41)).is_err());
        assert!(name("<script>").is_err());
    }

    #[test]
    fn practice_keeps_known_letters_and_words_in_order_once() {
        assert_eq!(
            practice(&words(&["b", " a ", "", "b", "cat"])).unwrap(),
            words(&["b", "a", "cat"])
        );
        assert!(practice(&words(&["", " "])).is_err());
        assert!(practice(&words(&["é"])).is_err());
        assert!(practice(&words(&["a,b"])).is_err());
        let many: Vec<String> = ('a'..='z')
            .chain('A'..='E')
            .map(|c| c.to_string())
            .collect();
        assert!(practice(&many).is_err());
        assert_eq!(read(&kept(&words(&["a", "cat"]))), words(&["a", "cat"]));
    }

    #[test]
    fn a_technique_is_one_blue_eel_knows_or_none() {
        assert_eq!(technique("").unwrap(), "");
        assert_eq!(technique("Freeform").unwrap(), "Freeform");
        assert!(technique("freeform").is_err());
    }
}
