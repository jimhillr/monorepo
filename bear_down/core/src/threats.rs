//! A team's biggest threats (BEAR-030,
//! [the plan](../../docs/plans/2026-12-biggest-threats.md)): the file the
//! deploy writes for each team (`bear_down threats --site`,
//! `/threats/<team>.json`, `docs/rooting-json.md`) and every word the
//! Threats place says about it. The web app (`web/src/threats.rs`) and the
//! prerendered page (`cli/src/places/threats.rs`) both draw from here, so a
//! word change is one edit; each keeps its own markup.
//!
//! The numbers are `bear_down_clinch::swing::rows`: what a rival's wins
//! from here on cost the team, in chance of winning the Super Bowl. They
//! are an estimate, and the place says so in the file's own `basis`.

use serde::{Deserialize, Serialize};

use crate::names::nickname;

/// The file's format.
pub const SCHEMA: &str = "bear-down-threats/1";

/// The smallest total a row is listed with: 0.05 points of title chance,
/// which reads "0.1". Smaller rows are counted in one line.
pub const LISTED_FROM: f64 = 0.0005;

/// Where `team`'s file is served.
#[must_use]
pub fn file_path(team: &str) -> String {
    format!("/threats/{team}.json")
}

/// `/threats/<team>.json`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct File {
    pub schema: String,
    /// The team the list is for, such as `CHI`.
    pub team: String,
    /// When it was worked out, RFC 3339.
    pub built_at: String,
    #[serde(flatten)]
    pub state: State,
}

/// What the file has to say.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum State {
    /// The rivals' rows.
    Open(List),
    /// Too many games are left to work the rows out for every team in the
    /// time a build has: the list opens once this week has been played.
    Early { opens_after_week: u8 },
    /// The regular season is over.
    Over,
    /// The season's games couldn't be read, or the rows couldn't be worked
    /// out from them.
    Unavailable,
}

/// The rows, from the week being played on.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct List {
    pub season: u16,
    /// The week being played.
    pub week: u8,
    /// On what the numbers rest (`swing::BASIS`).
    pub basis: String,
    /// The rival the team itself plays this week, if it plays one of its
    /// conference. That game is in no row.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plays: Option<String>,
    /// Every rival with a game left that isn't against the team, the
    /// biggest total first.
    pub rows: Vec<Row>,
}

/// One rival: what its wins from here on cost the team, in chance of
/// winning the Super Bowl (0.01 is one point), by the kind of line.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Row {
    pub rival: String,
    /// The three lines among division winners.
    pub one_seed: f64,
    /// Winning the division.
    pub division: f64,
    /// The three lines below it, making the playoffs last.
    pub wild_card: f64,
    /// Its game of the week being played, when that isn't against the team.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub game: Option<Game>,
}

/// A rival's game of the week.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Game {
    /// The nflverse game id.
    pub id: String,
    pub away: String,
    pub home: String,
    /// How much of the row is this game.
    pub part: f64,
}

impl File {
    /// The file as JSON text.
    ///
    /// # Errors
    ///
    /// When a number in it isn't finite.
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self).map(|json| json + "\n")
    }

    /// Reads a file.
    ///
    /// # Errors
    ///
    /// When `json` isn't one, in words a page can show.
    pub fn parse(json: &str) -> Result<Self, String> {
        serde_json::from_str(json).map_err(|e| format!("The threats file is not valid: {e}"))
    }
}

impl Row {
    /// The three kinds, in the order the page names them.
    #[must_use]
    pub fn kinds(&self) -> [f64; 3] {
        [self.one_seed, self.division, self.wild_card]
    }

    #[must_use]
    pub fn total(&self) -> f64 {
        self.kinds().iter().sum()
    }

    /// Whether the row is listed by itself.
    #[must_use]
    pub fn listed(&self) -> bool {
        self.total().abs() >= LISTED_FROM
    }

    /// The bar's three parts, each in percent of `most`, the list's biggest
    /// total. A part that helps the team has no width.
    #[must_use]
    pub fn bar(&self, most: f64) -> [f64; 3] {
        self.kinds().map(|part| {
            if most > 0.0 {
                (100.0 * part.max(0.0) / most).min(100.0)
            } else {
                0.0
            }
        })
    }
}

impl List {
    /// The rows listed one by one.
    #[must_use]
    pub fn listed(&self) -> Vec<&Row> {
        self.rows.iter().filter(|row| row.listed()).collect()
    }

    /// The biggest total, which the widest bar stands for.
    #[must_use]
    pub fn most(&self) -> f64 {
        self.rows.iter().map(Row::total).fold(0.0, f64::max)
    }

    /// What a disagreement says the page showed, as a code: the listed
    /// rivals in order (`SF-MIN`), or `none`.
    #[must_use]
    pub fn shown(&self) -> String {
        let order: Vec<&str> = self.listed().iter().map(|row| row.rival.as_str()).collect();
        if order.is_empty() {
            "none".to_string()
        } else {
            order.join("-")
        }
    }

    /// What a disagreement is about, as a code: the team, the season and
    /// the week (`CHI.2026_17.threats`).
    #[must_use]
    pub fn item(&self, team: &str) -> String {
        format!("{team}.{}_{:02}.threats", self.season, self.week)
    }
}

/// The three kinds of line, as the key and the numbers name them.
pub const KINDS: [&str; 3] = ["The 1 seed", "The division", "A wild card"];

/// The same inside a sentence.
const KINDS_IN_A_SENTENCE: [&str; 3] = ["the 1 seed", "the division", "a wild card"];

/// The class of each kind's part of the bar and its square in the key.
pub const KIND_CLASSES: [&str; 3] = ["threat-seed", "threat-division", "threat-wild"];

/// The numbers' fourth line.
pub const THIS_WEEK: &str = "This week's game";

/// What the key is called, for a screen reader.
pub const KEY_LABEL: &str = "What the bar's colors mean";

/// What stands in the place while the file loads.
pub const LOADING: &str = "Loading the list\u{2026}";

/// What the place says when the file can't be loaded.
pub const NOT_LOADED: &str = "The list couldn't be loaded.";

/// What the place says after the regular season.
pub const OVER: &str = "The regular season is over, so no rival has a game left.";

/// What the place says when the rows couldn't be worked out.
pub const UNAVAILABLE: &str =
    "The list couldn't be worked out at the last build. It returns with the next one.";

/// The line that keeps the list apart from the picks.
pub const NOT_A_PICK: &str = "A pick is a side in a game, and those are on Picks. This list is why: whose wins cost the most.";

/// The disagree box's words.
pub const DISAGREE_BUTTON: &str = "Disagree? Tell us why";
pub const DISAGREE_TITLE: &str = "Tell us why";
pub const DISAGREE_PROMPT: &str = "Which rival is too high or too low, and why?";
pub const DISAGREE_INTRO: &str = "Send sends only what is under \u{201c}What Send sends\u{201d}: the team whose list you are on, the week, the order the list showed, and what you write.";

/// The place's heading.
#[must_use]
pub fn heading(team: &str) -> String {
    format!("The {}' biggest threats", nickname(team))
}

/// The sentence under the heading: what the number is.
#[must_use]
pub fn lead(team: &str) -> String {
    format!(
        "What each rival's wins from here on would cost the {}, in points of title chance. A point is 1 chance in 100 of winning the Super Bowl.",
        nickname(team)
    )
}

/// What the place says before the list opens.
#[must_use]
pub fn early(opens_after_week: u8) -> String {
    format!(
        "The list opens after week {opens_after_week}. Before that, too many games are left to work it out for all 32 teams in the time we have."
    )
}

/// A chance as points of title chance with `places` decimals, never "-0.0".
fn points_to(chance: f64, places: usize) -> String {
    let points = 100.0 * chance;
    let text = format!("{points:.places$}");
    if text
        .trim_start_matches('-')
        .chars()
        .all(|c| c == '0' || c == '.')
    {
        text.trim_start_matches('-').to_string()
    } else {
        text
    }
}

/// A row's total, as the list shows it: "3.0".
#[must_use]
pub fn points(chance: f64) -> String {
    points_to(chance, 1)
}

/// A number behind a row: "1.42".
#[must_use]
pub fn points_exact(chance: f64) -> String {
    points_to(chance, 2)
}

/// A row in one sentence, for the fan of `team`.
#[must_use]
pub fn sentence(team: &str, row: &Row) -> String {
    let (nick, rival) = (nickname(team), nickname(&row.rival));
    let total = row.total();
    if total < 0.0 {
        return format!(
            "The {rival}' wins from here on help the {nick}, by {} points of title chance.",
            points(-total)
        );
    }
    let kinds = row.kinds();
    let (most, part) = kinds
        .iter()
        .enumerate()
        .fold((0, f64::MIN), |best, (kind, &part)| {
            if part > best.1 { (kind, part) } else { best }
        });
    let share = if total > 0.0 { part / total } else { 0.0 };
    // "All" only when the numbers behind the row show nothing else.
    let alone = kinds
        .iter()
        .enumerate()
        .all(|(kind, other)| kind == most || other.abs() < 0.000_05);
    let how_much = if alone {
        "all of it"
    } else if share >= 0.9 {
        "nearly all of it"
    } else if share >= 0.5 {
        "most of it"
    } else {
        "the biggest part of it"
    };
    format!(
        "The {rival}' games from here on are worth {} points of the {nick}' title chance, {how_much} for {}.",
        points(total),
        KINDS_IN_A_SENTENCE[most]
    )
}

/// The line under a rival's name: its game of the week and the pick on it,
/// in the words Schedule uses (`pick`), when the game is still to come.
#[must_use]
pub fn game_line(game: &Game, pick: Option<&str>) -> String {
    let matchup = format!("{} at {}", nickname(&game.away), nickname(&game.home));
    match pick {
        Some(pick) => format!("This week: {matchup}. {pick}."),
        None => format!("This week: {matchup}."),
    }
}

/// What a rival's row says when its game this week is against the team.
#[must_use]
pub fn plays_us(team: &str) -> String {
    format!(
        "This week: against the {}. That game is the {}' own, so it's on Picks and not in this row.",
        nickname(team),
        nickname(team)
    )
}

/// The line for the rivals too small to list.
#[must_use]
pub fn rest(count: usize) -> Option<String> {
    match count {
        0 => None,
        1 => Some("1 more rival is under 0.05 points.".to_string()),
        n => Some(format!("{n} more rivals are under 0.05 points each.")),
    }
}

/// What the list says when no row is big enough to list.
#[must_use]
pub fn none_listed(team: &str) -> String {
    format!(
        "No rival's games are worth 0.05 points of the {}' title chance now.",
        nickname(team)
    )
}

/// The rival the team plays this week, when its row isn't listed, so the
/// fan sees why.
#[must_use]
pub fn plays_note(team: &str, rival: &str) -> String {
    format!(
        "The {} aren't in the list: what they can cost the {} is in the game between them, and that one is on Picks.",
        nickname(rival),
        nickname(team)
    )
}

/// When the list was worked out; `moment` is `kickoff::moment_label`'s.
#[must_use]
pub fn built_line(week: u8, moment: &str) -> String {
    format!(
        "Worked out before week {week}'s games, {moment}. It is worked out again each time the site is built."
    )
}

/// The line over the disagree form.
#[must_use]
pub fn disagree_shown(team: &str) -> String {
    format!(
        "You disagree with the order of the {}' threats.",
        nickname(team)
    )
}

/// The disagree box's name, for a screen reader.
#[must_use]
pub fn disagree_label(team: &str) -> String {
    format!("Feedback on the {}' threats", nickname(team))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(rival: &str, kinds: [f64; 3]) -> Row {
        Row {
            rival: rival.to_string(),
            one_seed: kinds[0],
            division: kinds[1],
            wild_card: kinds[2],
            game: None,
        }
    }

    fn list() -> List {
        List {
            season: 2026,
            week: 13,
            basis: "An estimate, not a proof.".to_string(),
            plays: None,
            rows: vec![
                row("SF", [0.061_08, 0.0, 0.000_06]),
                row("MIN", [0.014_21, 0.008_97, 0.001_34]),
                row("LA", [0.000_62, 0.0, 0.002_97]),
                row("CAR", [0.000_01, 0.0, 0.0]),
                row("DAL", [0.0, 0.0, 0.0]),
            ],
        }
    }

    #[test]
    fn a_file_reads_back_as_it_was_written() {
        let open = File {
            schema: SCHEMA.to_string(),
            team: "CHI".to_string(),
            built_at: "2026-12-30T03:00:00Z".to_string(),
            state: State::Open(list()),
        };
        let json = open.to_json().unwrap_or_default();
        assert!(json.contains("\"state\": \"open\""), "{json}");
        assert!(json.contains("\"one_seed\""), "{json}");
        assert_eq!(File::parse(&json), Ok(open.clone()));
        let early = File {
            state: State::Early {
                opens_after_week: 12,
            },
            ..open
        };
        let json = early.to_json().unwrap_or_default();
        assert!(json.contains("\"opens_after_week\": 12"), "{json}");
        assert_eq!(File::parse(&json), Ok(early));
        assert!(File::parse("{}").is_err());
    }

    #[test]
    fn small_rows_are_counted_and_the_rest_listed_in_order() {
        let list = list();
        let listed: Vec<&str> = list.listed().iter().map(|r| r.rival.as_str()).collect();
        assert_eq!(listed, ["SF", "MIN", "LA"]);
        assert_eq!(list.shown(), "SF-MIN-LA");
        assert_eq!(list.item("CHI"), "CHI.2026_13.threats");
        assert_eq!(
            rest(list.rows.len() - listed.len()).as_deref(),
            Some("2 more rivals are under 0.05 points each.")
        );
        assert_eq!(rest(0), None);
        let empty = List {
            rows: Vec::new(),
            ..list
        };
        assert_eq!(empty.shown(), "none");
    }

    #[test]
    fn the_bar_is_in_parts_of_the_biggest_row() {
        let list = list();
        let most = list.most();
        let [seed, division, wild] = list.rows[0].bar(most);
        assert!((seed + division + wild - 100.0).abs() < 1e-9);
        let [seed, division, wild] = list.rows[1].bar(most);
        assert!((seed - 23.24).abs() < 0.01, "{seed}");
        assert!((division - 14.67).abs() < 0.01, "{division}");
        assert!((wild - 2.19).abs() < 0.01, "{wild}");
        // A part that helps has no width, and nothing divides by zero.
        assert_eq!(row("GB", [-0.01, 0.0, 0.02]).bar(0.02)[0], 0.0);
        assert_eq!(row("GB", [0.0, 0.0, 0.0]).bar(0.0), [0.0; 3]);
    }

    #[test]
    fn points_have_one_place_and_never_a_minus_zero() {
        assert_eq!(points(0.029_64), "3.0");
        assert_eq!(points(0.000_79), "0.1");
        assert_eq!(points(-0.000_01), "0.0");
        assert_eq!(points(-0.002), "-0.2");
        assert_eq!(points_exact(0.014_21), "1.42");
        assert_eq!(points_exact(-0.000_001), "0.00");
    }

    #[test]
    fn a_row_is_a_sentence_a_fan_can_be_told() {
        let list = list();
        assert_eq!(
            sentence("CHI", &list.rows[0]),
            "The 49ers' games from here on are worth 6.1 points of the Bears' title chance, nearly all of it for the 1 seed."
        );
        assert_eq!(
            sentence("CHI", &list.rows[1]),
            "The Vikings' games from here on are worth 2.5 points of the Bears' title chance, most of it for the 1 seed."
        );
        assert_eq!(
            sentence("CHI", &row("MIN", [0.0, 0.0, 0.000_79])),
            "The Vikings' games from here on are worth 0.1 points of the Bears' title chance, all of it for a wild card."
        );
        assert_eq!(
            sentence("CHI", &row("DET", [0.004, 0.0046, 0.004])),
            "The Lions' games from here on are worth 1.3 points of the Bears' title chance, the biggest part of it for the division."
        );
        assert_eq!(
            sentence("CHI", &row("GB", [-0.003, 0.0, 0.001])),
            "The Packers' wins from here on help the Bears, by 0.2 points of title chance."
        );
    }

    #[test]
    fn a_rows_game_names_the_pick_in_schedules_words() {
        let game = Game {
            id: "2026_17_PHI_SF".to_string(),
            away: "PHI".to_string(),
            home: "SF".to_string(),
            part: 0.015,
        };
        assert_eq!(
            game_line(&game, Some("Root for the Eagles")),
            "This week: Eagles at 49ers. Root for the Eagles."
        );
        assert_eq!(game_line(&game, None), "This week: Eagles at 49ers.");
        assert!(plays_note("CHI", "DET").starts_with("The Lions aren't in the list"));
        assert_eq!(heading("CHI"), "The Bears' biggest threats");
        assert_eq!(file_path("KC"), "/threats/KC.json");
    }
}
