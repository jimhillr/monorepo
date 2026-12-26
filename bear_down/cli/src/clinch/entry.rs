//! The `clinch` section of `rooting.json` (`docs/rooting-json.md`): what the
//! guide's team has settled and what it still needs, in the words the page
//! shows. The app and the prerendered page draw it as it is, so the words
//! are written only here.

use bear_down_core::Team;
use serde::{Deserialize, Serialize};

use super::field::{Field, Goal};
use super::numbers::{MOST_GAMES_LEFT, Needs, State, needs};
use super::week::{Result, Span, scenarios};
use crate::why::{list, nickname};

/// The most rivals named for one goal.
const MOST_RIVALS: usize = 3;

/// The most ways to clinch listed for one goal.
const MOST_WAYS: usize = 3;

/// Lists of results are worked out once a team has this many games left.
const WAYS_FROM: u32 = 3;

/// What a magic number is, shown once under the goals when one is on.
const RULE: &str = "A magic number counts this team's wins plus that rival's losses, in any mix. Beating the rival counts twice.";

/// The whole section.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Clinch {
    /// The division, the No. 1 seed and the playoffs, leaving out a goal
    /// there is nothing certain to say about yet.
    pub goals: Vec<GoalEntry>,
    /// This week's games that move a magic number, in schedule order.
    pub helps: Vec<Help>,
    /// What a magic number is, when a goal has one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rule: Option<String>,
}

/// One goal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GoalEntry {
    /// `division`, `top_seed` or `playoffs`.
    pub goal: String,
    /// "NFC North", "NFC No. 1 seed" or "Playoffs".
    pub title: String,
    /// `clinched`, `open` or `out`.
    pub state: String,
    /// "Clinched", "Out of reach" or "Magic number 3".
    pub value: String,
    /// The magic number against each rival it is measured by, biggest
    /// first.
    pub rivals: Vec<RivalEntry>,
    /// What to know about it, one sentence each.
    pub lines: Vec<String>,
    /// The heading over `ways`.
    pub ways_title: String,
    /// The shortest lists of results that clinch it.
    pub ways: Vec<String>,
}

/// A magic number against one rival.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RivalEntry {
    pub team: String,
    pub number: u32,
}

/// A game this week that moves a magic number.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Help {
    /// The nflverse game id.
    pub id: String,
    /// The team whose win helps.
    pub root_for: String,
    /// "A Lions loss counts toward the NFC North."
    pub line: String,
}

/// `team`'s section, or `None` while nothing is certain or close.
pub fn section(field: &Field, team: Team) -> Option<Clinch> {
    let all: Vec<Needs> = Goal::ALL.map(|goal| needs(field, team, goal)).into();
    let goals: Vec<GoalEntry> = all
        .iter()
        .filter(|needs| worth_showing(field, team, needs))
        .map(|needs| entry(field, team, needs))
        .collect();
    if goals.is_empty() {
        return None;
    }
    let rule = goals
        .iter()
        .any(|goal| !goal.rivals.is_empty())
        .then(|| RULE.to_string());
    Some(Clinch {
        goals,
        helps: helps(field, team, &all),
        rule,
    })
}

/// A goal is shown once it is settled or its number is known. "Out" of the
/// No. 1 seed or the division is only news to a team still in the race, so
/// a team that is out of the playoffs shows that alone.
fn worth_showing(field: &Field, team: Team, needs: &Needs) -> bool {
    match needs.state {
        State::Clinched => true,
        State::Open => field.games_left(team) <= MOST_GAMES_LEFT,
        State::Out => {
            needs.goal == Goal::Playoffs
                || super::search::can_make(
                    field,
                    team,
                    Goal::Playoffs,
                    &super::search::Given::nothing(field),
                )
        }
    }
}

fn title(team: Team, goal: Goal) -> String {
    match goal {
        Goal::Division => team.division().to_string(),
        Goal::TopSeed => format!("{} No. 1 seed", team.conference()),
        Goal::Playoffs => "Playoffs".to_string(),
    }
}

fn entry(field: &Field, team: Team, needs: &Needs) -> GoalEntry {
    let mut entry = GoalEntry {
        goal: needs.goal.key().to_string(),
        title: title(team, needs.goal),
        state: match needs.state {
            State::Clinched => "clinched",
            State::Open => "open",
            State::Out => "out",
        }
        .to_string(),
        value: String::new(),
        rivals: Vec::new(),
        lines: Vec::new(),
        ways_title: String::new(),
        ways: Vec::new(),
    };
    match needs.state {
        State::Clinched => {
            entry.value = "Clinched".to_string();
            return entry;
        }
        State::Out => {
            entry.value = "Out of reach".to_string();
            return entry;
        }
        State::Open => {}
    }
    let number = needs
        .rivals
        .first()
        .map(|&(_, number)| number)
        .or(needs.wins);
    entry.value = number.map_or_else(
        || "Needs help".to_string(),
        |number| format!("Magic number {number}"),
    );
    entry.rivals = needs
        .rivals
        .iter()
        .take(MOST_RIVALS)
        .map(|&(rival, number)| RivalEntry {
            team: rival.abbr().to_string(),
            number,
        })
        .collect();
    if let Some(line) = rivals_line(needs) {
        entry.lines.push(line);
    }
    entry.lines.push(own_line(field, team, needs.wins));
    if field.games_left(team) <= WAYS_FROM {
        let soon = scenarios(field, team, needs.goal, Span::ThisWeek);
        let (title, ways) = if soon.is_empty() {
            (
                "Shortest ways to clinch",
                scenarios(field, team, needs.goal, Span::Season),
            )
        } else {
            ("Clinched this week if", soon)
        };
        if !ways.is_empty() {
            entry.ways_title = title.to_string();
            entry.ways = ways
                .iter()
                .take(MOST_WAYS)
                .map(|way| way_line(field, team, way))
                .collect();
        }
    }
    entry
}

/// "3 against the Lions and 2 against the Vikings; both have to reach zero."
fn rivals_line(needs: &Needs) -> Option<String> {
    let named: Vec<String> = needs
        .rivals
        .iter()
        .take(MOST_RIVALS)
        .map(|&(rival, number)| match needs.goal {
            Goal::Playoffs => format!("the {}", nickname(rival)),
            Goal::Division | Goal::TopSeed => {
                format!("{number} against the {}", nickname(rival))
            }
        })
        .collect();
    if named.is_empty() {
        return None;
    }
    if needs.goal == Goal::Playoffs {
        return Some(match named.as_slice() {
            [one] => format!("Losses by {one} count toward it."),
            _ => format!("Losses by any one of {} count toward it.", list(&named)),
        });
    }
    let more = needs.rivals.len() - named.len();
    let every = match (named.len(), more) {
        (1, 0) => String::new(),
        (2, 0) => "; both have to reach zero".to_string(),
        (_, 0) => "; all have to reach zero".to_string(),
        (_, 1) => ", with 1 more team to stay ahead of; all have to reach zero".to_string(),
        (_, more) => {
            format!(", with {more} more teams to stay ahead of; all have to reach zero")
        }
    };
    Some(format!("It is {}{every}.", list(&named)))
}

/// What the team can do on its own.
fn own_line(field: &Field, team: Team, wins: Option<u32>) -> String {
    let nick = nickname(team);
    let left = field.games_left(team);
    match wins {
        Some(1) if left == 1 => format!("The {nick} clinch by winning their last game."),
        Some(wins) if wins == left => {
            format!("The {nick} clinch by winning out, whatever anyone else does.")
        }
        Some(1) => format!("One more {nick} win clinches it."),
        Some(wins) => format!("Any {wins} more {nick} wins clinch it."),
        None => format!("Winning out isn't enough: the {nick} need help."),
    }
}

/// "Bears beat Lions (week 17) and Vikings lose or tie against Commanders
/// (week 16)."
fn way_line(field: &Field, team: Team, way: &[Result]) -> String {
    let several = way
        .iter()
        .any(|result| Some(field.left[result.game].week) != field.week);
    let results: Vec<String> = way
        .iter()
        .map(|result| {
            let game = &field.left[result.game];
            let (winner, loser) = (nickname(result.winner), game.opponent(result.winner));
            let loser_name = nickname(loser);
            let mut text = match (result.winner == team, result.or_tie) {
                (true, false) => format!("{winner} beat {loser_name}"),
                (true, true) => format!("{winner} beat or tie {loser_name}"),
                (false, false) => format!("{loser_name} lose to {winner}"),
                (false, true) => format!("{loser_name} lose or tie against {winner}"),
            };
            if several {
                text += &format!(" (week {})", game.week);
            }
            text
        })
        .collect();
    format!("{}.", list(&results))
}

/// This week's games between a rival and a team that isn't one, for every
/// goal still open. A game between two rivals helps either way, so it has
/// no side to take.
fn helps(field: &Field, team: Team, all: &[Needs]) -> Vec<Help> {
    let open: Vec<&Needs> = all
        .iter()
        .filter(|needs| needs.state == State::Open)
        .collect();
    field
        .left
        .iter()
        .filter(|game| Some(game.week) == field.week && !game.has(team))
        .filter_map(|game| {
            let sides = [(game.home, game.away), (game.away, game.home)];
            // The goals each side's win helps.
            let helped = sides.map(|(winner, loser)| {
                let rival = |needs: &Needs, team| needs.rivals.iter().any(|&(t, _)| t == team);
                open.iter()
                    .filter(|needs| rival(needs, loser) && !rival(needs, winner))
                    .map(|needs| match needs.goal {
                        Goal::Playoffs => "playoffs".to_string(),
                        goal => title(team, goal),
                    })
                    .collect::<Vec<_>>()
            });
            let ((winner, loser), goals) = match helped {
                [home, away] if away.is_empty() && !home.is_empty() => (sides[0], home),
                [home, away] if home.is_empty() && !away.is_empty() => (sides[1], away),
                _ => return None,
            };
            Some(Help {
                id: game.id.clone(),
                root_for: winner.abbr().to_string(),
                line: format!(
                    "{} {} loss counts toward the {}.",
                    if nickname(loser).starts_with('E') {
                        "An"
                    } else {
                        "A"
                    },
                    nickname(loser),
                    list(&goals)
                ),
            })
        })
        .collect()
}
