//! A sentence with a link or bold words inside it.

/// Splits `text` around the words between `<tag>` and `</tag>`: what comes
/// before them, them, and what comes after. It lets one message hold a whole
/// sentence, so a translator can move the link in it, while the app writes
/// the element. The Fluent file quotes the tags, `{"<a>"}Privacy{"</a>"}`,
/// so the pseudo-locales leave them alone.
///
/// Text without the pair comes back whole as the tagged words, so a link
/// never disappears.
///
/// ```
/// use design_system_i18n::tagged;
///
/// assert_eq!(tagged("See <a>Privacy</a>.", "a"), ("See ", "Privacy", "."));
/// assert_eq!(tagged("See Privacy.", "a"), ("", "See Privacy.", ""));
/// ```
#[must_use]
pub fn tagged<'a>(text: &'a str, tag: &str) -> (&'a str, &'a str, &'a str) {
    text.split_once(&format!("<{tag}>"))
        .and_then(|(before, rest)| {
            let (words, after) = rest.split_once(&format!("</{tag}>"))?;
            Some((before, words, after))
        })
        .unwrap_or(("", text, ""))
}
