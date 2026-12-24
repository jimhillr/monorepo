//! "We said then" on a past week (BEAR-016,
//! [archive plan](../../docs/plans/2026-11-archive.md)): a past week's guide
//! is rebuilt with today's model, so beside it the page shows what the
//! site published that week, from the record: the team's season odds and
//! each game's win chance, with the model version that made them. The
//! deploy writes `archive/published.json` (`bear_down record score
//! --published`); its format is in `docs/rooting-json.md`, "The archive".
//! Weeks from before the record started aren't in it and keep the note
//! alone.

use std::collections::BTreeMap;

use bear_down_core::kickoff::moment_label;
use dioxus::prelude::*;
use serde::Deserialize;

use crate::data::{ArchiveWeek, percent};
use crate::teams::nickname;

/// `archive/published.json`.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Published {
    pub weeks: Vec<Week>,
}

/// What the site published for one week.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Week {
    pub season: u16,
    pub week: u8,
    pub published_at: String,
    pub model: Option<String>,
    pub teams: BTreeMap<String, SeasonOdds>,
    pub games: Vec<Game>,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
pub struct SeasonOdds {
    pub playoffs: f64,
    pub champion: f64,
}

/// A game's last published win chance before it was played.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Game {
    pub id: String,
    pub away: String,
    pub home: String,
    pub home_win_probability: f64,
    pub model: Option<String>,
}

impl Published {
    pub fn parse(json: &str) -> Result<Self, String> {
        serde_json::from_str(json).map_err(|e| format!("archive/published.json is not valid: {e}"))
    }

    /// What the site published for `week`, or `None` from before the
    /// record started.
    pub fn week(&self, week: ArchiveWeek) -> Option<&Week> {
        self.weeks
            .iter()
            .find(|w| w.season == week.season && w.week == week.week)
    }
}

/// A model version for a reader: "model 2026-12-05", or "an unnamed
/// model" for guides that named none.
fn model_name(model: Option<&str>) -> String {
    model.map_or_else(|| "an unnamed model".to_string(), |m| format!("model {m}"))
}

impl Week {
    /// "Published Tue, Dec 8 · 1:00 AM ET by model 2026-12-05."
    pub fn stamp(&self) -> String {
        format!(
            "Published {} by {}.",
            moment_label(&self.published_at),
            model_name(self.model.as_deref())
        )
    }

    /// "Bears: 41% to make the playoffs, 3.1% to win the Super Bowl.", or
    /// `None` if the build had no odds for `team`.
    pub fn team_line(&self, team: &str) -> Option<String> {
        let odds = self.teams.get(team)?;
        Some(format!(
            "{}: {} to make the playoffs, {} to win the Super Bowl.",
            nickname(team),
            percent(odds.playoffs),
            percent(odds.champion)
        ))
    }

    /// Each game from the favorite's side, "Packers 62% to beat the
    /// Bears", naming the model when a later build's differs from the
    /// week's.
    pub fn game_lines(&self) -> Vec<String> {
        self.games
            .iter()
            .map(|game| {
                let (favorite, other, chance) = if game.home_win_probability >= 0.5 {
                    (&game.home, &game.away, game.home_win_probability)
                } else {
                    (&game.away, &game.home, 1.0 - game.home_win_probability)
                };
                let model = if game.model == self.model {
                    String::new()
                } else {
                    format!(" ({})", model_name(game.model.as_deref()))
                };
                format!(
                    "{} {} to beat the {}{model}",
                    nickname(favorite),
                    percent(chance),
                    nickname(other)
                )
            })
            .collect()
    }
}

/// The note above a past week's guide, with what the page said then once
/// `archive/published.json` has loaded.
#[component]
pub fn ArchivedNote(week: ArchiveWeek, team: String) -> Element {
    let published = use_resource(|| async {
        crate::fetch_text("/archive/published.json")
            .await
            .and_then(|text| Published::parse(&text))
    });
    let published = published
        .read()
        .as_ref()
        .and_then(|p| p.as_ref().ok())
        .cloned();
    rsx! {
        Note { week, team, published }
    }
}

/// The note's words: the guide is rebuilt with today's model, and, when the
/// record has the week, what the page said then. `published` is `None`
/// until the record loads, and stays so without one.
#[component]
pub fn Note(week: ArchiveWeek, team: String, published: Option<Published>) -> Element {
    let label = week.label();
    let said = published.as_ref().and_then(|p| p.week(week)).cloned();
    rsx! {
        div { class: "archived-text",
            p {
                "You're looking at {label}, rebuilt with today's model from the results known before that week. It can differ a little from what this page showed then."
            }
            if let Some(said) = said {
                div { class: "said-then",
                    p {
                        strong { "We said then: " }
                        if let Some(line) = said.team_line(&team) {
                            "{line} "
                        }
                        span { class: "said-then-stamp", "{said.stamp()}" }
                    }
                    if !said.games.is_empty() {
                        details {
                            summary { "Each game's win chance then ({said.games.len()})" }
                            ul {
                                for line in said.game_lines() {
                                    li { "{line}" }
                                }
                            }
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

    const SAMPLE: &str = r#"{"weeks":[{"season":2026,"week":14,"published_at":"2026-12-08T06:00:00Z","model":"2026-12-05",
        "teams":{"CHI":{"playoffs":0.41,"champion":0.031},"GB":{"playoffs":0.8,"champion":0.1}},
        "games":[{"id":"a","away":"CHI","home":"GB","home_win_probability":0.62,"odds_source":"line","published_at":"2026-12-08T06:00:00Z","model":"2026-12-05"},
                 {"id":"b","away":"DET","home":"MIN","home_win_probability":0.3,"odds_source":"elo","published_at":"2026-12-11T06:00:00Z","model":"2026-12-10"}]}]}"#;

    fn sample() -> Published {
        Published::parse(SAMPLE).unwrap_or_else(|e| panic!("{e}"))
    }

    #[test]
    fn a_recorded_week_says_what_the_page_said_then() {
        let published = sample();
        let week = published
            .week(ArchiveWeek {
                season: 2026,
                week: 14,
            })
            .unwrap_or_else(|| panic!("week 14 is recorded"));
        assert_eq!(
            week.team_line("CHI").as_deref(),
            Some("Bears: 41% to make the playoffs, 3.1% to win the Super Bowl.")
        );
        assert_eq!(week.team_line("XYZ"), None);
        assert_eq!(
            week.stamp(),
            "Published Tue, Dec 8 · 1:00 AM ET by model 2026-12-05."
        );
        assert_eq!(
            week.game_lines(),
            [
                "Packers 62% to beat the Bears",
                "Lions 70% to beat the Vikings (model 2026-12-10)",
            ]
        );
    }

    #[test]
    fn weeks_before_the_record_have_nothing_to_show() {
        let week = ArchiveWeek {
            season: 2026,
            week: 13,
        };
        assert_eq!(sample().week(week), None);
        assert!(Published::parse("<!doctype html>").is_err());
        let empty = Published::parse(r#"{"weeks":[]}"#).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(empty.week(week), None);
    }
}
