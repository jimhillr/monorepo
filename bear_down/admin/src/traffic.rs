//! How many people use Bear Down, from the live service's `/api/traffic`
//! (`../live/src/visits.rs`), which answers only the admin.

use auth_sdk_access_ui::wire::day;
use auth_sdk_access_ui::wire::flags::parse_day;
use serde::Deserialize;

use crate::account::Token;

/// On the site's own host (`TRAFFIC_PATH` in `../live/src/visits.rs`).
#[cfg(any(target_arch = "wasm32", test))]
const TRAFFIC: &str = "/api/traffic";

/// The days the chart covers, the same as the live service's `last_30_days`.
const MONTH: u64 = 30;
/// Seconds in a day.
const DAY: u64 = 86_400;

/// One UTC day's two numbers.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct DayCount {
    /// Such as `2026-12-31`.
    pub date: String,
    pub visitors: u32,
    pub visits: u32,
}

/// The last 30 finished days. Nobody can say how many different visitors
/// they had, only between which two numbers (decision 0023).
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct Span {
    pub visits: u32,
    pub visitors_at_least: u32,
    pub visitors_at_most: u32,
}

/// What the live service says.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct Traffic {
    /// So far, or `None` before the day's first page.
    pub today: Option<DayCount>,
    pub last_30_days: Span,
    /// Finished days with a visit, newest first.
    pub days: Vec<DayCount>,
}

impl Traffic {
    /// The last 30 finished days at `now` (seconds since 1970), oldest
    /// first, dated as in "Dec 31, 2026". The service leaves out a day nobody
    /// came, so that is a zero here; days before the first one it counted are
    /// left out.
    #[must_use]
    pub fn chart(&self, now: u64) -> Vec<DayCount> {
        let today = now / DAY;
        // `parse_day` gives the end of the day.
        let number = |count: &DayCount| parse_day(&count.date).map(|end| end / DAY - 1);
        let Some(first) = self.days.iter().filter_map(number).min() else {
            return Vec::new();
        };
        (first.max(today.saturating_sub(MONTH))..today)
            .map(|wanted| {
                let found = self.days.iter().find(|d| number(d) == Some(wanted));
                DayCount {
                    date: day(wanted * DAY),
                    ..found.cloned().unwrap_or_default()
                }
            })
            .collect()
    }
}

/// The counts in the answer, or `None` when it isn't one.
#[must_use]
pub fn parse(body: &str) -> Option<Traffic> {
    serde_json::from_str(body).ok()
}

#[cfg(target_arch = "wasm32")]
pub async fn read(token: &Token) -> Option<Traffic> {
    let answer = reqwest::Client::new()
        .get(crate::session::here(TRAFFIC))
        .bearer_auth(&token.0)
        .send()
        .await
        .ok()?;
    if !answer.status().is_success() {
        return None;
    }
    parse(&answer.text().await.ok()?)
}

/// Native builds (tests) have no browser to ask with.
#[cfg(not(target_arch = "wasm32"))]
pub async fn read(_token: &Token) -> Option<Traffic> {
    parse("")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn count(date: &str, visitors: u32) -> DayCount {
        DayCount {
            date: date.into(),
            visitors,
            visits: 2 * visitors,
        }
    }

    fn at(date: &str) -> u64 {
        parse_day(date).unwrap_or_default() - 3_600
    }

    #[test]
    fn the_answer_is_read_as_the_worker_writes_it() {
        let body = r#"{"today":{"date":"2027-01-01","visitors":3,"visits":5},
            "last_30_days":{"visits":9,"visitors_at_least":4,"visitors_at_most":6},
            "days":[{"date":"2026-12-31","visitors":4,"visits":9}]}"#;
        let traffic = parse(body).unwrap_or_default();
        assert_eq!(traffic.today.map(|d| d.visits), Some(5));
        assert_eq!(traffic.last_30_days.visitors_at_most, 6);
        assert_eq!(traffic.days[0].date, "2026-12-31");
        for body in ["", "{}", r#"{"error":"no"}"#] {
            assert_eq!(parse(body), None, "{body}");
        }
    }

    #[test]
    fn the_worker_answers_there() {
        let visits = include_str!("../../live/src/visits.rs");
        assert!(visits.contains(&format!("TRAFFIC_PATH: &str = \"{TRAFFIC}\"")));
        assert!(visits.contains(&format!("MONTH: usize = {MONTH}")));
    }

    #[test]
    fn a_day_nobody_came_is_a_zero_and_days_before_counting_are_not_there() {
        let traffic = Traffic {
            days: vec![count("2027-01-01", 7), count("2026-12-30", 4)],
            ..Traffic::default()
        };
        assert_eq!(
            traffic.chart(at("2027-01-03")),
            [
                count("Dec 30, 2026", 4),
                count("Dec 31, 2026", 0),
                count("Jan 1, 2027", 7),
                count("Jan 2, 2027", 0),
            ]
        );
    }

    #[test]
    fn the_chart_covers_the_30_days_before_today() {
        let traffic = Traffic {
            days: vec![count("2027-01-31", 7), count("2026-11-01", 4)],
            ..Traffic::default()
        };
        let chart = traffic.chart(at("2027-02-01"));
        assert_eq!(chart.len(), 30);
        assert_eq!(chart[0].date, "Jan 2, 2027");
        assert_eq!(chart[29], count("Jan 31, 2027", 7));
    }

    #[test]
    fn nothing_counted_is_no_chart() {
        assert!(Traffic::default().chart(at("2027-01-01")).is_empty());
    }
}
