//! The injury reports, newer than the last deploy (BEAR-020,
//! `docs/injuries-json.md`, "Every morning"). The site writes `/injuries`
//! only when it deploys, but nflverse updates its file every day, so a
//! final report could miss a Thursday to Saturday game. So each morning in
//! season the `Injuries` Durable Object asks the odds Container for the page
//! as it is now ([`Page`], through the `Oddsmaker`, the Container's only
//! caller), keeps the last good one, and `GET /api/injuries` hands it to the
//! page (`web/public/newer.js`). No odds are computed and nothing is
//! deployed.
//!
//! This is the product's own schedule on its own origin, not the job
//! engine's (operate decision 0003). Plain Rust, so `cargo test` checks it
//! natively; `glue/injuries.rs` connects it to the Workers runtime.

use serde::{Deserialize, Serialize};

use crate::time::{self, DAY};

/// The page's path to a newer report, on the site's own host.
pub const PATH: &str = "/api/injuries";

/// The day's first look, in seconds after midnight UTC: 07:15. nflverse
/// updates its file at about 2 AM US Eastern (07:01 on 2026-12-24).
pub const FIRST_LOOK: u64 = 7 * 3600 + 15 * 60;

/// How many looks a day may take, an hour apart, while nflverse is late.
pub const LOOKS: u64 = 6;

/// An update from this hour UTC on is the day's own: 2 AM Eastern is 06:00
/// in summer time.
const TODAYS_FROM: u64 = 6 * 3600;

/// A look that failed is tried again this soon, in seconds, ...
pub const RETRY: u64 = 5 * 60;

/// ... this many times in a row; then it waits for the next look.
pub const RETRIES: u32 = 3;

/// The longest page body kept, in bytes. A full week is about 60 KB.
pub const MAX_BODY: usize = 500_000;

/// The report as the page shows it: what `bear_down compute serve` answers
/// `POST /injuries` (`cli/src/compute/injuries.rs`, `Answer`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Page {
    /// When it was read, RFC 3339 UTC.
    pub built_at: String,
    /// When nflverse last changed its file, if known.
    pub updated_at: Option<String>,
    pub title: String,
    /// The HTML in the page's `<main>`.
    pub body: String,
}

/// How the looks went, for `/infoz`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tally {
    /// The kept page's own times.
    pub built_at: Option<String>,
    pub updated_at: Option<String>,
    /// When the next look is due.
    pub next_look: Option<String>,
    /// Pages kept, and looks that gave none, since the Worker was first
    /// deployed.
    pub kept: u64,
    pub failed: u64,
    /// Looks failed in a row, which [`RETRIES`] bounds.
    pub failed_in_a_row: u32,
}

impl Tally {
    /// Counts one look at `now` and says when the next is due, in Unix
    /// seconds: `page` is what it kept, if anything.
    pub fn looked(&mut self, page: Option<&Page>, now: u64) -> u64 {
        if let Some(page) = page {
            self.kept += 1;
            self.failed_in_a_row = 0;
            self.built_at = Some(page.built_at.clone());
            self.updated_at.clone_from(&page.updated_at);
        } else {
            self.failed += 1;
            self.failed_in_a_row += 1;
            if self.failed_in_a_row <= RETRIES {
                return self.due(now + RETRY);
            }
            self.failed_in_a_row = 0;
        }
        self.wait(now)
    }

    /// When the next look is due with none taken now.
    pub fn wait(&mut self, now: u64) -> u64 {
        let updated = self.updated_at.as_deref().and_then(time::parse);
        self.due(next_look(now, updated))
    }

    fn due(&mut self, at: u64) -> u64 {
        self.next_look = Some(time::format(at));
        at
    }
}

/// The next look after `now` when the kept page has nflverse's file of
/// `updated`: tomorrow's first once today's update is in, and otherwise the
/// next of today's hourly looks.
#[must_use]
pub fn next_look(now: u64, updated: Option<u64>) -> u64 {
    let midnight = now - now % DAY;
    let tomorrow = midnight + DAY + FIRST_LOOK;
    if updated.is_some_and(|updated| updated >= midnight + TODAYS_FROM) {
        return tomorrow;
    }
    (0..LOOKS)
        .map(|hour| midnight + FIRST_LOOK + hour * 3600)
        .find(|look| *look > now)
        .unwrap_or(tomorrow)
}

/// Whether teams report injuries at `now`: September to February. Out of
/// season nothing is asked.
#[must_use]
pub fn in_season(now: u64) -> bool {
    let date = time::format(now);
    matches!(
        date.get(5..7),
        Some("09" | "10" | "11" | "12" | "01" | "02")
    )
}

/// Reads the Container's answer, refusing one that isn't the injuries page:
/// it goes into a page fans read, so nothing in it may run or load
/// anything. The site's CSP refuses that too.
///
/// # Errors
///
/// Why it was refused.
pub fn check(answer: &str) -> Result<Page, &'static str> {
    let page: Page = serde_json::from_str(answer).map_err(|_| "not an injuries page")?;
    let updated_is_a_time = page
        .updated_at
        .as_deref()
        .is_none_or(|at| time::parse(at).is_some());
    if time::parse(&page.built_at).is_none() || !updated_is_a_time {
        return Err("a time isn't RFC 3339");
    }
    only_words(&page.body)?;
    Ok(page)
}

/// Refuses a page body that is too long, isn't headed as a page is, or has
/// more in it than words and tables. The standings and a section's
/// pages use it too.
///
/// # Errors
///
/// Why it was refused.
pub fn only_words(body: &str) -> Result<(), &'static str> {
    if body.len() > MAX_BODY {
        return Err("too long");
    }
    if !body.starts_with("<h1>") {
        return Err("no heading");
    }
    let lower = body.to_ascii_lowercase();
    let banned = [
        "<script",
        "<iframe",
        "<object",
        "<embed",
        "<img",
        "<link",
        "<style",
        "<form",
        "http:",
        "https:",
        "javascript:",
    ];
    if banned.iter().any(|word| lower.contains(word)) {
        return Err("it has more than a report in it");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(text: &str) -> u64 {
        time::parse(text).unwrap_or_else(|| panic!("{text} should be a time"))
    }

    fn page(updated_at: Option<&str>) -> Page {
        Page {
            built_at: "2026-12-25T07:15:09Z".into(),
            updated_at: updated_at.map(str::to_string),
            title: "Week 16 NFL injury reports".into(),
            body: "<h1>Week 16 NFL injury reports</h1>\n<p>D'Andre Swift</p>\n".into(),
        }
    }

    #[test]
    fn a_final_report_shows_hours_before_a_friday_game() {
        // Thursday's page, before Friday's update.
        let updated = Some(at("2026-12-24T07:01:31Z"));
        let look = next_look(at("2026-12-24T18:00:00Z"), updated);
        assert_eq!(look, at("2026-12-25T07:15:00Z"));
        // Packers at Bears, 1 PM Eastern: even the day's last look is first.
        let last = at("2026-12-25T00:00:00Z") + FIRST_LOOK + (LOOKS - 1) * 3600;
        assert!(last < at("2026-12-25T18:00:00Z"));
    }

    #[test]
    fn looks_hourly_while_nflverse_is_late_then_waits_for_tomorrow() {
        let yesterday = Some(at("2026-12-24T07:01:31Z"));
        let next = |now: &str, updated| time::format(next_look(at(now), updated));
        assert_eq!(
            next("2026-12-25T07:15:09Z", yesterday),
            "2026-12-25T08:15:00Z"
        );
        assert_eq!(
            next("2026-12-25T12:15:09Z", yesterday),
            "2026-12-26T07:15:00Z"
        );
        // Nothing kept yet, or an unknown date, counts as late.
        assert_eq!(next("2026-12-25T03:00:00Z", None), "2026-12-25T07:15:00Z");
        // Today's is in, in winter and in summer time.
        for today in ["2026-12-25T07:01:00Z", "2026-12-25T06:01:00Z"] {
            assert_eq!(
                next("2026-12-25T07:15:09Z", Some(at(today))),
                "2026-12-26T07:15:00Z"
            );
        }
        // Always later than now, so an alarm can't spin.
        let day = at("2026-12-25T00:00:00Z");
        for minute in 0..24 * 60 {
            let now = day + minute * 60;
            assert!(next_look(now, None) > now);
        }
    }

    #[test]
    fn a_failed_look_is_tried_again_soon_but_not_forever() {
        let mut tally = Tally::default();
        tally.looked(
            Some(&page(Some("2026-12-24T07:01:31Z"))),
            at("2026-12-24T07:15:00Z"),
        );
        let mut now = at("2026-12-25T07:15:00Z");
        for _ in 0..RETRIES {
            let next = tally.looked(None, now);
            assert_eq!(next, now + RETRY);
            now = next;
        }
        assert_eq!(tally.looked(None, now), at("2026-12-25T08:15:00Z"));
        assert_eq!((tally.kept, tally.failed), (1, 4));
        // The last good page's times stay.
        assert_eq!(tally.updated_at.as_deref(), Some("2026-12-24T07:01:31Z"));
        assert_eq!(tally.next_look.as_deref(), Some("2026-12-25T08:15:00Z"));
    }

    #[test]
    fn asks_only_in_season() {
        for day in ["2026-09-01", "2026-12-25", "2027-01-10", "2027-02-14"] {
            assert!(in_season(at(&format!("{day}T07:15:00Z"))), "{day}");
        }
        for day in ["2027-03-01", "2027-08-31"] {
            assert!(!in_season(at(&format!("{day}T07:15:00Z"))), "{day}");
        }
    }

    #[test]
    fn keeps_only_the_injuries_page() {
        let read = |page: &Page| check(&serde_json::to_string(page).unwrap_or_default());
        let good = page(Some("2026-12-25T07:01:00Z"));
        assert_eq!(read(&good), Ok(good.clone()));
        assert_eq!(read(&page(None)), Ok(page(None)));
        assert!(check(r#"{"error":"nflverse didn't answer"}"#).is_err());
        let with = |change: fn(&mut Page)| {
            let mut page = good.clone();
            change(&mut page);
            read(&page)
        };
        assert!(with(|p| p.built_at = "today".into()).is_err());
        assert!(with(|p| p.updated_at = Some("today".into())).is_err());
        assert!(with(|p| p.body = String::new()).is_err());
        assert!(with(|p| p.body += "<SCRIPT src=x>").is_err());
        assert!(with(|p| p.body += "<a href=\"https://evil.example\">").is_err());
        assert!(with(|p| p.body += &"x".repeat(MAX_BODY)).is_err());
    }
}
