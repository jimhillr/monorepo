//! How it works (BEAR-016, decision 0021): every word of the section, for
//! `Accuracy` in `web/src/accuracy.rs` and `cli/src/places/how.rs`, which
//! each draw it from `record.json` (format in `docs/rooting-json.md`, "The
//! record").

/// The section's heading, as in the menu.
pub const TITLE: &str = "How it works";

/// The one sentence under the heading.
pub const LEAD: &str = "We play out the season 100,000 times to see which results help your team.";

/// "What the model uses" and its points.
pub const USES_HEADING: &str = "What the model uses";
pub const USES: [&str; 2] = [
    "Win chances: the betting line when posted (this week, usually next), then Elo ratings moved three quarters toward the lines.",
    "Season odds: 100,000 seasons with those chances, each team better or worse than its rating, NFL tiebreakers and bracket.",
];

/// "What it can't see" and its points.
pub const CANT_SEE_HEADING: &str = "What it can't see";
pub const CANT_SEE: [&str; 3] = [
    "Injuries, rest and weather, beyond what the betting line counts; later weeks see them only through this and next week's lines.",
    "News after the line we read: lines move before kickoff.",
    "Late-season changes, like resting starters once a seed is settled.",
];

/// "How accurate is it?" and the sentence under it.
pub const ACCURATE_HEADING: &str = "How accurate is it?";
pub const ACCURATE_LEAD: &str =
    "A chance, not a promise: a team at 70% still loses about three times in ten.";

/// The record's heading.
pub const RECORD_HEADING: &str = "This season's record";

/// Fewer scored games than this and the section says they are too few to
/// judge by.
pub const FEW_GAMES: usize = 100;

/// What the section says under the game picks while they are fewer than
/// [`FEW_GAMES`].
pub const FEW_LINE: &str = "Too few games to judge yet; the past seasons are the better guide.";

/// Scored Elo-only games needed before the game picks show as two tables,
/// one for chances from the betting line and one for Elo's, since the
/// backtest scores the two very differently (`docs/model-scorecard.md`).
/// Until then one table holds them all.
pub const SPLIT_AT: usize = 30;

/// The playoff odds' table caption.
pub const PLAYOFFS_CAPTION: &str = "Our playoff odds, by what we said at the start of each week.";

/// The past seasons' lead.
pub const PAST_LEAD: &str =
    "The same model on every season, using only what was known before each week.";

/// The past seasons' game table caption.
pub const PAST_GAMES_CAPTION: &str =
    "Game win chances from the betting line, from the favorite's side.";

/// One kind of prediction, scored: the plain values of a `Goal` in
/// `record.json`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Score {
    pub scored: usize,
    pub pending: usize,
    pub brier: Option<f64>,
    pub base_rate_brier: Option<f64>,
}

/// A calibration table's column words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Columns {
    pub said: &'static str,
    pub unit: &'static str,
    pub average: &'static str,
    pub happened: &'static str,
}

/// The columns of a table of game picks.
pub const GAME_COLUMNS: Columns = Columns {
    said: "We said the favorite wins",
    unit: "Games",
    average: "Average said",
    happened: "Favorite won",
};

/// The columns of a table of playoff odds.
pub const PLAYOFF_COLUMNS: Columns = Columns {
    said: "We said a team makes the playoffs",
    unit: "Team-weeks",
    average: "Average said",
    happened: "Made it",
};

/// Which of the record's game picks a table shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Picks {
    /// Every game (`games`).
    All,
    /// Games whose last chance came from the betting line (`by_source`
    /// `line`).
    Line,
    /// Games whose last chance came from Elo, with no line posted yet
    /// (`by_source` `elo`).
    Elo,
}

/// A table of game picks to draw: which picks, under which caption.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PickTable {
    pub picks: Picks,
    pub caption: String,
}

/// The tables the season's game picks show as, given all of them and, from
/// `by_source`, the line's and Elo's: one table until [`SPLIT_AT`] Elo-only
/// games are scored, then a table each for the line and Elo.
pub fn pick_tables(all: Score, line: Option<Score>, elo: Option<Score>) -> Vec<PickTable> {
    match elo {
        Some(elo) if elo.scored >= SPLIT_AT => {
            let line = line.unwrap_or_default();
            let mut tables = Vec::new();
            if line.scored > 0 {
                tables.push(PickTable {
                    picks: Picks::Line,
                    caption: format!("Our game picks from the betting line: {}.", played(line)),
                });
            }
            tables.push(PickTable {
                picks: Picks::Elo,
                caption: format!(
                    "Our game picks from Elo ratings, before a line was posted: {}.",
                    played(elo)
                ),
            });
            tables
        }
        _ => vec![PickTable {
            picks: Picks::All,
            caption: format!("Our game picks: {}.", played(all)),
        }],
    }
}

/// "12 played, 4 still to play".
fn played(score: Score) -> String {
    format!("{} played, {} still to play", score.scored, score.pending)
}

/// What the section says about played games in neither table once the
/// picks are split: those from guides that didn't say where their chance
/// came from (`by_source` `unknown`).
pub fn unsplit_line(unknown_scored: usize) -> Option<String> {
    match unknown_scored {
        0 => None,
        1 => Some(
            "1 played game is in neither table: it was called before we noted where a chance came from.".to_string(),
        ),
        n => Some(format!(
            "{n} played games are in neither table: they were called before we noted where a chance came from."
        )),
    }
}

/// What the section says when games have a chance but none is played.
pub fn none_played_line(pending: usize) -> String {
    format!("None of the {pending} games we've given a chance for has been played yet.")
}

/// When season odds are scored, and how many are waiting.
pub fn season_waiting_line(playoffs_pending: usize, champion_pending: usize) -> String {
    format!(
        "Season odds are scored once settled: playoffs when the field is set ({playoffs_pending} waiting), the Super Bowl once played ({champion_pending} waiting)."
    )
}

/// The model versions the record spans, when more than one.
pub fn spans_line(models: &[String]) -> Option<String> {
    (models.len() > 1).then(|| {
        format!(
            "Spans model versions {}; each prediction keeps the version that made it.",
            models.join(", ")
        )
    })
}

/// The section's last line.
pub fn model_line(model: &str) -> String {
    format!("Model version {model}.")
}

/// The past seasons' heading.
pub fn past_heading(from: u16, to: u16) -> String {
    format!("Tested on {from} to {to}")
}

/// The past seasons' playoff table caption.
pub fn past_playoffs_caption(from: u16, to: u16) -> String {
    format!("Playoff odds, {from} to {to}, at the start of every week.")
}

/// The past seasons' Brier lines: playoff odds, Super Bowl odds, then game
/// win chances when `games_line` (the headline didn't already say it).
pub fn past_lines(playoffs: Score, champion: Score, games: Score, games_line: bool) -> Vec<String> {
    [
        brier_line("Playoff odds", playoffs),
        brier_line("Super Bowl odds", champion),
        brier_line("Game win chances", games).filter(|_| games_line),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// A share as a whole percent, as in "70%".
pub fn whole(share: f64) -> String {
    format!("{:.0}%", share * 100.0)
}

/// A bin's range, as in "60 to 70%".
pub fn range(low: f64, high: f64) -> String {
    format!("{:.0} to {}", low * 100.0, whole(high))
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

/// The record's opening line, from when it started and how many builds it
/// holds.
pub fn record_line(started: Option<&str>, builds: usize) -> String {
    match started {
        None => "We save every build as published, starting now; the record shows once a game we called is played.".to_string(),
        Some(started) => format!(
            "Since {}, every build is saved as published, never rebuilt ({builds} {}). Games are scored on our last chance before kickoff, season odds on each week's start.",
            day(started),
            if builds == 1 { "build" } else { "builds" },
        ),
    }
}

/// What the section says when this build couldn't read the record.
pub fn unread_line(error: &str) -> String {
    format!(
        "The record couldn't be read for this update ({error}). Nothing is lost: it is kept apart and returns with the next update."
    )
}

/// What a Brier score means, beside the bar it has to clear.
pub fn brier_line(what: &str, score: Score) -> Option<String> {
    let brier = score.brier?;
    let base = score.base_rate_brier?;
    let verdict = if brier < base {
        "better than"
    } else {
        "no better than"
    };
    Some(format!(
        "{what}: Brier score {brier:.3}, {verdict} the {base:.3} of always guessing the average (lower is better)."
    ))
}

/// Whether the headline is this season's game picks (`read`: the record
/// was read), so the record below doesn't say it again.
pub fn headline_is_this_season(read: bool, games: Score) -> bool {
    read && brier_line("", games).is_some()
}

/// The one number How it works leads with: this season's game picks once
/// any is scored, else the same model's game picks on past seasons
/// (`past`: from, to and their game picks).
pub fn headline(read: bool, games: Score, past: Option<(u16, u16, Score)>) -> Option<String> {
    if read && let Some(line) = brier_line("Game picks this season", games) {
        return Some(line);
    }
    let (from, to, past) = past?;
    brier_line(&format!("Game picks, {from} to {to}"), past)
}

/// The line about the record for `llms.txt`: how accurate the game picks
/// have been, or `None` before any has been scored.
pub fn llms_line(read: bool, games: Score) -> Option<String> {
    let (brier, base) = (games.brier?, games.base_rate_brier?);
    (games.scored > 0 && read).then(|| {
        let verdict = if brier < base {
            "better than"
        } else {
            "no better than"
        };
        format!(
            "{} of our published game picks have been played; their Brier score is {brier:.3}, {verdict} the {base:.3} of always saying how often the favorite wins (lower is better).",
            games.scored
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn score(scored: usize, pending: usize) -> Score {
        Score {
            scored,
            pending,
            brier: Some(0.21),
            base_rate_brier: Some(0.2216),
        }
    }

    #[test]
    fn ranges_days_and_percents_read_plainly() {
        assert_eq!(range(0.6, 0.7), "60 to 70%");
        assert_eq!(whole(0.667), "67%");
        assert_eq!(day("2026-12-13T06:00:00Z"), "December 13, 2026");
        assert_eq!(day("soon"), "soon");
        assert_eq!(day("2026-13-01"), "2026-13-01");
    }

    #[test]
    fn the_record_line_says_when_it_started_or_that_it_is_starting() {
        assert!(record_line(Some("2026-12-13T06:00:00Z"), 3).starts_with(
            "Since December 13, 2026, every build is saved as published, never rebuilt (3 builds)."
        ));
        assert!(record_line(Some("2026-12-13"), 1).contains("(1 build)"));
        assert!(record_line(None, 0).contains("starting now"));
    }

    #[test]
    fn a_brier_score_is_judged_against_its_base_rate() {
        let mut games = score(12, 0);
        assert_eq!(
            brier_line("Game picks", games).as_deref(),
            Some(
                "Game picks: Brier score 0.210, better than the 0.222 of always guessing the average (lower is better)."
            )
        );
        games.brier = Some(0.23);
        assert!(brier_line("x", games).is_some_and(|line| line.contains("no better than")));
        games.brier = None;
        assert_eq!(brier_line("x", games), None);
    }

    #[test]
    fn the_headline_is_this_seasons_game_picks_else_past_seasons() {
        let mut games = score(12, 4);
        let past = Some((2005, 2025, score(5698, 0)));
        assert!(
            headline(true, games, past)
                .is_some_and(|line| line.starts_with("Game picks this season: Brier score 0.210"))
        );
        assert!(headline_is_this_season(true, games));
        assert!(!headline_is_this_season(false, games));
        assert!(
            headline(false, games, past)
                .is_some_and(|line| line.starts_with("Game picks, 2005 to 2025:"))
        );
        games.brier = None;
        assert!(
            headline(true, games, past).is_some_and(|line| line.starts_with("Game picks, 2005"))
        );
        assert_eq!(headline(true, games, None), None);
    }

    #[test]
    fn the_picks_stay_one_table_until_enough_elo_games_are_scored() {
        let all = score(40, 4);
        let one = pick_tables(all, Some(score(20, 2)), Some(score(SPLIT_AT - 1, 2)));
        assert_eq!(
            one,
            [PickTable {
                picks: Picks::All,
                caption: "Our game picks: 40 played, 4 still to play.".to_string(),
            }]
        );
        assert_eq!(pick_tables(all, None, None).len(), 1);
        let two = pick_tables(all, Some(score(10, 2)), Some(score(SPLIT_AT, 2)));
        assert_eq!(
            two.iter().map(|table| table.picks).collect::<Vec<_>>(),
            [Picks::Line, Picks::Elo]
        );
        assert_eq!(
            two[0].caption,
            "Our game picks from the betting line: 10 played, 2 still to play."
        );
        assert_eq!(
            two[1].caption,
            "Our game picks from Elo ratings, before a line was posted: 30 played, 2 still to play."
        );
        // No scored line game: only Elo's table.
        let elo_only = pick_tables(all, Some(score(0, 3)), Some(score(SPLIT_AT, 0)));
        assert_eq!(
            elo_only.iter().map(|table| table.picks).collect::<Vec<_>>(),
            [Picks::Elo]
        );
    }

    #[test]
    fn games_in_neither_table_are_counted() {
        assert_eq!(unsplit_line(0), None);
        assert!(unsplit_line(1).is_some_and(|line| line.starts_with("1 played game is")));
        assert!(unsplit_line(7).is_some_and(|line| line.starts_with("7 played games are")));
    }

    #[test]
    fn llms_says_how_accurate_the_picks_have_been() {
        let line = llms_line(true, score(12, 4)).unwrap_or_default();
        assert!(line.starts_with("12 of our published game picks have been played"));
        assert!(line.contains("better than the 0.222"));
        assert_eq!(llms_line(false, score(12, 4)), None);
        assert_eq!(llms_line(true, score(0, 4)), None);
    }

    #[test]
    fn the_rest_reads_plainly() {
        assert_eq!(
            none_played_line(4),
            "None of the 4 games we've given a chance for has been played yet."
        );
        assert!(season_waiting_line(64, 3).contains("(64 waiting)"));
        assert_eq!(spans_line(&["a".to_string()]), None);
        assert_eq!(
            spans_line(&["a".to_string(), "b".to_string()]).as_deref(),
            Some("Spans model versions a, b; each prediction keeps the version that made it.")
        );
        assert_eq!(model_line("2026-12-14"), "Model version 2026-12-14.");
        assert_eq!(past_heading(2005, 2025), "Tested on 2005 to 2025");
        let lines = past_lines(score(1, 0), score(1, 0), score(1, 0), false);
        assert_eq!(lines.len(), 2);
        assert_eq!(
            past_lines(score(1, 0), score(1, 0), score(1, 0), true).len(),
            3
        );
    }
}
