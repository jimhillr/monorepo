//! Finding food words in an ingredient line.
//!
//! A term matches at the start of a word and up to the end of one, plurals
//! included, so `egg` finds "eggs" but not "eggplant". Phrases that look like
//! a term but aren't one, such as "coconut milk" or "butter lettuce", are
//! blanked out first by the caller's exclusions, and so is a substitute named
//! by a qualifier such as "vegan butter" or "gluten-free soy sauce".

/// Where a qualified phrase ends: the next alternative or note.
const PHRASE_ENDS: [&str; 6] = [",", ";", "(", ")", " or ", " and "];

/// `line` in lowercase with each exclusion phrase blanked out, and each phrase
/// that one of `qualifiers` starts ("vegan butter", up to the next comma or
/// "or") blanked too, ready for [`has_term`].
#[must_use]
pub(crate) fn normalize(line: &str, exclusions: &[&str], qualifiers: &[&str]) -> String {
    let mut text = format!(" {} ", line.to_lowercase().replace(['’', '\''], ""));
    for phrase in exclusions {
        text = blank_terms(&text, phrase);
    }
    for qualifier in qualifiers {
        text = blank_qualified(&text, qualifier);
    }
    text
}

/// Whether `text` holds `term` as whole words, allowing a plural `s` or `es`.
#[must_use]
pub(crate) fn has_term(text: &str, term: &str) -> bool {
    find_term(text, term, 0).is_some()
}

/// The first of `terms` that `text` holds, if any.
#[must_use]
pub(crate) fn first_term<'t>(text: &str, terms: &[&'t str]) -> Option<&'t str> {
    terms.iter().copied().find(|term| has_term(text, term))
}

/// The first `term` in `text` at or after byte `from`, as a byte range.
fn find_term(text: &str, term: &str, from: usize) -> Option<(usize, usize)> {
    let mut start = from;
    while let Some(offset) = text.get(start..)?.find(term) {
        let begin = start + offset;
        let end = begin + term.len();
        let before_ok = text[..begin]
            .chars()
            .next_back()
            .is_none_or(|c| !c.is_alphanumeric());
        if before_ok && let Some(stop) = word_end(text, end) {
            return Some((begin, stop));
        }
        start = begin + term.chars().next().map_or(1, char::len_utf8);
    }
    None
}

/// Where the word ending at `end` stops, after an optional plural, or `None`
/// when more letters follow.
fn word_end(text: &str, end: usize) -> Option<usize> {
    let rest = &text[end..];
    ["es", "s", ""].into_iter().find_map(|suffix| {
        rest.strip_prefix(suffix)
            .filter(|after| after.chars().next().is_none_or(|c| !c.is_alphanumeric()))
            .map(|_| end + suffix.len())
    })
}

/// `text` with every whole-word `phrase` replaced by spaces.
fn blank_terms(text: &str, phrase: &str) -> String {
    let mut out = text.to_string();
    let mut from = 0;
    while let Some((begin, end)) = find_term(&out, phrase, from) {
        blank(&mut out, begin, end);
        from = end;
    }
    out
}

/// `text` with each phrase that starts with `qualifier` blanked, up to the
/// next [`PHRASE_ENDS`] or the end of the line.
fn blank_qualified(text: &str, qualifier: &str) -> String {
    let mut out = text.to_string();
    let mut from = 0;
    while let Some((begin, end)) = find_term(&out, qualifier, from) {
        let stop = PHRASE_ENDS
            .iter()
            .filter_map(|mark| out[end..].find(mark).map(|i| end + i))
            .min()
            .unwrap_or(out.len());
        blank(&mut out, begin, stop);
        from = stop;
    }
    out
}

/// Replaces bytes `begin..end` of `text` with spaces.
fn blank(text: &mut String, begin: usize, end: usize) {
    text.replace_range(begin..end, &" ".repeat(end - begin));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_whole_words_and_plurals() {
        assert!(has_term(" 4 eggs ", "egg"));
        assert!(has_term(" 1 egg, beaten ", "egg"));
        assert!(!has_term(" 1 eggplant ", "egg"));
        assert!(has_term(" 2 cups rice noodles ", "noodle"));
        assert!(has_term(" soy sauce ", "soy sauce"));
        assert!(!has_term(" butternut squash ", "butter"));
        assert_eq!(first_term(" 2 limes ", &["lemon", "lime"]), Some("lime"));
    }

    #[test]
    fn exclusions_and_qualified_substitutes_are_blanked() {
        let line = normalize("1 can coconut milk", &["coconut milk"], &[]);
        assert!(!has_term(&line, "milk"));
        let line = normalize("2 tbsp vegan butter or olive oil", &[], &["vegan"]);
        assert!(!has_term(&line, "butter"));
        assert!(has_term(&line, "olive oil"));
        let line = normalize("2 tbsp butter or vegan butter", &[], &["vegan"]);
        assert!(has_term(&line, "butter"));
        let line = normalize(
            "3 tbsp gluten-free soy sauce or tamari",
            &[],
            &["gluten-free"],
        );
        assert!(!has_term(&line, "soy sauce"));
        assert!(has_term(&line, "tamari"));
        let line = normalize("1 cup gluten-free all-purpose flour", &[], &["gluten-free"]);
        assert!(!has_term(&line, "flour"));
    }
}
