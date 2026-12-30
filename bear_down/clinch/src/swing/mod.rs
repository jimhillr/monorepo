//! What every game is worth to every team in any week,
//! by divide and conquer
//! ([the plan](../../../docs/plans/2026-12-picks-from-week-one.md)).
//!
//! **This isn't a proof, and nothing from it may be called one**: see
//! [`BASIS`]. The Threats place shows its rows by rival, as an estimate
//! (BEAR-030), and no side rests on it.
//!
//! Every game left goes the way of the yearly curve
//! ([`Yearly::season_chance`]), and the sum over all finishes is worked out
//! without walking through them, along the shape of the schedule:
//!
//! 1. [`division`]: a table for each division.
//! 2. [`pair`]: two divisions joined over their 16 games, and carried over
//!    the four loops of same-place games to the other two.
//! 3. [`seeds`]: joined there with the team's own division and the other
//!    one of its pair.
//!
//! The sum is a straight line in each game's chance, so putting "home win
//! less away win" in place of one game, in the one part it belongs to, gives
//! its swing.
//!
//! The team we work out seeds for is compared with each rival on its own,
//! by head to head and conference record. The real rules for ties of three
//! or more, and common games, are the next step toward a proof here.
//! A side rests on [`crate::side`], never on this.

use std::collections::BTreeMap;

use bear_down_core::standings::wild_cards;
use bear_down_core::{Conference, Season, Standings, Team};

use crate::curve::{Form, Site, Yearly};

mod division;
mod league;
mod matrix;
mod pair;
mod parallel;
mod rivals;
#[cfg(test)]
mod rivals_tests;
mod seeds;
#[cfg(test)]
mod tests;

use division::Table;
use league::{Games, Groups, Part};
use seeds::Between;

pub use rivals::{Kind, LINES, Row, Rows, Term, lines, rows, worths};

/// What the numbers rest on. Anything that shows them shows this.
pub const BASIS: &str = "An estimate, not a proof: teams are compared two at a time, and a tie that gets past head to head, division record and conference record counts as a coin toss. So does a game that already ended tied.";

/// The playoff seeds in a conference.
pub const SEEDS: usize = 7;

/// The records a playoff team can end on, from 2 wins to 17.
///
/// No team gets in with fewer. The 12 wins inside a division leave at least
/// 6 to the three teams that don't win it, so one of them has 2 or more.
/// There are three wild cards and four such teams, and the same count gives
/// a division winner at least 3.
const WINS: usize = 16;

/// The wins of a record's place in a table.
const fn wins_at(place: usize) -> usize {
    place + 2
}

/// The most games a team plays against the other conference.
const MOST_OUTSIDE: usize = 5;

/// `code` as digits, each with its own number of values, the last one the
/// fastest.
fn digits<const N: usize>(mut code: usize, radix: [usize; N]) -> [usize; N] {
    let mut digits = [0; N];
    for (digit, radix) in digits.iter_mut().zip(radix).rev() {
        *digit = code % radix;
        code /= radix;
    }
    digits
}

/// Why there are no swings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// The yearly file was fitted for another season.
    AnotherSeason,
    /// The schedule doesn't have the league's shape: a game was never
    /// played, as in 2022, or the season has two wild cards.
    Shape,
    /// Every game has a result.
    NothingLeft,
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Refusal::AnotherSeason => "the yearly win chances are for another season",
            Refusal::Shape => "the schedule doesn't have the league's shape",
            Refusal::NothingLeft => "every game has a result",
        })
    }
}

impl std::error::Error for Refusal {}

/// What one game does to one team's seeds.
#[derive(Debug, Clone, PartialEq)]
pub struct Swing {
    pub team: Team,
    /// The game's id.
    pub game: String,
    pub home: Team,
    pub away: Team,
    /// The chance of each seed, the 1 seed first, if the home team wins less
    /// the chance if the away team does.
    pub seeds: [f64; SEEDS],
}

/// A week's swings.
#[derive(Debug, Clone, PartialEq)]
pub struct Swings {
    pub week: u8,
    /// [`BASIS`].
    pub basis: &'static str,
    /// Each team's chance of each seed now.
    pub chances: BTreeMap<&'static str, [f64; SEEDS]>,
    /// Every game of the week with a team of the team's own conference in
    /// it. A game between two teams of the other conference moves no seed
    /// here: only strength of victory and of schedule could.
    pub games: Vec<Swing>,
}

/// The swings of the games of `season`'s current week that are left, for
/// every team. `last` is last season.
///
/// # Errors
///
/// When the season, the week or the yearly file isn't one this works for.
pub fn swings(
    season: &Season<'_>,
    last: Option<&Season<'_>>,
    yearly: &Yearly,
) -> Result<Swings, Refusal> {
    let (week, games) = season_games(season, last, yearly)?;
    let judged: Vec<usize> = (0..games.0.len())
        .filter(|&index| games.0[index].left && games.0[index].week == week)
        .collect();
    let (chances, games) = work_out(&games, &judged)?;
    Ok(Swings {
        week,
        basis: BASIS,
        chances,
        games,
    })
}

/// The week being played, and every game of `season` with its chance.
fn season_games(
    season: &Season<'_>,
    last: Option<&Season<'_>>,
    yearly: &Yearly,
) -> Result<(u8, Games), Refusal> {
    if !yearly.is_for(season.year) {
        return Err(Refusal::AnotherSeason);
    }
    let week = season
        .regular_season()
        .filter(|game| !game.is_played())
        .map(|game| game.week)
        .min()
        .ok_or(Refusal::NothingLeft)?;
    if wild_cards(season.year) + 4 != SEEDS {
        return Err(Refusal::Shape);
    }
    let now = Standings::from_season(season).map_err(|_| Refusal::Shape)?;
    let last = last.and_then(|last| Standings::from_season(last).ok());
    let form = |team| Form {
        now: now.record(team),
        last: last.as_ref().map(|last| last.record(team)),
    };
    let games = Games::new(season, |home, away, game| {
        let site = if game.neutral_site {
            Site::Neutral
        } else {
            Site::Home
        };
        yearly.season_chance(form(home), form(away), site)
    })?;
    Ok((week, games))
}

type Chances = BTreeMap<&'static str, [f64; SEEDS]>;

/// Every team's chances and what each of the `judged` games does to them.
fn work_out(games: &Games, judged: &[usize]) -> Result<(Chances, Vec<Swing>), Refusal> {
    let mut chances = Chances::new();
    let mut swings = Vec::new();
    let conferences = Conference::ALL.map(|conference| Groups::new(conference, games));
    for groups in conferences {
        let conference = ConferenceWork::new(groups?, games, judged);
        // Each pair of divisions and place is on its own.
        for found in parallel::each(8, |job| conference.teams_at(job / 4, job % 4)) {
            for (team, game, seeds) in found {
                match game.map(|game| &games.0[game]) {
                    None => {
                        chances.insert(team.abbr(), seeds);
                    }
                    Some(game) => swings.push(Swing {
                        team,
                        game: game.id.clone(),
                        home: game.home,
                        away: game.away,
                        seeds,
                    }),
                }
            }
        }
    }
    swings.sort_by(|a, b| (a.team.index(), &a.game).cmp(&(b.team.index(), &b.game)));
    Ok((chances, swings))
}

/// What a sum is worked out with, in place of the season as it stands.
struct Changed<'a> {
    /// The part of the conference that the changed game is in.
    part: Part,
    /// Every game, with the changed one.
    games: &'a Games,
    /// The divisions' tables that changed.
    tables: [Option<&'a Table>; 4],
}

/// A judged game in the conference, with what it changes.
struct Change {
    game: usize,
    part: Part,
    games: Games,
    /// Its division's table, when it is in one.
    table: Option<Table>,
}

impl Change {
    /// `game` with "home win less away win" in its place; `None` when
    /// neither of its teams is in the conference.
    fn swing(groups: &Groups, games: &Games, game: usize) -> Option<Change> {
        let part = groups.part(&games.0[game])?;
        let changed = games.with_swing(game);
        let table = match part {
            Part::Division(division) => Some(Table::new(groups.0[division], &changed)),
            Part::Pair(_) | Part::Loop => None,
        };
        Some(Change {
            game,
            part,
            games: changed,
            table,
        })
    }

    fn changed(&self) -> Changed<'_> {
        let mut tables = [None; 4];
        if let (Part::Division(division), Some(table)) = (self.part, &self.table) {
            tables[division] = Some(table);
        }
        Changed {
            part: self.part,
            games: &self.games,
            tables,
        }
    }
}

/// Everything about a conference that its 16 teams share.
struct ConferenceWork<'a> {
    groups: Groups,
    games: &'a Games,
    tables: [Table; 4],
    changes: Vec<Change>,
}

/// A team's seeds after one game, or as things stand.
type Found = (Team, Option<usize>, [f64; SEEDS]);

impl<'a> ConferenceWork<'a> {
    fn new(groups: Groups, games: &'a Games, judged: &[usize]) -> Self {
        let tables = groups.0.map(|teams| Table::new(teams, games));
        let changes = judged
            .iter()
            .filter_map(|&game| Change::swing(&groups, games, game))
            .collect();
        ConferenceWork {
            groups,
            games,
            tables,
            changes,
        }
    }

    /// The two divisions of the pair `other` joined, for a team at `place`
    /// in the pair they aren't in.
    fn join(&self, other: usize, place: usize, changed: Option<&Changed<'_>>) -> pair::Cells {
        let [first, second] = [other * 2, other * 2 + 1];
        let games = changed.map_or(self.games, |changed| changed.games);
        let table = |division: usize| {
            changed
                .and_then(|changed| changed.tables[division])
                .unwrap_or(&self.tables[division])
        };
        let between = pair::splits(&self.groups.0[first], &self.groups.0[second], games);
        pair::join(table(first), table(second), &between, place)
    }

    /// The same join after `changed`, when it changes anything there.
    fn rejoin(&self, other: usize, place: usize, changed: &Changed<'_>) -> Option<pair::Cells> {
        let touched = changed.part == Part::Pair(other)
            || changed.tables[other * 2].is_some()
            || changed.tables[other * 2 + 1].is_some();
        touched.then(|| self.join(other, place, Some(changed)))
    }

    /// The seeds of the two teams at `place` in the divisions of `pair`,
    /// which share the first join.
    fn teams_at(&self, pair: usize, place: usize) -> Vec<Found> {
        let other = 1 - pair;
        let joined = self.join(other, place, None);
        let sides = [pair * 2, pair * 2 + 1].map(|own| Side::new(self, own, place, &joined));
        let mut found: Vec<Found> = sides
            .iter()
            .map(|side| (side.team(), None, side.seeds()))
            .collect();
        for change in &self.changes {
            let changed = change.changed();
            let rejoined = self.rejoin(other, place, &changed);
            for side in &sides {
                let seeds = side.after(&changed, &joined, rejoined.as_ref());
                found.push((side.team(), Some(change.game), seeds));
            }
        }
        found
    }
}

/// One team, with the parts of its sum that most games leave alone.
struct Side<'a> {
    work: &'a ConferenceWork<'a>,
    own: usize,
    place: usize,
    carried: pair::Cells,
    placed: seeds::Placed,
    between: Between,
}

impl<'a> Side<'a> {
    fn new(work: &'a ConferenceWork<'a>, own: usize, place: usize, joined: &pair::Cells) -> Self {
        let carried = pair::carry(joined, &pair::loops(&work.groups, own, work.games), place);
        Side {
            placed: seeds::place(&carried, &work.tables[own], place),
            between: Between::new(&work.groups, own, place, work.games),
            work,
            own,
            place,
            carried,
        }
    }

    fn team(&self) -> Team {
        self.work.groups.0[self.own][self.place]
    }

    fn seeds(&self) -> [f64; SEEDS] {
        let paired = &self.work.tables[self.own ^ 1];
        seeds::seeds(&self.placed, paired, &self.between)
    }

    /// The seeds after `changed`, with only the steps it touches worked out
    /// again. `joined` is the other pair's join as things stand, and
    /// `rejoined` the same after `changed`, when it changes there.
    fn after(
        &self,
        changed: &Changed<'_>,
        joined: &pair::Cells,
        rejoined: Option<&pair::Cells>,
    ) -> [f64; SEEDS] {
        let work = self.work;
        let table = |division: usize| changed.tables[division].unwrap_or(&work.tables[division]);
        let carried = (rejoined.is_some() || changed.part == Part::Loop).then(|| {
            let loops = pair::loops(&work.groups, self.own, changed.games);
            pair::carry(rejoined.unwrap_or(joined), &loops, self.place)
        });
        let placed = (carried.is_some() || changed.tables[self.own].is_some()).then(|| {
            let carried = carried.as_ref().unwrap_or(&self.carried);
            seeds::place(carried, table(self.own), self.place)
        });
        let between = (changed.part == Part::Pair(self.own / 2))
            .then(|| Between::new(&work.groups, self.own, self.place, changed.games));
        seeds::seeds(
            placed.as_ref().unwrap_or(&self.placed),
            table(self.own ^ 1),
            between.as_ref().unwrap_or(&self.between),
        )
    }
}
