//! What a school's and a class's name and a class's school year must be
//! before the Worker keeps them. Each check answers the sentence Blue Eel
//! shows when it fails.

use super::wire::MAX_YEAR;

/// A school's or a class's name as typed, trimmed: 1 to 60 letters,
/// digits, spaces and `-'.&,()`.
///
/// # Errors
///
/// The sentence Blue Eel shows.
pub fn name(typed: &str) -> Result<String, &'static str> {
    let name = typed.trim();
    let count = name.chars().count();
    if (1..=60).contains(&count)
        && name
            .chars()
            .all(|c| c.is_alphanumeric() || " -'.&,()".contains(c))
    {
        Ok(name.to_owned())
    } else {
        Err("a name is 1 to 60 letters, digits or spaces, such as \"Room 4\"")
    }
}

/// A class's school year as typed, trimmed: 1 to 20 letters, digits, spaces
/// and `-/`. It is only a label, so a school names its years as it likes;
/// Blue Eel reads no date in it.
///
/// # Errors
///
/// The sentence Blue Eel shows.
pub fn year(typed: &str) -> Result<String, &'static str> {
    let year = typed.trim();
    if (1..=MAX_YEAR).contains(&year.chars().count())
        && year
            .chars()
            .all(|c| c.is_alphanumeric() || " -/".contains(c))
    {
        Ok(year.to_owned())
    } else {
        Err("a school year is 1 to 20 letters, digits or spaces, such as \"2026-27\"")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_school_year_is_a_short_label() {
        for fine in ["2026-27", "2026/27", " 2027 ", "Summer 2027"] {
            assert_eq!(year(fine).unwrap(), fine.trim());
        }
        for wrong in ["", "  ", "<b>", "a\nb", &"2".repeat(21)] {
            assert!(year(wrong).is_err(), "{wrong}");
        }
    }

    #[test]
    fn names_are_short_and_plain() {
        assert_eq!(name("  Room 4, 2026-27 ").unwrap(), "Room 4, 2026-27");
        assert_eq!(name("St. Mary's (K & 1)").unwrap(), "St. Mary's (K & 1)");
        for wrong in ["", "   ", "<script>", &"a".repeat(61), "a\nb"] {
            assert!(name(wrong).is_err(), "{wrong}");
        }
    }
}
