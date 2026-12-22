//! Scrubbing free text a person wrote, so an email address or a phone
//! number typed into a note is never stored (FDBK-003). Moved here from
//! `telemetry/src/event.rs`, which now uses it, so every product's Worker
//! scrubs the same way.

/// What an email address becomes.
pub const EMAIL: &str = "[email]";

/// What a phone number becomes.
pub const NUMBER: &str = "[number]";

/// The fewest digits in a run of phone characters that make it a phone
/// number. Scores like "24-17" stay.
const PHONE_DIGITS: usize = 7;

/// Free text with anything that looks like an email address or a phone
/// number replaced, control characters dropped, runs of white space made
/// one space, and cut to `max` characters.
#[must_use]
pub fn clean(value: &str, max: usize) -> String {
    let words: Vec<&str> = value.split_whitespace().collect();
    let mut out: Vec<String> = Vec::new();
    let mut i = 0;
    while i < words.len() {
        // A run of words made only of phone characters, such as
        // "(312) 555-1234" or "+1 312 555 1234".
        let mut end = i;
        let mut digits = 0;
        while end < words.len() && is_phone_part(words[end]) {
            digits += words[end].bytes().filter(u8::is_ascii_digit).count();
            end += 1;
        }
        if digits >= PHONE_DIGITS {
            out.push(NUMBER.to_string());
            i = end;
            continue;
        }
        let word = words[i];
        if looks_like_email(word) {
            out.push(EMAIL.to_string());
        } else {
            let kept: String = word.chars().filter(|c| !c.is_control()).collect();
            if !kept.is_empty() {
                out.push(kept);
            }
        }
        i += 1;
    }
    out.join(" ").chars().take(max).collect()
}

fn is_phone_part(word: &str) -> bool {
    word.bytes()
        .all(|byte| byte.is_ascii_digit() || matches!(byte, b'(' | b')' | b'+' | b'-' | b'.'))
        && word.bytes().any(|byte| byte.is_ascii_digit())
}

fn looks_like_email(word: &str) -> bool {
    match word.split_once('@') {
        Some((user, domain)) => !user.is_empty() && domain.contains('.'),
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emails_become_a_marker() {
        assert_eq!(
            clean("mail me at fan@example.com", 200),
            "mail me at [email]"
        );
        assert_eq!(clean("(me@x.org)", 200), "[email]");
        // An @ alone, or a handle without a domain, is not an email.
        assert_eq!(clean("@ the game, @bears", 200), "@ the game, @bears");
    }

    #[test]
    fn phone_numbers_become_a_marker() {
        assert_eq!(clean("(312) 555 1234 is me", 200), "[number] is me");
        assert_eq!(clean("+1 312-555-1234", 200), "[number]");
        assert_eq!(clean("call 312.555.1234 now", 200), "call [number] now");
    }

    #[test]
    fn short_numbers_such_as_scores_stay() {
        assert_eq!(clean("lost 24-17 in week 12", 200), "lost 24-17 in week 12");
        assert_eq!(clean("1 2 3 4 5 6", 200), "1 2 3 4 5 6");
    }

    #[test]
    fn control_characters_and_extra_space_go() {
        assert_eq!(clean("a\u{7}b  c", 200), "ab c");
        assert_eq!(clean("a \u{7} b\n\tc", 200), "a b c");
        assert_eq!(clean("\u{0}", 200), "");
    }

    #[test]
    fn text_is_cut_by_characters_not_bytes() {
        assert_eq!(clean(&"é".repeat(300), 200).chars().count(), 200);
        assert_eq!(clean("abcdef", 3), "abc");
    }
}
