//! The words of a search, made safe to put in a source's own query.

/// Longer than any title a person would type.
const LONGEST: usize = 100;

/// The search in lowercase letters, digits, apostrophes and single spaces,
/// or `None` when nothing is left to look for.
///
/// Wikidata's search reads quotes, colons, dashes and capitalized `OR` as
/// commands, and the words go inside a quoted string of its query language.
/// None of those get through.
#[must_use]
pub fn clean(words: &str) -> Option<String> {
    let plain: String = words
        .replace('\u{2019}', "'")
        .to_lowercase()
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '\'' {
                c
            } else {
                ' '
            }
        })
        .collect();
    let mut cleaned = String::new();
    for word in plain.split_whitespace().filter(|word| *word != "'") {
        let room = LONGEST.saturating_sub(cleaned.chars().count() + 1);
        if room == 0 {
            break;
        }
        if !cleaned.is_empty() {
            cleaned.push(' ');
        }
        cleaned.extend(word.chars().take(room));
    }
    cleaned.contains(char::is_alphanumeric).then_some(cleaned)
}

/// Percent-encodes text for one value in a URL's query.
pub(crate) fn in_url(text: &str) -> String {
    let mut url = String::new();
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
            url.push(char::from(byte));
        } else {
            let hex = |digit: u8| char::from(b"0123456789ABCDEF"[usize::from(digit)]);
            url.extend(['%', hex(byte >> 4), hex(byte & 15)]);
        }
    }
    url
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn titles_keep_their_letters_in_any_language() {
        for (typed, asked) in [
            ("  The   Avengers ", "the avengers"),
            ("Schindler\u{2019}s List", "schindler's list"),
            ("Spider-Man: No Way Home", "spider man no way home"),
            ("Am\u{e9}lie", "am\u{e9}lie"),
            ("\u{4e03}\u{4eba}", "\u{4e03}\u{4eba}"),
        ] {
            assert_eq!(clean(typed).as_deref(), Some(asked), "{typed}");
        }
    }

    #[test]
    fn nothing_typed_can_leave_the_query() {
        let typed = "x\" . } SELECT * { ?a ?b \\ # -haswbstatement:P31=Q5 OR $WORDS\n";
        assert_eq!(
            clean(typed).as_deref(),
            Some("x select a b haswbstatement p31 q5 or words")
        );
    }

    #[test]
    fn a_search_with_no_letters_asks_nothing() {
        for typed in ["", "   ", "?!", "'", "''"] {
            assert_eq!(clean(typed), None, "{typed}");
        }
    }

    #[test]
    fn a_long_search_is_cut() {
        for typed in ["a".repeat(500), "ab ".repeat(500)] {
            let length = clean(&typed).map_or(0, |words| words.chars().count());
            assert!((90..=LONGEST).contains(&length), "{length}");
        }
    }

    #[test]
    fn urls_escape_every_other_byte() {
        assert_eq!(in_url("a b&c=\u{e9}%"), "a%20b%26c%3D%C3%A9%25");
    }
}
