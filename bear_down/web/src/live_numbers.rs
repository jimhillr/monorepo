//! What each game on now does to the magic numbers (decision 0024, point 5):
//! the guide's own ledgers after either result (`clinch.moves`), read for the
//! score as it stands and for the other way it could go. Each game counts on
//! its own; two results together would need a search, and none runs in the
//! page. Pure logic, tested natively.

use bear_down_core::Team;

use crate::clinch::{Clinch, Move};
use crate::live::{Feed, LiveGame};
use crate::pick_words::{a_win, capitalized};

/// How a game ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Result {
    Home,
    Away,
    Tie,
}

impl Result {
    /// The result if the score holds.
    pub fn of(game: &LiveGame) -> Result {
        match game.home_score.cmp(&game.away_score) {
            std::cmp::Ordering::Greater => Result::Home,
            std::cmp::Ordering::Less => Result::Away,
            std::cmp::Ordering::Equal => Result::Tie,
        }
    }

    /// The wins the score isn't heading for: the team behind's, or, level,
    /// each team's.
    fn others(self) -> &'static [Result] {
        match self {
            Result::Home => &[Result::Away],
            Result::Away => &[Result::Home],
            Result::Tie => &[Result::Away, Result::Home],
        }
    }
}

/// One line for each game on now that moves a magic number, as its score
/// stands: "49ers 17, Chiefs 24: a Chiefs win leaves a magic number
/// of 3 for the NFC No. 1 seed." With the game's id, in the feed's order.
pub fn as_it_stands(
    clinch: &Clinch,
    feed: &Feed,
    team: &str,
    now_ms: f64,
) -> Vec<(String, String)> {
    feed.games
        .iter()
        .filter_map(|game| {
            let score = feed.score(&game.id, now_ms).filter(|score| score.on)?;
            let side = clinch.side(&game.id)?;
            let line = effect(side, game, team, Result::of(game))?;
            Some((game.id.clone(), format!("{}: {line}", score.line)))
        })
        .collect()
}

/// A game on now, gone another way than its score stands.
#[derive(Clone, Debug, PartialEq)]
pub struct WhatIf {
    /// The team that wins it then.
    pub winner: String,
    /// "A Lions win puts the NFC North out of reach.", when it moves a magic
    /// number.
    pub numbers: Option<String>,
}

/// The other ways `id` can go: none unless it is on now with a fresh score.
pub fn what_ifs(
    clinch: Option<&Clinch>,
    feed: &Feed,
    team: &str,
    now_ms: f64,
    id: &str,
) -> Vec<WhatIf> {
    let on = feed.score(id, now_ms).is_some_and(|score| score.on);
    let Some(game) = feed.games.iter().find(|game| on && game.id == id) else {
        return Vec::new();
    };
    let side = clinch.and_then(|clinch| clinch.side(id));
    let others = Result::of(game).others().iter();
    others
        .map(|&result| WhatIf {
            winner: if result == Result::Home {
                &game.home
            } else {
                &game.away
            }
            .clone(),
            numbers: side
                .and_then(|side| effect(side, game, team, result))
                .map(|line| capitalized(&line)),
        })
        .collect()
}

/// "a Bears win clinches the NFC North, and leaves the magic number for the
/// NFC No. 1 seed at 3.", or `None` when the result moves no number: it was
/// not played out, or every result leaves the same.
fn effect(side: &Move, game: &LiveGame, team: &str, result: Result) -> Option<String> {
    let mut after = Vec::new();
    for scenario in &side.scenarios {
        let all = [
            &scenario.if_home_wins,
            &scenario.if_away_wins,
            &scenario.if_tied,
        ];
        let [Some(home), Some(away), Some(tie)] = all else {
            continue;
        };
        if home.value == away.value && home.value == tie.value {
            continue;
        }
        let ledger = match result {
            Result::Home => home,
            Result::Away => away,
            Result::Tie => tie,
        };
        after.extend(goal_name(team, &scenario.goal).map(|goal| (ledger.value.as_str(), goal)));
    }
    let said = does(&after);
    if said.is_empty() {
        return None;
    }
    let what = match result {
        Result::Home => a_win(&game.home),
        Result::Away => a_win(&game.away),
        Result::Tie => "a tie".to_string(),
    };
    Some(format!("{what} {}.", said.join(", and ")))
}

/// What a result does, from each goal's value after it, the goals it does
/// the same to together. A value this page doesn't know says nothing.
fn does(after: &[(&str, String)]) -> Vec<String> {
    let goals = |value: &str| {
        let names: Vec<&str> = after
            .iter()
            .filter(|(after, _)| *after == value)
            .map(|(_, goal)| goal.as_str())
            .collect();
        (!names.is_empty()).then(|| names.join(" and "))
    };
    let mut said = Vec::new();
    said.extend(goals("Clinched").map(|goals| format!("clinches {goals}")));
    said.extend(goals("Out of reach").map(|goals| format!("puts {goals} out of reach")));
    said.extend(goals("Needs help").map(|goals| format!("leaves {goals} needing help")));
    let numbers: Vec<String> = after
        .iter()
        .filter_map(|(value, goal)| {
            let number = value.strip_prefix("Magic number ")?;
            Some(format!("{number} for {goal}"))
        })
        .collect();
    if !numbers.is_empty() {
        said.push(format!(
            "leaves a magic number of {}",
            numbers.join(" and ")
        ));
    }
    said
}

/// The goal in a sentence, as the cards name it (`cli/src/clinch/entry.rs`).
fn goal_name(team: &str, goal: &str) -> Option<String> {
    let team = Team::from_abbr(team)?;
    Some(match goal {
        "playoffs" => "the playoffs".to_string(),
        "division" => format!("the {}", team.division()),
        _ => {
            let seed = goal.strip_prefix("seed_")?;
            format!("the {} No. {seed} seed", team.conference())
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::live;
    use serde_json::{Value, json};

    const FETCHED: &str = "2027-01-03T22:42:10Z";

    fn at(seconds: f64) -> f64 {
        live::rfc3339_ms(FETCHED).unwrap() + seconds * 1000.0
    }

    fn feed(state: &str, away: u16, home: u16) -> Feed {
        let body = json!({
            "format": "bear-down-live/1", "state": "live", "source": "balldontlie",
            "fetched_at": FETCHED, "next_poll_seconds": 15,
            "games": [{
                "id": "2026_17_DET_CHI", "state": state, "away": "DET", "home": "CHI",
                "away_score": away, "home_score": home, "period": 3, "clock": "4:12",
            }],
        });
        Feed::parse(&body.to_string()).unwrap()
    }

    fn after(home: &str, away: &str, tie: &str, goal: &str) -> Value {
        json!({
            "goal": goal, "root_for": "CHI", "by": "numbers",
            "if_home_wins": { "value": home, "rivals": [] },
            "if_away_wins": { "value": away, "rivals": [] },
            "if_tied": { "value": tie, "rivals": [] },
        })
    }

    /// The Lions at the Bears before week 17, as the live guide had it.
    fn clinch(scenarios: &[Value]) -> Clinch {
        serde_json::from_value(json!({
            "goals": [],
            "moves": [{
                "id": "2026_17_DET_CHI", "root_for": "CHI", "decided_by": "rules",
                "line": "", "scenarios": scenarios,
            }],
        }))
        .unwrap()
    }

    fn week_17() -> Clinch {
        clinch(&[
            after("Clinched", "Out of reach", "Magic number 1", "division"),
            after("Magic number 3", "Out of reach", "Magic number 3", "seed_1"),
        ])
    }

    fn line(clinch: &Clinch, feed: &Feed) -> Option<String> {
        let mut lines = as_it_stands(clinch, feed, "CHI", at(8.0));
        assert!(lines.len() <= 1);
        lines.pop().map(|(_, line)| line)
    }

    #[test]
    fn says_what_the_score_as_it_stands_does() {
        let says = |away, home| line(&week_17(), &feed("in_progress", away, home)).unwrap();
        assert_eq!(
            says(10, 17),
            "Lions 10, Bears 17: a Bears win clinches the NFC North, and leaves a magic number of 3 for the NFC No. 1 seed."
        );
        assert_eq!(
            says(20, 17),
            "Lions 20, Bears 17: a Lions win puts the NFC North and the NFC No. 1 seed out of reach."
        );
        assert_eq!(
            says(17, 17),
            "Lions 17, Bears 17: a tie leaves a magic number of 1 for the NFC North and 3 for the NFC No. 1 seed."
        );
    }

    #[test]
    fn says_nothing_of_a_number_no_result_moves() {
        let same = "Magic number 4";
        let one = clinch(&[after(same, same, same, "seed_1")]);
        assert_eq!(line(&one, &feed("in_progress", 10, 17)), None);
        // Strength of victory only: no result was played out.
        let strength = clinch(&[json!({"goal": "seed_1", "root_for": "CHI", "by": "strength"})]);
        assert_eq!(line(&strength, &feed("in_progress", 10, 17)), None);
        // A value or a goal from a newer guide.
        let newer = clinch(&[
            after("Soon", "Out of reach", same, "seed_1"),
            after(same, "Out of reach", same, "bye"),
        ]);
        assert_eq!(line(&newer, &feed("in_progress", 10, 17)), None);
    }

    #[test]
    fn only_a_game_on_now_with_a_fresh_score_counts() {
        let clinch = week_17();
        for state in ["final", "scheduled", "off"] {
            let feed = feed(state, 10, 17);
            assert_eq!(line(&clinch, &feed), None, "{state}");
            let ifs = what_ifs(Some(&clinch), &feed, "CHI", at(8.0), "2026_17_DET_CHI");
            assert_eq!(ifs, [], "{state}");
        }
        let on = feed("halftime", 10, 17);
        assert!(line(&clinch, &on).is_some());
        assert!(as_it_stands(&clinch, &on, "CHI", at(121.0)).is_empty());
        assert!(what_ifs(Some(&clinch), &on, "CHI", at(121.0), "2026_17_DET_CHI").is_empty());
    }

    #[test]
    fn what_if_is_the_team_behind_or_either_when_level() {
        let clinch = week_17();
        let ifs = |away, home| {
            let feed = feed("in_progress", away, home);
            what_ifs(Some(&clinch), &feed, "CHI", at(8.0), "2026_17_DET_CHI")
        };
        let behind = ifs(10, 17);
        assert_eq!(behind.len(), 1);
        assert_eq!(behind[0].winner, "DET");
        assert_eq!(
            behind[0].numbers.as_deref(),
            Some("A Lions win puts the NFC North and the NFC No. 1 seed out of reach.")
        );
        let level: Vec<_> = ifs(17, 17).into_iter().map(|flip| flip.winner).collect();
        assert_eq!(level, ["DET", "CHI"]);
        // Early in a season there are no magic numbers yet.
        let feed = feed("in_progress", 10, 17);
        let early = what_ifs(None, &feed, "CHI", at(8.0), "2026_17_DET_CHI");
        assert_eq!(early[0].numbers, None);
    }
}
