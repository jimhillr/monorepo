//! What clinches: the shortest lists of results that settle a goal for a
//! team, as the league publishes them ("a win and a Lions loss"), this week
//! or over all the games left.

use bear_down_core::Team;

use crate::check;
use crate::claim::{Claim, Fact, Given, Kind};
use crate::field::{Allowed, Field, Goal, Left};
use crate::rules::Value;
use crate::search::{miss, prove};
use crate::tally;

/// The most results one scenario may need; longer ones aren't shown.
const MOST_RESULTS: usize = 3;

/// The most scenarios kept for a goal.
const MOST_SCENARIOS: usize = 4;

/// The most results a scenario may be picked from. The rest of a season has
/// more for a goal many teams are chasing, and its shortest scenarios are
/// then neither quick to find nor useful to read.
const MOST_CANDIDATES: usize = 24;

/// Which games a scenario may use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Span {
    /// The current week's.
    ThisWeek,
    /// Every game left.
    Season,
}

/// One result a scenario needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Result {
    /// The game's place in [`Field::left`].
    pub game: usize,
    /// The team that has to win it, or at least tie.
    pub winner: Team,
    /// Whether a tie does too.
    pub or_tie: bool,
}

/// The shortest scenarios that clinch `goal` for `team` within `span`, or
/// none when it can't be clinched in it. Each one is proven again and the
/// proof checked; one that fails is left out and counted.
pub fn scenarios(field: &Field, team: Team, goal: Goal, span: Span) -> Vec<Vec<Result>> {
    let mut found = find(field, team, goal, span);
    found.retain(|results| {
        let checked = certificate(field, team, goal, results)
            .ok_or(check::Refusal::NotAClaim)
            .and_then(|fact| check::fact(field, team, goal, &fact));
        tally::count(team, goal, &Kind::Results(results.clone()), &checked);
        checked.is_ok()
    });
    found
}

/// The proof that `results` clinch `goal` for `team`, when the search finds
/// one.
pub fn certificate(field: &Field, team: Team, goal: Goal, results: &[Result]) -> Option<Fact> {
    let claim = Claim {
        team,
        goal,
        value: Value::In,
        given: given(field, results)?,
    };
    let proof = prove(field, &claim).ok()?;
    Some(Fact {
        kind: Kind::Results(results.to_vec()),
        trees: vec![proof.tree],
    })
}

/// What `results` leave of the games: each named game won by its winner,
/// or tied where a tie does too. `None` when a result names a game that
/// isn't left or a team that isn't in it.
pub fn given(field: &Field, results: &[Result]) -> Option<Given> {
    let mut given = Given::nothing(field);
    for result in results {
        let game = field.left.get(result.game)?;
        if !game.has(result.winner) {
            return None;
        }
        given.allowed[result.game] = allowed(game, result);
    }
    Some(given)
}

/// The search behind [`scenarios`].
fn find(field: &Field, team: Team, goal: Goal, span: Span) -> Vec<Vec<Result>> {
    let Some(week) = field.week else {
        return Vec::new();
    };
    let games: Vec<(usize, &Left)> = field
        .left
        .iter()
        .enumerate()
        .filter(|(_, game)| span == Span::Season || game.week == week)
        .collect();
    // Every rival losing at once is more than any scenario can ask, so if
    // that isn't enough nothing is.
    let mut best = Given::nothing(field);
    let mut losses = [0; 32];
    for (index, game) in &games {
        if game.has(team) {
            best.allowed[*index] = Allowed::only(game.win(team));
        } else {
            losses[game.home.index()] += 2;
            losses[game.away.index()] += 2;
        }
    }
    for rival in Team::all() {
        best.caps[rival.index()] = field.most(rival).saturating_sub(losses[rival.index()]);
    }
    if miss(field, team, goal, &best).is_some() {
        return Vec::new();
    }
    let now = field.points[team.index()];
    let mut racing = field.pool(team, goal);
    racing.retain(|&rival| field.most(rival) >= now);
    let candidates: Vec<Result> = games
        .iter()
        .flat_map(|&(index, game)| [game.home, game.away].map(|winner| (index, game, winner)))
        .filter(|(_, game, winner)| {
            // Its own win, or a loss by a team it is racing.
            *winner == team || (!game.has(team) && racing.contains(&game.opponent(*winner)))
        })
        .map(|(game, _, winner)| Result {
            game,
            winner,
            or_tie: false,
        })
        .collect();
    if candidates.len() > MOST_CANDIDATES && span == Span::Season {
        return Vec::new();
    }
    let clinches = |results: &[Result]| {
        let mut given = Given::nothing(field);
        for result in results {
            given.allowed[result.game] = allowed(&field.left[result.game], result);
        }
        miss(field, team, goal, &given).is_none()
    };
    let mut found: Vec<Vec<Result>> = Vec::new();
    let mut level: Vec<Vec<usize>> = vec![Vec::new()];
    for _ in 0..MOST_RESULTS {
        let mut longer = Vec::new();
        for picked in &level {
            let from = picked.last().map_or(0, |&last| last + 1);
            for next in from..candidates.len() {
                let mut picked = picked.clone();
                picked.push(next);
                let results: Vec<Result> = picked.iter().map(|&i| candidates[i].clone()).collect();
                let twice = results.windows(2).any(|pair| pair[0].game == pair[1].game);
                let covered = found
                    .iter()
                    .any(|known| known.iter().all(|r| results.iter().any(|s| same(r, s))));
                if twice || covered {
                    continue;
                }
                if clinches(&results) {
                    found.push(loosened(results, &clinches));
                    if found.len() == MOST_SCENARIOS {
                        return found;
                    }
                } else {
                    longer.push(picked);
                }
            }
        }
        level = longer;
    }
    found
}

fn same(a: &Result, b: &Result) -> bool {
    a.game == b.game && a.winner == b.winner
}

/// `results` with a tie allowed wherever it still clinches.
fn loosened(mut results: Vec<Result>, clinches: &impl Fn(&[Result]) -> bool) -> Vec<Result> {
    for index in 0..results.len() {
        results[index].or_tie = true;
        if !clinches(&results) {
            results[index].or_tie = false;
        }
    }
    results
}

fn allowed(game: &Left, result: &Result) -> Allowed {
    let mut allowed = Allowed::only(game.win(result.winner));
    allowed.tie = result.or_tie;
    allowed
}
