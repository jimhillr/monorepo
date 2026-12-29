//! The copyright line every site and product shows, such as
//! "© 2026 Jim Hill" (the COPY rules in `standards/docs/copyright.md`).
//!
//! The year is the one it is when a person reads the page, not the one the
//! page was built in:
//!
//! - an app or a server asks [`year_at`] with its own clock;
//! - a Worker in front of a page built ahead brings its year up to date with
//!   [`with_year`].
//!
//! ```
//! use design_system_copyright::{html, notice, with_year, year_at};
//!
//! let year = year_at(1_798_761_600); // 2027-01-01T00:00:00Z
//! assert_eq!(notice(year), "© 2027 Jim Hill");
//!
//! let built_in_2026 = format!("<footer>{}</footer>", html(2026));
//! assert!(with_year(&built_in_2026, year).contains("2027"));
//! ```

/// Who holds the copyright: a person, since no product is a company of its
/// own yet. The one place the name is written down.
pub const HOLDER: &str = "Jim Hill";

/// The class on the line, so a page can style it and a check can find it.
pub const COPYRIGHT_CLASS: &str = "ds-copyright";

/// What comes just before the year in [`html`].
const YEAR_OPENS: &str = "<span data-copyright-year>";
/// What comes just after it.
const YEAR_CLOSES: &str = "</span>";

/// The line as plain text, for an app, a game or a book.
#[must_use]
pub fn notice(year: i64) -> String {
    format!("© {year} {HOLDER}")
}

/// The line as HTML, for a page written without Dioxus. [`with_year`] finds
/// the year in it.
#[must_use]
pub fn html(year: i64) -> String {
    format!(
        "<span class=\"{COPYRIGHT_CLASS}\">© {YEAR_OPENS}{year}{YEAR_CLOSES} {}</span>",
        HOLDER.replace(' ', "&nbsp;")
    )
}

/// `page` with every year [`html`] wrote brought up to `year`. A page
/// without one comes back unchanged.
#[must_use]
pub fn with_year(page: &str, year: i64) -> String {
    let mut out = String::with_capacity(page.len());
    let mut rest = page;
    while let Some((before, after)) = rest.split_once(YEAR_OPENS) {
        out.push_str(before);
        out.push_str(YEAR_OPENS);
        rest = after;
        if let Some((old, tail)) = after.split_once(YEAR_CLOSES)
            && old.bytes().all(|b| b.is_ascii_digit())
        {
            out.push_str(&year.to_string());
            out.push_str(YEAR_CLOSES);
            rest = tail;
        }
    }
    out.push_str(rest);
    out
}

/// The year in UTC, `seconds` after 1970 began.
#[must_use]
pub const fn year_at(seconds: u64) -> i64 {
    // Howard Hinnant's `civil_from_days`, counting years from March, so a
    // leap day is the last day of one.
    let days = (seconds / 86_400) as i64 + 719_468;
    let era = days / 146_097;
    let day_of_era = days % 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    // 306 days after 1 March is 1 January.
    era * 400 + year_of_era + if day_of_year >= 306 { 1 } else { 0 }
}

/// The year on this computer's clock, in UTC. A page built with it shows
/// the year it was built. Not for wasm, which has no clock here: ask the
/// browser or the Worker instead.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub fn this_year() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(1970, |since| year_at(since.as_secs()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_year_turns_at_midnight_on_new_years_day() {
        for (seconds, year) in [
            (0, 1970),
            (951_782_399, 2000),   // 2000-02-28T23:59:59Z
            (978_307_199, 2000),   // 2000-12-31T23:59:59Z
            (978_307_200, 2001),   // 2001-01-01T00:00:00Z
            (1_735_689_599, 2024), // the last second of a leap year
            (1_798_761_599, 2026), // 2026-12-31T23:59:59Z
            (1_798_761_600, 2027), // 2027-01-01T00:00:00Z
            (4_102_444_800, 2100), // 2100-01-01T00:00:00Z, not a leap year
        ] {
            assert_eq!(year_at(seconds), year, "{seconds}");
        }
    }

    #[test]
    fn a_page_built_last_year_shows_this_year() {
        let page = format!("<p>In 2026</p>{0}<hr>{0}", html(2026));
        let served = with_year(&page, 2027);
        assert_eq!(served, format!("<p>In 2026</p>{0}<hr>{0}", html(2027)));
    }

    #[test]
    fn a_page_without_the_line_is_left_alone() {
        for page in [
            "",
            "<p>© 2020</p>",
            "<span data-copyright-year>",
            "<span data-copyright-year>soon</span>",
        ] {
            assert_eq!(with_year(page, 2027), page);
        }
    }

    #[test]
    fn the_text_and_the_html_say_the_same() {
        let read = html(2026)
            .replace("&nbsp;", " ")
            .split('<')
            .filter_map(|part| part.split_once('>').map(|(_, words)| words))
            .collect::<String>();
        assert_eq!(read, notice(2026));
    }
}
