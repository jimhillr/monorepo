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
    let kept: String = value
        .chars()
        .filter(|c| c.is_whitespace() || !c.is_control())
        .collect();
    let words: Vec<&str> = kept
        .split_whitespace()
        .map(|word| if looks_like_email(word) { EMAIL } else { word })
        .collect();
    without_phones(&words.join(" ")).chars().take(max).collect()
}

fn looks_like_email(word: &str) -> bool {
    match word.split_once('@') {
        Some((user, domain)) => !user.is_empty() && domain.contains('.'),
        None => false,
    }
}

/// `text` with each phone number replaced, whatever it touches: any run of
/// digits and phone separators with at least [`PHONE_DIGITS`] digits. A
/// full date stays, and is never part of a run.
fn without_phones(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < chars.len() {
        let (digits, end) = phone_run(&chars, i);
        if digits >= PHONE_DIGITS {
            out.push_str(NUMBER);
            i = end;
        } else {
            // A date, a score or other text.
            let next = date_end(&chars, i).unwrap_or(end).max(i + 1);
            out.extend(&chars[i..next]);
            i = next;
        }
    }
    out
}

/// How many digits the run starting at `start` has, and where it ends: just
/// past its last digit, or past the `)` that closes a `(` of its own. A run
/// with no digits ends where the scan did, so no character is read again.
fn phone_run(chars: &[char], start: usize) -> (usize, usize) {
    let (mut digits, mut end, mut open) = (0, start, 0);
    if !(chars[start].is_ascii_digit() || matches!(chars[start], '(' | '+')) {
        return (digits, end);
    }
    let mut scanned = start;
    for (i, &c) in chars.iter().enumerate().skip(start) {
        match c {
            _ if date_end(chars, i).is_some() => break,
            '0'..='9' => {
                digits += 1;
                end = i + 1;
            }
            '(' => open += 1,
            ')' if open > 0 => {
                open -= 1;
                end = i + 1;
            }
            _ if is_separator(c) => {}
            _ => break,
        }
        scanned = i + 1;
    }
    (digits, if digits == 0 { scanned } else { end })
}

/// What people, and the apps they paste from, put between the digits of a
/// phone number. The ranges are the Unicode hyphens, dashes and minus.
fn is_separator(c: char) -> bool {
    matches!(
        c,
        ' ' | '(' | ')' | '+' | '-' | '.' | '/' | '\u{2010}'..='\u{2015}' | '\u{2212}'
    )
}

/// Where the full date starting at `start` ends, if there is one:
/// `2026-12-24`, `12/24/2026` or `24.12.2026`, not joined to more digits.
fn date_end(chars: &[char], start: usize) -> Option<usize> {
    let joined_before = start > 0
        && !matches!(chars[start - 1], ' ' | '(')
        && (chars[start - 1].is_ascii_digit() || is_separator(chars[start - 1]));
    if joined_before {
        return None;
    }
    let (first, at) = number(chars, start)?;
    let mark = *chars.get(at)?;
    let (second, at) = number(chars, at + 1)?;
    if !matches!(mark, '-' | '/' | '.') || chars.get(at) != Some(&mark) {
        return None;
    }
    let (third, end) = number(chars, at + 1)?;
    let more = chars
        .get(end)
        .is_some_and(|c| *c != ' ' && is_separator(*c))
        && chars.get(end + 1).is_some_and(char::is_ascii_digit);
    let year = |n| (1900..2100).contains(&n);
    let day = |a, b| (1..=12).contains(&a) && (1..=31).contains(&b);
    let is_date = (year(first) && day(second, third))
        || (year(third) && (day(first, second) || day(second, first)));
    (is_date && !more).then_some(end)
}

/// The whole number of at most 4 digits at `start`, and where it ends.
fn number(chars: &[char], start: usize) -> Option<(u32, usize)> {
    let digits: String = chars
        .get(start..)?
        .iter()
        .take_while(|c| c.is_ascii_digit())
        .take(5)
        .collect();
    let value = digits.parse().ok().filter(|_| digits.len() <= 4)?;
    Some((value, start + digits.len()))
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
    fn phone_numbers_beside_anything_become_a_marker() {
        for (typed, kept) in [
            ("call 312-555-1234, thanks", "call [number], thanks"),
            ("312-555-1234!", "[number]!"),
            ("tel:312-555-1234", "tel:[number]"),
            ("312/555/1234", "[number]"),
            ("(312-555-1234)", "[number]"),
            ("(call me, 312-555-1234)", "(call me, [number])"),
            ("Is it (312) 555-1234?", "Is it [number]?"),
            ("\"+1 (312) 555-1234\"", "\"[number]\""),
            ("call312-555-1234now", "call[number]now"),
            ("312 - 555 - 1234.", "[number]."),
            ("312\u{2011}555\u{2013}1234;", "[number];"),
            ("555-1234, or 312.555.1234", "[number], or [number]"),
            ("fan@example.com, 312-555-1234", "[email] [number]"),
        ] {
            assert_eq!(clean(typed, 200), kept, "{typed}");
            assert_eq!(clean(kept, 200), kept, "{kept} is already clean");
        }
    }

    #[test]
    fn full_dates_stay() {
        for text in [
            "2026-12-24",
            "sent 2026-12-24T18:04:00Z",
            "the 12/24/2026 game (24.12.2026), week 17",
            "week 17 2026-12-24 24-17",
        ] {
            assert_eq!(clean(text, 200), text);
        }
        // A phone number beside a date still goes, and digits that only
        // start like a date are not one.
        assert_eq!(
            clean("2026-12-24 312-555-1234 2026-12-25", 200),
            "2026-12-24 [number] 2026-12-25"
        );
        assert_eq!(clean("2026-12-24-5551234", 200), "[number]");
        assert_eq!(clean("2026-55-1234", 200), "[number]");
        assert_eq!(clean("+1 2026-12-245", 200), "[number]");
    }

    #[test]
    fn short_numbers_such_as_scores_stay() {
        assert_eq!(clean("lost 24-17 in week 12", 200), "lost 24-17 in week 12");
        assert_eq!(clean("1 2 3 4 5 6", 200), "1 2 3 4 5 6");
        for text in [
            "Bears are 11-4-1, (beat GB 24-17!)",
            "12/24, week 12: 24-17, 21-14",
            "$1,234,567 in 2025-26",
            ":( + ) (no) 100%",
            "((( (2026-12-24) +++ ))) ((1) (2))",
        ] {
            assert_eq!(clean(text, 200), text);
        }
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
