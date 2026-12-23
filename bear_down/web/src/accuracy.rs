//! "How it works" (BEAR-016, decision 0021): a plain account of what the
//! model uses and can't see, then the published record of past predictions
//! scored against what happened and the 2005 to 2025 backtest beside it.
//! The deploy writes `record.json` (`bear_down record score`); its format is
//! in `docs/rooting-json.md`, "The record". The words are
//! `bear_down_core::words::how`, shared with `cli/src/places/how.rs`, which
//! writes the same section into `how-it-works.html` in the same markup.

use bear_down_core::words::how::{self as words, Columns, Picks, Score};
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
    /// The game picks scored by where each last chance came from (`line`,
    /// `elo`, `unknown`). Missing in older files.
    #[serde(default)]
    pub by_source: Vec<SourceRecord>,
    pub games: Goal,
    pub playoffs: Goal,
    pub champion: Goal,
    pub backtest: Option<Backtest>,
}

/// One of `by_source`.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct SourceRecord {
    pub source: String,
    pub games: Goal,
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

    /// Whether this build read the record.
    fn read(&self) -> bool {
        self.error.is_none()
    }

    /// The game picks `by_source` scored from `source`, when it has any.
    fn source(&self, source: &str) -> Option<&Goal> {
        self.by_source
            .iter()
            .find(|record| record.source == source)
            .map(|record| &record.games)
    }
}

impl Goal {
    /// The plain values, for the shared words.
    fn score(&self) -> Score {
        Score {
            scored: self.scored,
            pending: self.pending,
            brier: self.brier,
            base_rate_brier: self.base_rate_brier,
        }
    }
}

/// The one number How it works leads with (`words::headline`).
pub fn headline(report: &Report) -> Option<String> {
    words::headline(
        report.read(),
        report.games.score(),
        report
            .backtest
            .as_ref()
            .map(|past| (past.from, past.to, past.games.score())),
    )
}

/// Whether the headline is this season's game picks, so the record below
/// doesn't say it again.
fn headline_is_this_season(report: &Report) -> bool {
    words::headline_is_this_season(report.read(), report.games.score())
}

/// Fetches `/record.json`. Until a deploy writes it there is none, and the
/// section shows only what the model uses and can't see.
async fn load() -> Result<Report, String> {
    Report::parse(&crate::fetch_text("/record.json").await?)
}

/// "How it works" (decision 0021): one sentence and the record's headline
/// number, what the model uses and can't see, then the record and the
/// past seasons behind a tap each (part 4).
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
    let report = report.read().clone();
    rsx! {
        HowItWorks { report }
    }
}

/// How it works for the record as loaded: `None` while it loads, an error
/// when it couldn't be.
#[component]
pub fn HowItWorks(report: Option<Result<Report, String>>) -> Element {
    let loaded = report.as_ref().and_then(|r| r.as_ref().ok()).cloned();
    rsx! {
        section { class: "accuracy", id: "accuracy", aria_labelledby: "accuracy-title",
            h2 { id: "accuracy-title", "{words::TITLE}" }
            p { class: "accuracy-lead", "{words::LEAD}" }
            if let Some(line) = loaded.as_ref().and_then(headline) {
                p { class: "accuracy-headline", "{line}" }
            }
            h3 { "{words::USES_HEADING}" }
            ul {
                for item in words::USES {
                    li { "{item}" }
                }
            }
            h3 { "{words::CANT_SEE_HEADING}" }
            ul {
                for item in words::CANT_SEE {
                    li { "{item}" }
                }
            }
            h3 { id: "how-accurate", "{words::ACCURATE_HEADING}" }
            p { "{words::ACCURATE_LEAD}" }
            if let Some(report) = loaded.clone() {
                Record { report: report.clone() }
                if let Some(backtest) = report.backtest.clone() {
                    PastSeasons { backtest, games_line: !headline_is_this_season(&report) }
                }
            } else if let Some(Err(e)) = &report {
                p { class: "status", "The record of past predictions couldn't be loaded. {e}" }
            }
            if let Some(report) = loaded {
                p { class: "model-version", "{words::model_line(&report.model)}" }
            }
        }
    }
}

/// The season's game picks as tables (`words::pick_tables`): one, or the
/// betting line's and Elo's once Elo has enough, with the goal each shows.
fn pick_tables(report: &Report) -> Vec<(String, Goal)> {
    let (line, elo) = (report.source("line"), report.source("elo"));
    words::pick_tables(
        report.games.score(),
        line.map(Goal::score),
        elo.map(Goal::score),
    )
    .into_iter()
    .map(|table| {
        let goal = match table.picks {
            Picks::All => &report.games,
            Picks::Line => line.unwrap_or(&report.games),
            Picks::Elo => elo.unwrap_or(&report.games),
        };
        (table.caption, goal.clone())
    })
    .collect()
}

/// What the site published this season, scored, behind a tap.
#[component]
fn Record(report: Report) -> Element {
    let games = report.games.clone();
    if let Some(error) = &report.error {
        return rsx! {
            h3 { "{words::RECORD_HEADING}" }
            p { class: "status", "{words::unread_line(error)}" }
        };
    }
    let tables = pick_tables(&report);
    let unsplit = (tables.len() > 1)
        .then(|| words::unsplit_line(report.source("unknown").map_or(0, |goal| goal.scored)))
        .flatten();
    rsx! {
        details { class: "fold accuracy-more",
            summary { h3 { "{words::RECORD_HEADING}" } }
            p { "{words::record_line(report.started.as_deref(), report.builds)}" }
            if games.scored > 0 {
                for (caption , goal) in tables {
                    Calibration { key: "{caption}", caption, columns: words::GAME_COLUMNS, goal }
                }
                if let Some(line) = unsplit {
                    p { "{line}" }
                }
                if games.scored < words::FEW_GAMES {
                    p { "{words::FEW_LINE}" }
                }
            } else if games.pending > 0 {
                p { "{words::none_played_line(games.pending)}" }
            }
            if report.playoffs.scored > 0 {
                Calibration {
                    caption: words::PLAYOFFS_CAPTION.to_string(),
                    columns: words::PLAYOFF_COLUMNS,
                    goal: report.playoffs.clone(),
                }
            }
            if report.playoffs.pending > 0 || report.champion.pending > 0 {
                p {
                    "{words::season_waiting_line(report.playoffs.pending, report.champion.pending)}"
                }
            }
            if let Some(line) = words::spans_line(&report.models) {
                p { "{line}" }
            }
        }
    }
}

/// The same model run on past seasons, behind a tap. `games_line` says the
/// game picks' Brier score here when the headline didn't.
#[component]
fn PastSeasons(backtest: Backtest, games_line: bool) -> Element {
    let (from, to) = (backtest.from, backtest.to);
    let lines = words::past_lines(
        backtest.playoffs.score(),
        backtest.champion.score(),
        backtest.games.score(),
        games_line,
    );
    rsx! {
        details { class: "fold accuracy-more",
            summary { h3 { "{words::past_heading(from, to)}" } }
            p { "{words::PAST_LEAD}" }
            Calibration {
                caption: words::past_playoffs_caption(from, to),
                columns: words::PLAYOFF_COLUMNS,
                goal: backtest.playoffs.clone(),
            }
            Calibration {
                caption: words::PAST_GAMES_CAPTION.to_string(),
                columns: words::GAME_COLUMNS,
                goal: backtest.games.clone(),
            }
            for line in lines {
                p { class: "brier", "{line}" }
            }
        }
    }
}

/// What was said against what happened, range by range.
#[component]
fn Calibration(caption: String, columns: Columns, goal: Goal) -> Element {
    rsx! {
        div { class: "calibration-wrap",
            table { class: "calibration",
                caption { "{caption}" }
                thead {
                    tr {
                        th { scope: "col", "{columns.said}" }
                        th { scope: "col", "{columns.unit}" }
                        th { scope: "col", "{columns.average}" }
                        th { scope: "col", "{columns.happened}" }
                    }
                }
                tbody {
                    for bin in goal.bins.iter() {
                        tr { key: "{bin.low}",
                            th { scope: "row", "{words::range(bin.low, bin.high)}" }
                            td { "{bin.count}" }
                            td { "{words::whole(bin.said)}" }
                            td { "{words::whole(bin.happened)}" }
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
        assert!(report.by_source.is_empty());
    }

    #[test]
    fn the_headline_is_this_seasons_game_picks_else_past_seasons() {
        let mut report = report();
        report.games.brier = Some(0.193);
        report.games.base_rate_brier = Some(0.207);
        assert!(
            headline(&report)
                .is_some_and(|line| line.starts_with("Game picks this season: Brier score 0.193"))
        );
        assert!(headline_is_this_season(&report));
        report.games.brier = None;
        assert!(headline(&report).is_some_and(|line| line.starts_with("Game picks, 2005 to ")));
        assert!(!headline_is_this_season(&report));
        report.backtest = None;
        assert_eq!(headline(&report), None);
    }

    #[test]
    fn the_game_picks_split_into_line_and_elo_once_elo_has_enough() {
        let mut report = report();
        assert_eq!(pick_tables(&report).len(), 1);
        let goal = |scored| Goal {
            scored,
            ..report.games.clone()
        };
        report.by_source = vec![
            SourceRecord {
                source: "line".to_string(),
                games: goal(9),
            },
            SourceRecord {
                source: "elo".to_string(),
                games: goal(words::SPLIT_AT - 1),
            },
        ];
        let one = pick_tables(&report);
        assert_eq!(one.len(), 1);
        assert!(one[0].0.starts_with("Our game picks: 12 played"));
        report.by_source[1].games = goal(words::SPLIT_AT);
        let two = pick_tables(&report);
        assert_eq!(
            two.iter().map(|(_, goal)| goal.scored).collect::<Vec<_>>(),
            [9, words::SPLIT_AT]
        );
        assert!(two[0].0.starts_with("Our game picks from the betting line"));
        assert!(two[1].0.starts_with("Our game picks from Elo ratings"));
    }

    #[test]
    fn a_record_the_build_couldnt_read_says_so() {
        assert_eq!(report().error, None);
        let unread = Report::parse(r#"{"model":"m","started":null,"builds":0,"error":"HTTP 503","games":{"scored":0,"pending":0,"brier":null,"base_rate_brier":null,"bins":[]},"playoffs":{"scored":0,"pending":0,"brier":null,"base_rate_brier":null,"bins":[]},"champion":{"scored":0,"pending":0,"brier":null,"base_rate_brier":null,"bins":[]},"backtest":null}"#)
            .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(unread.error.as_deref(), Some("HTTP 503"));
        assert!(!unread.read());
    }
}
