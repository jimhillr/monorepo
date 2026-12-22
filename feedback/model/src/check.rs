//! Field checks shared by every type in the crate.

use crate::Error;

/// A short identifier: ASCII letters, digits, `_`, `-` and `.`, 1 to `max`
/// bytes (a product, a build, a topic).
pub(crate) fn name(field: &'static str, value: &str, max: usize) -> Result<String, Error> {
    let ok = !value.is_empty()
        && value.len() <= max
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'.'));
    if ok {
        Ok(value.to_string())
    } else {
        Err(Error::field(
            field,
            format!("1 to {max} letters, digits, '_', '-' or '.'"),
        ))
    }
}

/// One of a fixed list, such as a product's topics.
pub(crate) fn one_of(field: &'static str, value: &str, allowed: &[&str]) -> Result<String, Error> {
    if allowed.contains(&value) {
        Ok(value.to_string())
    } else {
        Err(Error::field(
            field,
            format!("one of {}", allowed.join(", ")),
        ))
    }
}

/// A page's path on the product's own origin, with any query string or
/// fragment dropped (they can carry a person's details, FDBK-003).
pub(crate) fn page(value: &str) -> Result<String, Error> {
    const MAX: usize = 200;
    let path = value.split(['?', '#']).next().unwrap_or_default();
    let ok = path.starts_with('/')
        && !path.starts_with("//")
        && path.len() <= MAX
        && path.bytes().all(|byte| byte.is_ascii_graphic());
    if ok {
        Ok(path.to_string())
    } else {
        Err(Error::field(
            "page",
            format!("a path on this site starting with '/', at most {MAX} characters"),
        ))
    }
}

/// Free text a person wrote: scrubbed, then required to say something.
pub(crate) fn text(field: &'static str, value: &str, max: usize) -> Result<String, Error> {
    let cleaned = crate::clean(value, max);
    if cleaned.is_empty() {
        Err(Error::field(field, format!("1 to {max} characters")))
    } else {
        Ok(cleaned)
    }
}

/// Optional free text: scrubbed, and `None` when nothing is left.
pub(crate) fn note(value: Option<&str>, max: usize) -> Option<String> {
    value
        .map(|value| crate::clean(value, max))
        .filter(|cleaned| !cleaned.is_empty())
}

/// A UTC time as `YYYY-MM-DDTHH:MM:SSZ`, the only form the lines use.
pub(crate) fn utc(field: &'static str, value: &str) -> Result<String, Error> {
    let bytes = value.as_bytes();
    let shape = b"0000-00-00T00:00:00Z";
    let ok = bytes.len() == shape.len()
        && bytes.iter().zip(shape).all(|(byte, want)| {
            if *want == b'0' {
                byte.is_ascii_digit()
            } else {
                byte == want
            }
        });
    if ok {
        Ok(value.to_string())
    } else {
        Err(Error::field(field, "a UTC time like 2026-12-02T18:04:00Z"))
    }
}

/// Parses a JSON body of at most `max` bytes.
pub(crate) fn json<T: serde::de::DeserializeOwned>(body: &str, max: usize) -> Result<T, Error> {
    if body.len() > max {
        return Err(Error::TooBig { max });
    }
    serde_json::from_str(body).map_err(|error| Error::Json(error.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pages_lose_their_query_and_fragment() {
        assert_eq!(page("/letters/a?name=Sam#top").unwrap(), "/letters/a");
        assert_eq!(page("/").unwrap(), "/");
        assert!(page("https://example.com/").is_err());
        assert!(page("//example.com/").is_err());
        assert!(page("/a b").is_err());
        assert!(page(&format!("/{}", "a".repeat(200))).is_err());
    }

    #[test]
    fn names_are_short_plain_identifiers() {
        assert_eq!(name("product", "blue-eel", 32).unwrap(), "blue-eel");
        assert!(name("product", "", 32).is_err());
        assert!(name("product", "blue eel", 32).is_err());
        assert!(name("product", &"a".repeat(33), 32).is_err());
    }

    #[test]
    fn times_are_utc_seconds() {
        assert!(utc("at", "2026-12-02T18:04:00Z").is_ok());
        assert!(utc("at", "2026-12-02T18:04:00+01:00").is_err());
        assert!(utc("at", "2026-12-02 18:04:00Z").is_err());
        assert!(utc("at", "yesterday").is_err());
    }

    #[test]
    fn notes_that_scrub_to_nothing_are_dropped() {
        assert_eq!(note(Some("  \u{7} "), 10), None);
        assert_eq!(note(None, 10), None);
        assert_eq!(note(Some("hi"), 10).as_deref(), Some("hi"));
        assert!(text("question", " ", 10).is_err());
    }
}
