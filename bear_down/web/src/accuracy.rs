//! "How it works" (BEAR-016, decision 0021): a plain account of what the
//! model uses and can't see, then the published record of past predictions
//! scored against what happened and the 2005 to 2025 backtest beside it.
//! The deploy writes `record.json` (`bear_down record score`); its format is
//! in `docs/rooting-json.md`, "The record". `cli/src/places/how.rs` writes
//! the same section into `how-it-works.html`; keep the two in step.

use dioxus::prelude::*;
use serde::Deserialize;

/// `record.json`.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Report {
    pub model: String,
    pub started: Option<String>,
    pub builds: usize,
    #[serde(default)]
    pub models: Vec<String>,
    /// Why the record couldn't be read for this build, when it couldn't.
    #[serde(default)]
    pub error: Option<String>,
    pub games: Goal,
    pub playoffs: Goal,
    pub champion: Goal,
    pub backtest: Option<Backtest>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Backtest {
    pub from: u16,
    pub to: u16,
    pub games: Goal,
    pub playoffs: Goal,
    pub champion: Goal,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Goal {
    pub scored: usize,
    pub pending: usize,
    pub brier: Option<f64>,
    pub base_rate_brier: Option<f64>,
    pub bins: Vec<Bin>,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
pub struct Bin {
    pub low: f64,
    pub high: f64,
    pub count: usize,
    pub said: f64,
    pub happened: f64,
}

impl Report {
    pub fn parse(json: &str) -> Result<Self, String> {
        serde_json::from_str(json).map_err(|e| format!("record.json is not valid: {e}"))
    }
}

/// Fewer scored games than this and the page says they are too few to
/// judge by.
pub const FEW_GAMES: usize = 100;

/// A share as a whole percent, as in "70%".
pub fn whole(share: f64) -> String {
    format!("{:.0}%", share * 100.0)
}

/// A bin's range, as in "60 to 70%".
pub fn range(bin: &Bin) -> String {
    format!("{:.0} to {}", bin.low * 100.0, whole(bin.high))
}

/// The day of an RFC 3339 time, as "December 13, 2026"; anything else as
/// given.
pub fn day(rfc3339: &str) -> String {
    const MONTHS: [&str; 12] = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    let part =
        |range: std::ops::Range<usize>| rfc3339.get(range).and_then(|s| s.parse::<usize>().ok());
    match (part(0..4), part(5..7), part(8..10)) {
        (Some(year), Some(month @ 1..=12), Some(day)) => {
            format!("{} {day}, {year}", MONTHS[month - 1])
        }
        _ => rfc3339.to_string(),
    }
}

/// The record's opening line.
pub fn record_line(report: &Report) -> String {
    match &report.started {
        None => "We save every build of this page exactly as it is published, starting now. The record will show here once a game we gave a chance for has been played.".to_string(),
        Some(started) => format!(
            "Since {}, every build of this page has been saved exactly as published and is never rebuilt ({} {} so far). Each game is scored on the last win chance we showed before it was played, and season odds on what we showed at the start of each week.",
            day(started),
            report.builds,
            if report.builds == 1 { "build" } else { "builds" },
        ),
    }
}

/// What the section says when this build couldn't read the record.
pub fn unread_line(error: &str) -> String {
    format!(
        "The record of past predictions couldn't be read for this update ({error}). Nothing is lost: it is kept apart from this page and shows again with the next update."
    )
}

/// What a Brier score means, beside the bar it has to clear.
pub fn brier_line(what: &str, goal: &Goal) -> Option<String> {
    let brier = goal.brier?;
    let base = goal.base_rate_brier?;
    let verdict = if brier < base {
        "better than"
    } else {
        "no better than"
    };
    Some(format!(
        "{what}: Brier score {brier:.3}, {verdict} the {base:.3} of always saying how often it happens (lower is better)."
    ))
}

/// Fetches `/record.json`. Until a deploy writes it there is none, and the
/// section shows only what the model uses and can't see.
async fn load() -> Result<Report, String> {
    Report::parse(&crate::fetch_text("/record.json").await?)
}

/// "How it works" (decision 0021): what the model uses and can't see, then
/// how its numbers have done. It was a section under every view until the
/// menu gave it a place of its own.
#[component]
pub fn Accuracy() -> Element {
    let report = use_resource(load);
    // How it works as `how-it-works.html` drew it before the app ran
    // (`bear_down page`) goes once the record has loaded, or failed to,
    // so the record doesn't move in under the fan.
    use_effect(move || {
        if report.read().is_some() {
            crate::remove_prerender();
        }
    });
    let loaded = report
        .read()
        .as_ref()
        .and_then(|r| r.as_ref().ok())
        .cloned();
    rsx! {
        section { class: "accuracy", id: "accuracy", aria_labelledby: "accuracy-title",
            h2 { id: "accuracy-title", "How it works" }
            p {
                "We play out the rest of the season 100,000 times, once with each result of each game, and see which result helps your team more."
            }
            h3 { "What the model uses" }
            ul {
                li {
                    "A game's win chance comes from the betting line when one is posted (this week's games and usually next week's), and after that from Elo team ratings, built from game results and moved three quarters of the way toward what those lines say about each team."
                }
                li {
                    "Season odds come from playing out the rest of the season 100,000 times with those chances, letting each team be better or worse than its rating, and applying the NFL's tiebreakers and playoff bracket."
                }
            }
            h3 { "What it can't see" }
            ul {
                li {
                    "Injuries, rest and weather, except as far as the betting line already counts them. Games past next week see them only through this week's and next week's lines."
                }
                li { "News after the line we read: the line can move before kickoff." }
                li {
                    "Teams changing late in a season, like resting starters once a seed is settled."
                }
            }
            h3 { id: "how-accurate", "How accurate is it?" }
            p {
                "Every number is a chance, not a promise: a team we give 70% should still lose about three times in ten. What you can check is whether our 70% calls come true about 70% of the time."
            }
            if let Some(report) = loaded {
                Record { report: report.clone() }
                if let Some(backtest) = report.backtest.clone() {
                    PastSeasons { backtest }
                }
            } else if let Some(Err(e)) = &*report.read() {
                p { class: "status", "The record of past predictions couldn't be loaded. {e}" }
            }
            if let Some(Ok(report)) = &*report.read() {
                p { class: "model-version", "Model version {report.model}." }
            }
        }
    }
}

/// What the site published this season, scored.
#[component]
fn Record(report: Report) -> Element {
    let games = report.games.clone();
    let few = games.scored < FEW_GAMES;
    if let Some(error) = &report.error {
        return rsx! {
            h3 { "What we've said this season" }
            p { class: "status", "{unread_line(error)}" }
        };
    }
    rsx! {
        h3 { "What we've said this season" }
        p { "{record_line(&report)}" }
        if games.scored > 0 {
            Calibration {
                caption: format!(
                    "Our game picks: {} played, {} still to play.",
                    games.scored,
                    games.pending,
                ),
                said: "We said the favorite wins",
                unit: "Games",
                happened: "Favorite won",
                goal: games.clone(),
            }
            if few {
                p {
                    "That's too few games to judge by: a run of luck either way moves these numbers a lot. The test on past seasons below is the better guide for now."
                }
            }
            if let Some(line) = brier_line("Game picks", &games) {
                p { class: "brier", "{line}" }
            }
        } else if games.pending > 0 {
            p { "None of the {games.pending} games we've given a chance for has been played yet." }
        }
        if report.playoffs.scored > 0 {
            Calibration {
                caption: "Our playoff odds, by what we said at the start of each week.".to_string(),
                said: "We said a team makes the playoffs",
                unit: "Team-weeks",
                happened: "Made it",
                goal: report.playoffs.clone(),
            }
        }
        if report.playoffs.pending > 0 || report.champion.pending > 0 {
            p {
                "Season odds are scored once the outcome is known: playoff odds when the playoff field is set ({report.playoffs.pending} waiting), Super Bowl odds when it has been played ({report.champion.pending} waiting)."
            }
        }
        if report.models.len() > 1 {
            p {
                "The record spans more than one version of the model ({report.models.join(\", \")}). Each prediction is kept with the version that made it."
            }
        }
    }
}

/// The same model run on past seasons.
#[component]
fn PastSeasons(backtest: Backtest) -> Element {
    rsx! {
        h3 { "Tested on {backtest.from} to {backtest.to}" }
        p {
            "Before trusting it with this season, we ran the same model on every season from {backtest.from} to {backtest.to}, using only what was known before each week."
        }
        Calibration {
            caption: format!(
                "Playoff odds, {} to {}, at the start of every week.",
                backtest.from,
                backtest.to,
            ),
            said: "We said a team makes the playoffs",
            unit: "Team-weeks",
            happened: "Made it",
            goal: backtest.playoffs.clone(),
        }
        Calibration {
            caption: "Game win chances from the betting line, from the favorite's side.".to_string(),
            said: "We said the favorite wins",
            unit: "Games",
            happened: "Favorite won",
            goal: backtest.games.clone(),
        }
        for line in [
            brier_line("Playoff odds", &backtest.playoffs),
            brier_line("Super Bowl odds", &backtest.champion),
            brier_line("Game win chances", &backtest.games),
        ]
            .into_iter()
            .flatten()
        {
            p { class: "brier", "{line}" }
        }
    }
}

/// What was said against what happened, range by range.
#[component]
fn Calibration(
    caption: String,
    said: &'static str,
    unit: &'static str,
    happened: &'static str,
    goal: Goal,
) -> Element {
    rsx! {
        div { class: "calibration-wrap",
            table { class: "calibration",
                caption { "{caption}" }
                thead {
                    tr {
                        th { scope: "col", "{said}" }
                        th { scope: "col", "{unit}" }
                        th { scope: "col", "Average said" }
                        th { scope: "col", "{happened}" }
                    }
                }
                tbody {
                    for bin in goal.bins.iter() {
                        tr { key: "{bin.low}",
                            th { scope: "row", "{range(bin)}" }
                            td { "{bin.count}" }
                            td { "{whole(bin.said)}" }
                            td { "{whole(bin.happened)}" }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn report() -> Report {
        Report::parse(include_str!("../public/record.json")).unwrap_or_else(|e| panic!("{e}"))
    }

    #[test]
    fn the_fixture_parses() {
        let report = report();
        assert_eq!(report.model, "2026-12-05");
        assert!(report.backtest.is_some());
    }

    #[test]
    fn ranges_days_and_percents_read_plainly() {
        let bin = Bin {
            low: 0.6,
            high: 0.7,
            count: 3,
            said: 0.634,
            happened: 0.667,
        };
        assert_eq!(range(&bin), "60 to 70%");
        assert_eq!(whole(bin.happened), "67%");
        assert_eq!(day("2026-12-13T06:00:00Z"), "December 13, 2026");
        assert_eq!(day("soon"), "soon");
        assert_eq!(day("2026-13-01"), "2026-13-01");
    }

    #[test]
    fn the_record_line_says_when_it_started_or_that_it_is_starting() {
        let mut report = report();
        assert!(record_line(&report).starts_with("Since December 13, 2026,"));
        report.started = None;
        assert!(record_line(&report).contains("starting now"));
    }

    #[test]
    fn a_brier_score_is_judged_against_its_base_rate() {
        let mut goal = report().games;
        goal.brier = Some(0.21);
        goal.base_rate_brier = Some(0.2216);
        assert_eq!(
            brier_line("Game picks", &goal).as_deref(),
            Some(
                "Game picks: Brier score 0.210, better than the 0.222 of always saying how often it happens (lower is better)."
            )
        );
        goal.brier = Some(0.23);
        assert!(brier_line("x", &goal).is_some_and(|line| line.contains("no better than")));
        goal.brier = None;
        assert_eq!(brier_line("x", &goal), None);
    }

    #[test]
    fn a_record_the_build_couldnt_read_says_so() {
        assert_eq!(report().error, None);
        let unread = Report::parse(r#"{"model":"m","started":null,"builds":0,"error":"HTTP 503","games":{"scored":0,"pending":0,"brier":null,"base_rate_brier":null,"bins":[]},"playoffs":{"scored":0,"pending":0,"brier":null,"base_rate_brier":null,"bins":[]},"champion":{"scored":0,"pending":0,"brier":null,"base_rate_brier":null,"bins":[]},"backtest":null}"#)
            .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(unread.error.as_deref(), Some("HTTP 503"));
        assert!(unread_line("HTTP 503").contains("couldn't be read for this update (HTTP 503)"));
    }
}
