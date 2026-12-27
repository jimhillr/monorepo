//! The side each of this week's games has by the rules alone (decision
//! 0025), in the words its card shows. Which side, and why, comes from
//! `bear_down_clinch::moves`; nothing here is an estimate.

use bear_down_clinch::ledger::in_reach;
use bear_down_clinch::moves::{By, DecidedBy, Side, moves as played_out};
use bear_down_clinch::{Field, Needs, State};
use bear_down_core::Team;
use serde::{Deserialize, Serialize};

use super::entry::{RivalEntry, title};
use crate::why::{list, nickname};

/// A game this week that has a side.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Move {
    /// The nflverse game id.
    pub id: String,
    /// The team whose win helps.
    pub root_for: String,
    /// `rules` when every goal it moves agrees, `most_scenarios`, `reward` or
    /// `safety` when they don't, `strength` when it moves strength of victory
    /// only.
    pub decided_by: String,
    /// "A Lions loss counts toward the NFC North."
    pub line: String,
    /// The goal on the other side, when there is one, and why the pick went
    /// against it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// Each goal's side, from the nearest goal to the highest.
    pub scenarios: Vec<Scenario>,
}

/// One goal's side in a game.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Scenario {
    /// `Goal::key`, as in the goals' rows.
    pub goal: String,
    pub root_for: String,
    /// `numbers`, or `strength` for strength of victory only.
    pub by: String,
    /// What the goal still needs after each result; missing for `strength`
    /// and with four games left, when results aren't played out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub if_home_wins: Option<Ledger>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub if_away_wins: Option<Ledger>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub if_tied: Option<Ledger>,
}

/// What a goal still needs once one result is final.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ledger {
    /// "Clinched", "Magic number 2", "Needs help" or "Out of reach".
    pub value: String,
    /// The numbers against the two teams playing, where they have one.
    pub rivals: Vec<RivalEntry>,
}

/// A game that counts toward a magic number, as pages before `moves` read
/// it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Help {
    pub id: String,
    pub root_for: String,
    pub line: String,
}

impl Move {
    /// Whether it counts toward a magic number, and not only toward strength
    /// of victory.
    pub fn counts(&self) -> bool {
        self.decided_by != "strength"
    }

    pub fn help(&self) -> Option<Help> {
        self.counts().then(|| Help {
            id: self.id.clone(),
            root_for: self.root_for.clone(),
            line: self.line.clone(),
        })
    }
}

/// `team`'s moves this week, given what it needs for each goal still `open`.
pub(super) fn moves(field: &Field, team: Team, open: &[Needs]) -> Vec<Move> {
    played_out(field, team, open)
        .into_iter()
        .map(|found| {
            let game = &field.left[found.game];
            let words = Words {
                team,
                pick: found.root_for,
                loser: game.opponent(found.root_for),
                sides: &found.sides,
            };
            let scenarios = found.sides.iter().map(|side| {
                let after = |result: usize| {
                    let needs = found.after[result].iter().find(|n| n.goal == side.goal)?;
                    (side.by == By::Ledger).then(|| Ledger {
                        value: value(needs),
                        rivals: needs
                            .rivals
                            .iter()
                            .filter(|&&(rival, _)| game.has(rival))
                            .map(|&(rival, number)| RivalEntry {
                                team: rival.abbr().to_string(),
                                number,
                            })
                            .collect(),
                    })
                };
                Scenario {
                    goal: side.goal.key(),
                    root_for: side.root_for.abbr().to_string(),
                    by: match side.by {
                        By::Ledger => "numbers",
                        By::Strength(_) => "strength",
                    }
                    .to_string(),
                    if_home_wins: after(0),
                    if_away_wins: after(1),
                    if_tied: after(2),
                }
            });
            Move {
                id: game.id.clone(),
                root_for: found.root_for.abbr().to_string(),
                decided_by: match found.decided_by {
                    DecidedBy::Rules => "rules",
                    DecidedBy::MostScenarios => "most_scenarios",
                    DecidedBy::Reward => "reward",
                    DecidedBy::Safety => "safety",
                    DecidedBy::Strength => "strength",
                }
                .to_string(),
                line: words.line(),
                note: words.note(found.decided_by, open),
                scenarios: scenarios.collect(),
            }
        })
        .collect()
}

/// A goal's row value: "Clinched", "Magic number 2", "Needs help".
fn value(needs: &Needs) -> String {
    match (needs.state, needs.number()) {
        (State::Clinched, _) => "Clinched".to_string(),
        (State::Out, _) => "Out of reach".to_string(),
        (State::Open, Some(number)) => format!("Magic number {number}"),
        (State::Open, None) => "Needs help".to_string(),
    }
}

/// What a card says about one game.
struct Words<'a> {
    team: Team,
    pick: Team,
    loser: Team,
    sides: &'a [Side],
}

impl Words<'_> {
    /// "the NFC North and NFC No. 1 seed", each goal once.
    fn goals(&self, keep: impl Fn(&Side) -> bool) -> Option<String> {
        let mut names: Vec<String> = Vec::new();
        for side in self.sides.iter().filter(|side| keep(side)) {
            let name = title(self.team, side.goal);
            if !names.contains(&name) {
                names.push(name);
            }
        }
        (!names.is_empty()).then(|| format!("the {}", list(&names)))
    }

    /// Why the pick helps.
    fn line(&self) -> String {
        let ours = |side: &Side| side.by == By::Ledger && side.root_for == self.pick;
        // The team's own win, or the other team's loss.
        let (result, against) = if self.pick == self.team {
            (win(self.pick), format!("{} loss", with_article(self.pick)))
        } else {
            (
                format!("{} loss", with_article(self.loser)),
                win(self.loser),
            )
        };
        let mut lines = Vec::new();
        for tie in [true, false] {
            let or_tie = if tie { " or a tie" } else { "" };
            let clinched = self.goals(|side| ours(side) && side.clinches && side.or_tie == tie);
            if let Some(goals) = clinched {
                lines.push(format!("{result}{or_tie} clinches {goals}."));
            }
        }
        for tie in [true, false] {
            let or_tie = if tie { " or a tie" } else { "" };
            let counted = self.goals(|side| ours(side) && !side.clinches && side.or_tie == tie);
            if let Some(goals) = counted {
                lines.push(format!("{result}{or_tie} counts toward {goals}."));
            }
        }
        if let Some(goals) = self.goals(|side| ours(side) && side.or_out) {
            lines.push(format!("{against} would put {goals} out of reach."));
        }
        if lines.is_empty() {
            lines.extend(self.strength(self.pick));
        }
        lines.join(" ")
    }

    /// "A Saints win raises the Bears' strength of victory against the 49ers,
    /// a tiebreaker for the NFC No. 1 seed."
    fn strength(&self, winner: Team) -> Option<String> {
        let (rival, goal) = self.sides.iter().find_map(|side| match side.by {
            By::Strength(rival) if side.root_for == winner => Some((rival, side.goal)),
            _ => None,
        })?;
        Some(format!(
            "{} raises the {}' strength of victory against the {}, a tiebreaker for the {}.",
            win(winner),
            nickname(self.team),
            nickname(rival),
            title(self.team, goal)
        ))
    }

    /// What is on the other side.
    fn note(&self, decided_by: DecidedBy, open: &[Needs]) -> Option<String> {
        let other = nickname(self.loser);
        let against = |side: &Side| side.by == By::Ledger && side.root_for == self.loser;
        let Some(goals) = self.goals(against) else {
            if decided_by == DecidedBy::Strength {
                return None;
            }
            return self
                .strength(self.loser)
                .map(|line| format!("On the other side: {}", lower(&line)));
        };
        let ours = self.goals(|side| side.by == By::Ledger && side.root_for == self.pick);
        let ours = ours.unwrap_or_default();
        let reason = match decided_by {
            DecidedBy::MostScenarios => "More goals are on this side.".to_string(),
            DecidedBy::Reward => format!(
                "But {ours} is in reach, and {goals} stays in the {}' own hands.",
                nickname(self.team)
            ),
            _ => {
                // The higher goal is on the other side; say if it is far.
                let far = self.sides.iter().filter(|side| against(side)).any(|side| {
                    let needs = open.iter().find(|needs| needs.goal == side.goal);
                    needs.is_some_and(|needs| !in_reach(needs))
                });
                let first = format!("{} first.", capital(&format!("{ours} comes")));
                if far {
                    format!("That needs a lot of help, so {}", lower(&first))
                } else {
                    first
                }
            }
        };
        Some(format!("For {goals}, root for the {other}. {reason}"))
    }
}

fn win(team: Team) -> String {
    format!("{} win", with_article(team))
}

/// "A Lions", "An Eagles".
fn with_article(team: Team) -> String {
    let name = nickname(team);
    let article = if name.starts_with('E') { "An" } else { "A" };
    format!("{article} {name}")
}

fn lower(line: &str) -> String {
    let mut chars = line.chars();
    let first = chars.next().map(|c| c.to_ascii_lowercase());
    first.into_iter().chain(chars).collect()
}

fn capital(line: &str) -> String {
    let mut chars = line.chars();
    let first = chars.next().map(|c| c.to_ascii_uppercase());
    first.into_iter().chain(chars).collect()
}
