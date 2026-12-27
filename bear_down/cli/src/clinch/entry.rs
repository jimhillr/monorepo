//! The `clinch` section of `rooting.json` (`docs/rooting-json.md`): what the
//! guide's team has settled and what it still needs, in the words the page
//! shows. The app and the prerendered page draw it as it is, so the words
//! are written only here.

use bear_down_core::Team;
use serde::{Deserialize, Serialize};

use super::field::{DIVISION_SEEDS, Field, Goal};
use super::numbers::{MOST_GAMES_LEFT, Needs, State, needs, possible_seeds, state};
use super::week::{Result, Span, scenarios};
use crate::why::{list, nickname};

/// The most rivals named for one goal.
const MOST_RIVALS: usize = 3;

/// The most rivals whose losses a short way to clinch names.
const MOST_LOSERS: usize = 2;

/// The most ways to clinch listed for one goal.
const MOST_WAYS: usize = 3;

/// Lists of results are worked out once a team has this many games left.
const WAYS_FROM: u32 = 3;

/// What a magic number is, shown once under the goals when one is on.
const RULE: &str = "A magic number counts this team's wins plus losses by the toughest rival in the way, in any mix. Beating that rival is both.";

/// Added when a goal has more than one rival to get past.
const RULE_OTHERS: &str = " Other rivals' numbers are no bigger, and have to reach zero too.";

/// The standard definition and its formula, linked beside [`RULE`].
const DEFINITION: &str = "https://en.wikipedia.org/wiki/Magic_number_(sports)";

/// The whole section.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Clinch {
    /// The playoffs, then each seed the team can still finish on by winning
    /// its division, from the least to the most. A seed that needs exactly
    /// what a better one needs is left out.
    pub goals: Vec<GoalEntry>,
    /// This week's games that move a magic number, in schedule order.
    pub helps: Vec<Help>,
    /// What a magic number is, when a goal has one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rule: Option<String>,
    /// Where the definition of a magic number is, whenever `rule` is on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rule_url: Option<String>,
}

/// One goal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GoalEntry {
    /// [`Goal::key`]: `playoffs`, `division` or `seed_1` and so on. A row
    /// that also stands for the playoffs is `playoffs`.
    pub goal: String,
    /// "Playoffs", "Win division (2 seed)", or "1 seed" once the division is
    /// won.
    pub title: String,
    /// `clinched`, `open` or `out`.
    pub state: String,
    /// "Clinched", "Out of reach", "Magic number 3" or "Needs help".
    pub value: String,
    /// The magic number against each rival it is measured by, biggest
    /// first.
    pub rivals: Vec<RivalEntry>,
    /// The worst seed left once it is clinched, or the short way there: "Win
    /// out to clinch."
    pub lines: Vec<String>,
    /// The heading over `ways`.
    pub ways_title: String,
    /// The shortest lists of results that clinch it this week.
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
    let playoffs = needs(field, team, Goal::Playoffs);
    let close = field.games_left(team) <= MOST_GAMES_LEFT;
    let (goals, open) = match playoffs.state {
        State::Out => (vec![bare(&playoffs, "Out of reach", None)], Vec::new()),
        State::Open if !close => return None,
        State::Clinched | State::Open => rows(field, team, playoffs, close),
    };
    let numbered = |entry: &&GoalEntry| !entry.rivals.is_empty();
    let rule = goals.iter().any(|entry| numbered(&entry)).then(|| {
        // Playoff rivals are choices, so only one of them has to be passed.
        let several = goals
            .iter()
            .any(|entry| entry.goal != Goal::Playoffs.key() && entry.rivals.len() > 1);
        let others = if several { RULE_OTHERS } else { "" };
        format!("{RULE}{others}")
    });
    Some(Clinch {
        helps: helps(field, team, &open),
        rule_url: rule.as_ref().map(|_| DEFINITION.to_string()),
        rule,
        goals,
    })
}

/// The rows of a team that is in or can still get in, and the open goals a
/// game this week may count toward.
fn rows(field: &Field, team: Team, playoffs: Needs, close: bool) -> (Vec<GoalEntry>, Vec<Needs>) {
    let in_already = playoffs.state == State::Clinched;
    // The best goal it has clinched is the worst it can finish.
    let floor = field
        .goals()
        .into_iter()
        .rfind(|&goal| in_already && state(field, team, goal) == State::Clinched)
        .map(|goal| goal.seed(field.wild_cards));
    let won = floor.is_some_and(|seed| seed <= DIVISION_SEEDS);
    let mut first = if in_already {
        bare(&playoffs, "Clinched", floor)
    } else {
        entry(field, team, &playoffs, "Playoffs".to_string())
    };
    if won {
        first.title = "Division".to_string();
    }
    if !close {
        return (vec![first], Vec::new());
    }
    let possible = possible_seeds(field, team);
    // A wild card's seed changes little but the opponent, so only the seeds
    // that come with the division have a row.
    let better: Vec<Needs> = (1..=DIVISION_SEEDS)
        .rev()
        .map(|seed| needs(field, team, Goal::seeded(seed, field.wild_cards)))
        .collect();
    let mut rows = vec![first];
    for needs in &better {
        let seed = needs.goal.seed(field.wild_cards);
        if needs.state != State::Open || !possible.contains(&seed) {
            continue;
        }
        let title = if won {
            format!("{seed} seed")
        } else {
            format!("Win division ({seed} seed)")
        };
        let mut row = entry(field, team, needs, title);
        let same = |last: &GoalEntry| (&last.lines, &last.ways) == (&row.lines, &row.ways);
        // The better seed says it all when it takes exactly the same.
        if let Some(last) = rows.pop_if(|last| same(last))
            && last.goal == Goal::Playoffs.key()
        {
            // The app looks the playoffs up by name.
            row.goal = last.goal;
        }
        rows.push(row);
    }
    // A game's card names at most the playoffs, the division and the best
    // seed left.
    let best = better.iter().rposition(|needs| needs.state == State::Open);
    let mut open: Vec<Needs> = vec![playoffs];
    for (index, needs) in better.into_iter().enumerate() {
        if needs.goal == Goal::Division || Some(index) == best {
            open.push(needs);
        }
    }
    open.retain(|needs| needs.state == State::Open);
    (rows, open)
}

/// The goal's name in a sentence.
pub(super) fn title(team: Team, goal: Goal) -> String {
    match goal {
        Goal::Playoffs => "playoffs".to_string(),
        Goal::Division => team.division().to_string(),
        Goal::Seed(seed) => format!("{} No. {seed} seed", team.conference()),
    }
}

/// The playoffs row once there is nothing left to need, with the worst seed
/// the team can finish on.
fn bare(needs: &Needs, value: &str, floor: Option<usize>) -> GoalEntry {
    let line = floor.map(|seed| match seed {
        1 => "The 1 seed.".to_string(),
        _ => format!("At least the {seed} seed."),
    });
    GoalEntry {
        goal: needs.goal.key(),
        title: "Playoffs".to_string(),
        state: match needs.state {
            State::Clinched => "clinched",
            State::Open => "open",
            State::Out => "out",
        }
        .to_string(),
        value: value.to_string(),
        rivals: Vec::new(),
        lines: line.into_iter().collect(),
        ways_title: String::new(),
        ways: Vec::new(),
    }
}

/// The row of a goal still open.
fn entry(field: &Field, team: Team, needs: &Needs, title: String) -> GoalEntry {
    let value = match needs.number() {
        Some(number) => format!("Magic number {number}"),
        None => "Needs help".to_string(),
    };
    let mut entry = GoalEntry {
        title,
        rivals: needs
            .rivals
            .iter()
            .take(MOST_RIVALS)
            .map(|&(rival, number)| RivalEntry {
                team: rival.abbr().to_string(),
                number,
            })
            .collect(),
        lines: vec![route(field, team, needs)],
        ..bare(needs, &value, None)
    };
    if field.games_left(team) <= WAYS_FROM {
        entry.ways = scenarios(field, team, needs.goal, Span::ThisWeek)
            .iter()
            .take(MOST_WAYS)
            .map(|way| way_line(field, team, way))
            .collect();
        if !entry.ways.is_empty() {
            entry.ways_title = "Clinched this week if".to_string();
        }
    }
    entry
}

/// The short way to a goal: "Win out to clinch." or, in the words Jim gave
/// (2026-12-26), "Need 2 SF losses + win out to clinch."
fn route(field: &Field, team: Team, needs: &Needs) -> String {
    let left = field.games_left(team);
    match needs.wins {
        Some(wins) if wins == left => return "Win out to clinch.".to_string(),
        Some(1) => return "Win 1 more to clinch.".to_string(),
        Some(wins) => return format!("Win {wins} of the last {left} to clinch."),
        None => {}
    }
    if needs.help.is_empty() {
        return "Winning out isn't enough.".to_string();
    }
    let own = if left == 0 { "" } else { " + win out" };
    if needs.help.len() > MOST_LOSERS {
        let teams = needs.help.len();
        return format!("Need losses by {teams} teams{own} to clinch.");
    }
    let losses: Vec<String> = needs
        .help
        .iter()
        .map(|&(rival, losses)| {
            let games = if losses == 1 { "loss" } else { "losses" };
            format!("{losses} {} {games}", rival.abbr())
        })
        .collect();
    format!("Need {}{own} to clinch.", losses.join(" + "))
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
fn helps(field: &Field, team: Team, open: &[Needs]) -> Vec<Help> {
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
                    .map(|needs| title(team, needs.goal))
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
