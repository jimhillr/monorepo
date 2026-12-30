//! A row for each rival of a team: what the rival's wins from here on cost
//! the team at each line between two seeds
//! ([the plan](../../../docs/plans/2026-12-biggest-threats.md)).
//!
//! **An estimate, like everything in [`super`]**: see [`BASIS`]. No page
//! reads it, and no side rests on it.
//!
//! A game that the team doesn't play in moves its seed only in a finish
//! where one of the game's two teams ends **next to** it: in its conference
//! and, the game left out, level with it or one win short
//! ([the lemma](../../../docs/plans/2026-12-picks-from-week-one.md#a-game-counts-only-where-a-team-ends-next-to-ours)).
//! So the game's swing splits three ways with nothing left over: the
//! finishes where only the home team ends next to ours, only the away team,
//! or both. The first two are **the parts** of the game's two teams, and the
//! third is **the game between them**. A rival's row is the sum of its
//! parts over its games left.
//!
//! How it is added up. A team of the game ends next to ours when it wins
//! the game and ends level or one win ahead, or loses it and ends level or
//! one win short. A division's table can keep only those finishes of one of
//! its teams ([`Kept`]), which gives the swing over the finishes where that
//! team is next to ours: its **near** swing. With nothing outside the three
//! kinds:
//!
//! - only the home team is the swing less the away team's near swing;
//! - only the away team is the swing less the home team's near swing;
//! - both is the two near swings less the swing.
//!
//! Nothing is played out at random, and no week number is in it.

use std::collections::BTreeMap;

use bear_down_core::{Season, Team};

use super::division::{Kept, Table};
use super::league::{Game, Games, Groups, Part as Where};
use super::{BASIS, Change, Changed, ConferenceWork, Refusal, SEEDS, Side, pair, parallel};
use crate::curve::{Yearly, logistic};
use crate::side::worth::{Polynomial, roads};

/// The lines between two seeds: the 1 seed over the 2 seed first, and making
/// the playoffs last.
pub const LINES: usize = SEEDS;

/// The team's chance of ending on the good side of each line, from its
/// chance of each seed.
#[must_use]
pub fn lines(seeds: [f64; SEEDS]) -> [f64; LINES] {
    let mut sum = 0.0;
    seeds.map(|seed| {
        sum += seed;
        sum
    })
}

/// What each line is worth in title chance: what the better of its two
/// seeds is worth more than the other in the league's bracket between equal
/// teams (axiom 1), with the home team winning as often as on the curve.
#[must_use]
pub fn worths(yearly: &Yearly) -> [f64; LINES] {
    let home = logistic(yearly.curve.home_edge);
    // A road is twice the chance of the title, in powers of the home rate.
    #[allow(clippy::cast_precision_loss, reason = "the coefficients are small")]
    let title = |road: &Polynomial| {
        road.iter()
            .rev()
            .fold(0.0, |sum, &coefficient| sum * home + coefficient as f64)
            / 2.0
    };
    let seeds: Vec<f64> = roads(SEEDS).iter().map(title).collect();
    std::array::from_fn(|line| {
        let better = seeds.get(line).copied().unwrap_or(0.0);
        better - seeds.get(line + 1).copied().unwrap_or(0.0)
    })
}

/// The three kinds of line a fan is told about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// The three lines among division winners.
    TopSeed,
    /// Winning the division: the 4 seed over the 5 seed.
    Division,
    /// The three lines below it, the playoffs last.
    WildCard,
}

impl Kind {
    pub const ALL: [Kind; 3] = [Kind::TopSeed, Kind::Division, Kind::WildCard];

    /// The lines of this kind, counted from 0.
    #[must_use]
    pub fn lines(self) -> std::ops::Range<usize> {
        match self {
            Kind::TopSeed => 0..3,
            Kind::Division => 3..4,
            Kind::WildCard => 4..LINES,
        }
    }
}

/// One game left that the team doesn't play in, with a team of its
/// conference in it, split by which of the two ends next to the team.
#[derive(Debug, Clone, PartialEq)]
pub struct Term {
    /// The game's id.
    pub game: String,
    pub week: u8,
    pub home: Team,
    pub away: Team,
    /// The team's chance at each line if the home team wins less the chance
    /// if the away team does.
    pub swing: [f64; LINES],
    /// What the home team's win costs the team at each line, rather than its
    /// loss, over the finishes where only the home team ends next to it.
    pub home_part: [f64; LINES],
    /// The same for the away team.
    pub away_part: [f64; LINES],
    /// The swing over the finishes where both end next to the team.
    pub between: [f64; LINES],
}

impl Term {
    /// `rival`'s part of the game; `None` when it doesn't play in it.
    #[must_use]
    pub fn part_of(&self, rival: Team) -> Option<&[f64; LINES]> {
        if self.home == rival {
            Some(&self.home_part)
        } else if self.away == rival {
            Some(&self.away_part)
        } else {
            None
        }
    }
}

/// A rival's row.
#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub rival: Team,
    /// The sum of the rival's parts over its games left, a cell for each
    /// line: what its wins cost the team's chance there.
    pub lines: [f64; LINES],
    /// The same in title chance: each cell times its line's worth.
    pub worth: [f64; LINES],
    /// Its part of its game of the week being played, if it has one that
    /// isn't against the team.
    pub this_week: Option<[f64; LINES]>,
}

impl Row {
    /// The row in title chance.
    #[must_use]
    pub fn total(&self) -> f64 {
        self.worth.iter().sum()
    }

    /// How much of the total is one kind of line.
    #[must_use]
    pub fn of(&self, kind: Kind) -> f64 {
        self.worth[kind.lines()].iter().sum()
    }
}

/// A team's rivals.
#[derive(Debug, Clone, PartialEq)]
pub struct Rows {
    pub team: Team,
    /// The week being played.
    pub week: u8,
    /// [`BASIS`].
    pub basis: &'static str,
    /// What each line is worth in title chance.
    pub worths: [f64; LINES],
    /// The team's chance at each line now.
    pub chances: [f64; LINES],
    /// Every rival of the team's conference with a game left that isn't
    /// against the team, the biggest total first.
    pub rows: Vec<Row>,
    /// The games the rows are sums of, in the schedule's order.
    pub games: Vec<Term>,
}

/// The rows of `team`'s rivals in `season`, from the week being played on.
/// `last` is last season.
///
/// # Errors
///
/// When the season, the week or the yearly file isn't one this works for.
pub fn rows(
    season: &Season<'_>,
    last: Option<&Season<'_>>,
    yearly: &Yearly,
    team: Team,
) -> Result<Rows, Refusal> {
    let (week, games) = super::season_games(season, last, yearly)?;
    let (chances, terms) = terms(&games, team)?;
    let worths = worths(yearly);
    let rivals = team.conference().teams().filter(|&rival| rival != team);
    let mut rows: Vec<Row> = rivals
        .filter_map(|rival| row(rival, &terms, week, &worths))
        .collect();
    rows.sort_by(|a, b| {
        let order = b.total().total_cmp(&a.total());
        order.then(a.rival.index().cmp(&b.rival.index()))
    });
    Ok(Rows {
        team,
        week,
        basis: BASIS,
        worths,
        chances,
        rows,
        games: terms,
    })
}

/// `rival`'s row; `None` when it has no game among `terms`.
fn row(rival: Team, terms: &[Term], week: u8, worths: &[f64; LINES]) -> Option<Row> {
    let mut lines = [0.0; LINES];
    let mut this_week = None;
    let mut any = false;
    for term in terms {
        let Some(part) = term.part_of(rival) else {
            continue;
        };
        any = true;
        add(&mut lines, part, 1.0);
        if term.week == week {
            this_week = Some(*part);
        }
    }
    any.then(|| Row {
        rival,
        lines,
        worth: std::array::from_fn(|line| lines[line] * worths[line]),
        this_week,
    })
}

fn add(sum: &mut [f64; LINES], more: &[f64; LINES], times: f64) {
    for (sum, more) in sum.iter_mut().zip(more) {
        *sum += times * more;
    }
}

/// The finishes where a team is next to ours after it `won` or lost a game:
/// on our wins or one more after a win, on our wins or one fewer after a
/// loss.
fn kept(place: usize, won: bool) -> Kept {
    let from = if won { 0 } else { -1 };
    Kept {
        place,
        from,
        to: from + 1,
    }
}

/// A game's swing over the finishes where one of its teams ends next to
/// ours, by the game and that team's place in [`Team::all`].
type NearSwings = BTreeMap<(usize, usize), [f64; SEEDS]>;

/// The team's chance at each line now, and every game left that it doesn't
/// play in, split.
pub(super) fn terms(games: &Games, team: Team) -> Result<([f64; LINES], Vec<Term>), Refusal> {
    let groups = Groups::new(team.conference(), games)?;
    let (own, place) = groups.find(team).ok_or(Refusal::Shape)?;
    let work = ConferenceWork::new(groups, games, &[]);
    let joined = work.join(1 - own / 2, place, None);
    let side = Side::new(&work, own, place, &joined);
    let sums = Sums {
        work: &work,
        side: &side,
        joined: &joined,
    };
    let open: Vec<usize> = (0..games.0.len())
        .filter(|&index| {
            let game = &games.0[index];
            game.left && game.home != team && game.away != team
        })
        .filter(|&index| work.groups.part(&games.0[index]).is_some())
        .collect();
    let swings = sums.swings(&open);
    let near = sums.near(&open);
    let terms = open
        .iter()
        .zip(swings)
        .map(|(&index, swing)| sums.term(index, lines(swing), &near))
        .collect();
    Ok((lines(side.seeds()), terms))
}

/// One team's sums.
struct Sums<'a> {
    work: &'a ConferenceWork<'a>,
    side: &'a Side<'a>,
    /// The other pair's join as things stand.
    joined: &'a pair::Cells,
}

impl Sums<'_> {
    fn seeds(&self, changed: &Changed<'_>) -> [f64; SEEDS] {
        let other = 1 - self.side.own / 2;
        let rejoined = self.work.rejoin(other, self.side.place, changed);
        self.side.after(changed, self.joined, rejoined.as_ref())
    }

    fn part(&self, game: usize) -> Option<Where> {
        self.work.groups.part(&self.work.games.0[game])
    }

    /// Whether `game` is between two teams of the conference.
    fn inside(&self, game: usize) -> bool {
        let game = &self.work.games.0[game];
        let groups = &self.work.groups;
        groups.find(game.home).is_some() && groups.find(game.away).is_some()
    }

    /// The swing of each of `open`: the team's seeds if the home team wins
    /// less its seeds if the away team does.
    fn swings(&self, open: &[usize]) -> Vec<[f64; SEEDS]> {
        let swing = |game: usize| {
            Change::swing(&self.work.groups, self.work.games, game)
                .map_or([0.0; SEEDS], |change| self.seeds(&change.changed()))
        };
        // A game in a division's table builds that table again, on every
        // core. The others take a core each.
        let tabled = |game: usize| matches!(self.part(game), Some(Where::Division(_)));
        let plain: Vec<usize> = open.iter().copied().filter(|&game| !tabled(game)).collect();
        let mut found: BTreeMap<usize, [f64; SEEDS]> = plain
            .iter()
            .copied()
            .zip(parallel::each(plain.len(), |at| swing(plain[at])))
            .collect();
        for &game in open.iter().filter(|&&game| tabled(game)) {
            found.insert(game, swing(game));
        }
        open.iter()
            .map(|game| found.get(game).copied().unwrap_or([0.0; SEEDS]))
            .collect()
    }

    /// For every game of `open` between two teams of the conference, and
    /// each of the two: the swing over the finishes where it ends next to
    /// ours.
    fn near(&self, open: &[usize]) -> NearSwings {
        let mut near = NearSwings::new();
        for division in 0..4 {
            for place in 0..4 {
                let rival = self.work.groups.0[division][place];
                let plays = |&&game: &&usize| {
                    let game = &self.work.games.0[game];
                    game.home == rival || game.away == rival
                };
                let games: Vec<usize> = open
                    .iter()
                    .filter(|&&game| self.inside(game))
                    .filter(plays)
                    .copied()
                    .collect();
                self.near_in_division(&games, division, place, &mut near);
                self.near_elsewhere(&games, division, place, &mut near);
            }
        }
        near
    }

    /// The near swings of the team at `place` of `division` in its games of
    /// `games` inside the division. The game is in the division's table, so
    /// the table is built for each result, each with its own finishes kept.
    fn near_in_division(
        &self,
        games: &[usize],
        division: usize,
        place: usize,
        near: &mut NearSwings,
    ) {
        let ConferenceWork {
            groups, games: all, ..
        } = self.work;
        let teams = groups.0[division];
        let rival = teams[place];
        for &game in games {
            let Some(part @ Where::Division(_)) = self.part(game) else {
                continue;
            };
            let at_home = all.0[game].home == rival;
            let table = |home_wins: bool| {
                let kept = [kept(place, home_wins == at_home)];
                Table::kept(teams, &all.with_result(game, home_wins), &kept)
            };
            let table = table(true).less(&table(false));
            let mut tables = [None; 4];
            tables[division] = Some(&table);
            let changed = Changed {
                part,
                games: all,
                tables,
            };
            near.insert((game, rival.index()), self.seeds(&changed));
        }
    }

    /// The same in its games against the conference's other divisions. Its
    /// division's table doesn't hold those games, so two tables, one for
    /// each result, do for all of them.
    fn near_elsewhere(
        &self,
        games: &[usize],
        division: usize,
        place: usize,
        near: &mut NearSwings,
    ) {
        let ConferenceWork {
            groups, games: all, ..
        } = self.work;
        let teams = groups.0[division];
        let rival = teams[place];
        let jobs: Vec<(usize, Where)> = games
            .iter()
            .filter_map(|&game| Some((game, self.part(game)?)))
            .filter(|(_, part)| !matches!(part, Where::Division(_)))
            .collect();
        if jobs.is_empty() {
            return;
        }
        let lost_and_won = [false, true].map(|won| Table::kept(teams, all, &[kept(place, won)]));
        let found = parallel::each(jobs.len(), |job| {
            let (game, part) = jobs[job];
            let at_home = all.0[game].home == rival;
            let after = |home_wins: bool| {
                let mut tables = [None; 4];
                tables[division] = Some(&lost_and_won[usize::from(home_wins == at_home)]);
                self.seeds(&Changed {
                    part,
                    games: &all.with_result(game, home_wins),
                    tables,
                })
            };
            let (home, away) = (after(true), after(false));
            std::array::from_fn(|seed| home[seed] - away[seed])
        });
        for ((game, _), swing) in jobs.iter().zip(found) {
            near.insert((*game, rival.index()), swing);
        }
    }

    /// `game` split, from its `swing` and its teams' near swings.
    fn term(&self, game: usize, swing: [f64; LINES], near: &NearSwings) -> Term {
        let Game {
            id,
            week,
            home,
            away,
            ..
        } = &self.work.games.0[game];
        let near = |team: Team| near.get(&(game, team.index())).map(|seeds| lines(*seeds));
        let mut term = Term {
            game: id.clone(),
            week: *week,
            home: *home,
            away: *away,
            swing,
            home_part: [0.0; LINES],
            away_part: [0.0; LINES],
            between: [0.0; LINES],
        };
        match (near(*home), near(*away)) {
            (Some(near_home), Some(near_away)) => {
                // Nothing is outside the three kinds of finish.
                add(&mut term.home_part, &near_away, 1.0);
                add(&mut term.home_part, &swing, -1.0);
                add(&mut term.away_part, &swing, 1.0);
                add(&mut term.away_part, &near_home, -1.0);
                add(&mut term.between, &near_home, 1.0);
                add(&mut term.between, &near_away, 1.0);
                add(&mut term.between, &swing, -1.0);
            }
            // The other team is in the other conference and never ends next
            // to ours: the whole swing is the rival's part.
            _ if self.work.groups.find(*home).is_some() => add(&mut term.home_part, &swing, -1.0),
            _ => add(&mut term.away_part, &swing, 1.0),
        }
        term
    }
}
