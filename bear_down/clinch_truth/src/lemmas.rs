//! The facts the proofs rest on (decision 0026, point 3: Lemmas 1 to 6 and
//! Theorem A), tested on the finishes themselves.
//!
//! Three of them say what changing one game can do, so every finish is held
//! against the same finish with one game changed:
//!
//! - Lemma 5: a better result in its own game never costs a team anything.
//! - Lemma 2: a game with no team in it that can end level with ours leaves
//!   everything through conference record as it was.
//! - Theorem A: a game that is also between two teams none of those played
//!   changes nothing at all.
//!
//! The others are read off a finish: a better record always ranks higher
//! (Lemma 1), a strength margin is a sum with one term for each game and
//! stays inside its range (Lemma 3), a coin toss is never called settled
//! (Lemma 4), and a result only moves the records its step counts (Lemma 6).

use std::cmp::Ordering;
use std::fmt;
use std::sync::Mutex;

use bear_down_clinch::Field;
use bear_down_clinch::field::{DIVISION_SEEDS, Goal, points};
use bear_down_clinch::rules::{Value, value};
use bear_down_core::standings::Conference;
use bear_down_core::{Outcome, Standings, Team};

use crate::every::{beginnings, judged, merge, share};
use crate::finish::{Finish, How, WITH_TIES, each};
use crate::places::{Places, or_better, others, places};

/// How many games are changed while the rest stand still.
const INNER: usize = 8;

/// What was tested, and every time a lemma didn't hold.
#[derive(Debug, Clone, Default)]
pub struct Tested {
    pub finishes: u64,
    /// Pairs of teams with different records (Lemma 1).
    pub records: u64,
    /// Changes of a game no team near ours plays (Lemma 2).
    pub local: u64,
    /// Strength margins (Lemma 3).
    pub margins: u64,
    /// Finishes judged goal by goal (Lemma 4).
    pub judged: u64,
    /// Changes of a team's own game (Lemma 5).
    pub own: u64,
    /// Results whose reach was looked at (Lemma 6).
    pub reach: u64,
    /// Changes of a points-only game (Theorem A).
    pub nothing: u64,
    pub failures: Vec<String>,
}

impl Tested {
    fn add(&mut self, other: Tested) {
        self.finishes += other.finishes;
        self.records += other.records;
        self.local += other.local;
        self.margins += other.margins;
        self.judged += other.judged;
        self.own += other.own;
        self.reach += other.reach;
        self.nothing += other.nothing;
        self.failures.extend(other.failures);
        self.failures.truncate(20);
    }

    fn fails(&mut self, field: &Field, lemma: &str, team: Team, finish: &Finish) {
        if self.failures.len() < 20 {
            let line = format!("{lemma}, {team}, after {}", finish.words(field));
            self.failures.push(line);
        }
    }
}

impl fmt::Display for Tested {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} finishes: Lemma 1 {}, Lemma 2 {}, Lemma 3 {}, Lemma 4 {}, Lemma 5 {}, Lemma 6 {}, Theorem A {}, {} failures",
            self.finishes,
            self.records,
            self.local,
            self.margins,
            self.judged,
            self.own,
            self.reach,
            self.nothing,
            self.failures.len()
        )?;
        for line in &self.failures {
            write!(f, "\n  FAILED: {line}")?;
        }
        Ok(())
    }
}

/// How one game left stands to every team, as bits by team number.
#[derive(Debug, Clone, Copy, Default)]
struct Class {
    /// Neither the team nor one that can end level with it plays in it
    /// (a strength game or a points-only game).
    not_record: u32,
    /// Nor does an opponent of any of those (a points-only game).
    points_only: u32,
}

/// Theorem A's classes, from the schedule and the standings alone.
fn classes(field: &Field) -> Vec<Class> {
    let level = |a: Team, b: Team| {
        field.points[a.index()] <= field.most(b) && field.points[b.index()] <= field.most(a)
    };
    let plays = |a: Team, b: Team| {
        field.standings.record_against(a, b).games() > 0
            || field.left.iter().any(|game| game.has(a) && game.has(b))
    };
    let mut classes = vec![Class::default(); field.left.len()];
    for team in Team::all() {
        let near: Vec<Team> = team
            .conference()
            .teams()
            .filter(|&other| level(team, other))
            .collect();
        for (game, class) in field.left.iter().zip(&mut classes) {
            if near.iter().any(|&one| game.has(one)) {
                continue;
            }
            class.not_record |= 1 << team.index();
            let opponent = |other: Team| near.iter().any(|&one| plays(one, other));
            if !opponent(game.home) && !opponent(game.away) {
                class.points_only |= 1 << team.index();
            }
        }
    }
    classes
}

/// Tests every lemma on every finish of `field` with these `outcomes`.
/// Every change of one game is made in all of them. What is read off a
/// single finish is read off one in `stride`.
pub fn check(field: &Field, how: How, stride: usize) -> Tested {
    let outcomes = how.outcomes;
    let classes = classes(field);
    let tested = Mutex::new(Tested::default());
    let mut order: Vec<usize> = (0..field.left.len()).collect();
    let inner = order.len().min(INNER);
    let mut changed = vec![false; order.len()];
    // Turn the order round until each game has been among the inner ones.
    while changed.contains(&false) {
        order.rotate_right(inner);
        let (first, rest) = order.split_at(order.len() - inner);
        let fresh: Vec<bool> = rest.iter().map(|&game| !changed[game]).collect();
        let once = !changed.contains(&true);
        share(&beginnings(field, first, outcomes), |start| {
            let mut found = Tested::default();
            let mut table: Vec<[Places; 32]> = Vec::new();
            each(field, start, rest, outcomes, &mut |finish| {
                let places = places(&finish.standings, field.wild_cards, how.tosses);
                if once {
                    found.finishes += 1;
                    if table.len().is_multiple_of(stride) {
                        better_records_rank_higher(field, finish, &places, &mut found);
                        margins_are_sums(field, finish, &mut found);
                        tosses_stay_open(field, finish, &places, &mut found);
                    }
                }
                table.push(places);
            });
            let changes = Changes {
                field,
                classes: &classes,
                start,
                rest,
                outcomes,
                stride,
            };
            for (place, _) in fresh.iter().enumerate().filter(|(_, fresh)| **fresh) {
                changes.of_game(place, &table, &mut found);
            }
            merge(&tested, |all| all.add(found));
        });
        for &game in rest {
            changed[game] = true;
        }
    }
    let mut tested = tested
        .into_inner()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    results_reach_only_their_steps(field, &mut tested);
    tested
}

/// The finishes that share a beginning, and what one game changes in them.
struct Changes<'a> {
    field: &'a Field,
    classes: &'a [Class],
    start: &'a Finish,
    /// The games the finishes differ in, the last changing fastest.
    rest: &'a [usize],
    outcomes: &'a [Outcome],
    stride: usize,
}

impl Changes<'_> {
    /// The finish at `index` of the table.
    fn finish(&self, index: usize) -> Finish {
        let mut finish = self.start.clone();
        let mut index = index;
        for &game in self.rest.iter().rev() {
            finish.play(self.field, game, self.outcomes[index % self.outcomes.len()]);
            index /= self.outcomes.len();
        }
        finish
    }

    /// Holds each finish against the ones that differ from it only in the
    /// game at `place` of the inner games.
    fn of_game(&self, place: usize, table: &[[Places; 32]], tested: &mut Tested) {
        let ways = self.outcomes.len();
        let step = ways.pow((self.rest.len() - 1 - place) as u32);
        let game = self.rest[place];
        let left = &self.field.left[game];
        let class = self.classes[game];
        for (index, one) in table.iter().enumerate() {
            let result = index / step % ways;
            for other in result + 1..ways {
                let at = index + (other - result) * step;
                let two = &table[at];
                for team in [left.home, left.away] {
                    let gain = |way: usize| {
                        let (home, away) = points(self.outcomes[way]);
                        if left.home == team { home } else { away }
                    };
                    let (worse, better) = if gain(result) < gain(other) {
                        (one[team.index()], two[team.index()])
                    } else {
                        (two[team.index()], one[team.index()])
                    };
                    tested.own += 1;
                    // The best it can end on and the worst both hold up.
                    if better.trailing_zeros() > worse.trailing_zeros()
                        || better.leading_zeros() < worse.leading_zeros()
                    {
                        tested.fails(self.field, "Lemma 5", team, &self.finish(index));
                    }
                }
                tested.local += u64::from(class.not_record.count_ones());
                tested.nothing += u64::from(class.points_only.count_ones());
                let full = index.is_multiple_of(self.stride);
                for team in Team::all().filter(|t| class.not_record >> t.index() & 1 == 1) {
                    let same = one[team.index()] == two[team.index()];
                    if !same && class.points_only >> team.index() & 1 == 1 {
                        tested.fails(self.field, "Theorem A", team, &self.finish(index));
                    }
                    if (!same || full) && !self.same_through_conference_record(team, index, at) {
                        tested.fails(self.field, "Lemma 2", team, &self.finish(index));
                    }
                }
            }
        }
    }

    /// Whether the steps up to conference record say the same of `team` in
    /// both finishes, for every seed.
    fn same_through_conference_record(&self, team: Team, one: usize, two: usize) -> bool {
        let (one, two) = (self.finish(one), self.finish(two));
        (1..=DIVISION_SEEDS + self.field.wild_cards).all(|seed| {
            judged(self.field, team, seed, &one) == judged(self.field, team, seed, &two)
        })
    }
}

/// Lemma 1: of two teams with different records the one with the better is
/// ahead, in the division, among the division winners and among the rest.
fn better_records_rank_higher(
    field: &Field,
    finish: &Finish,
    places: &[Places; 32],
    tested: &mut Tested,
) {
    let winner = or_better(DIVISION_SEEDS);
    for team in Team::all() {
        let ours = places[team.index()];
        for other in others(team) {
            if finish.points(field, team) <= finish.points(field, other) {
                continue;
            }
            tested.records += 1;
            let theirs = places[other.index()];
            let holds = if team.division() == other.division() && theirs & winner != 0 {
                false
            } else if (ours | theirs) & !winner == 0 || (ours | theirs) & winner == 0 {
                // Both for home games, or both for wild cards, whatever the
                // tosses: ours is never the worse, and equal only when out.
                let (worst, best) = (7 - ours.leading_zeros(), theirs.trailing_zeros());
                worst < best || (worst == 7 && theirs == crate::places::OUT)
            } else {
                true
            };
            if !holds {
                tested.fails(field, "Lemma 1", team, finish);
            }
        }
    }
}

/// The half wins `team` has in `standings`.
fn half_wins(standings: &Standings, team: Team) -> i64 {
    let record = standings.record(team);
    i64::from(2 * record.wins + record.ties)
}

/// Lemma 3: between two teams level on record, strength of victory and of
/// schedule compare as a sum over the teams they played, with one term for
/// each game left, and the sum stays inside the range those terms allow.
fn margins_are_sums(field: &Field, finish: &Finish, tested: &mut Tested) {
    let end = &finish.standings;
    for conference in Conference::ALL {
        let teams: Vec<Team> = conference.teams().collect();
        for (index, &one) in teams.iter().enumerate() {
            for &two in &teams[index + 1..] {
                let level = finish.points(field, one) == finish.points(field, two);
                if !level || end.record(one).games() == 0 {
                    continue;
                }
                let wins = |team: Team| i64::from(end.record(team).wins);
                let (ours, theirs) = (wins(one), wins(two));
                let played =
                    |team: Team, other: Team| i64::from(end.record_against(team, other).games());
                let beat =
                    |team: Team, other: Team| i64::from(end.record_against(team, other).wins);
                let schedule = |other: Team| played(one, other) - played(two, other);
                let victory = |other: Team| beat(one, other) * theirs - beat(two, other) * ours;
                let compare = |strength: fn(&Standings, Team) -> bear_down_core::Record| {
                    strength(end, one).cmp_pct(strength(end, two))
                };
                let by_schedule = compare(Standings::strength_of_schedule);
                margin(field, finish, [one, two], &schedule, by_schedule, tested);
                if ours > 0 && theirs > 0 {
                    let by_victory = compare(Standings::strength_of_victory);
                    margin(field, finish, [one, two], &victory, by_victory, tested);
                }
            }
        }
    }
}

/// Holds the margin with these weights against what the standings code says.
fn margin(
    field: &Field,
    finish: &Finish,
    pair: [Team; 2],
    weight: &dyn Fn(Team) -> i64,
    says: Ordering,
    tested: &mut Tested,
) {
    tested.margins += 1;
    let mut sum: i64 = Team::all()
        .map(|team| weight(team) * half_wins(&field.standings, team))
        .sum();
    let (mut low, mut high) = (sum, sum);
    for (game, &result) in field.left.iter().zip(&finish.results) {
        let term = |outcome: Outcome| {
            let (home, away) = points(outcome);
            weight(game.home) * i64::from(home) + weight(game.away) * i64::from(away)
        };
        let now = term(result);
        sum += now;
        // Their own games are fixed when a margin is asked for.
        let own = pair.iter().any(|&team| game.has(team));
        let terms = WITH_TIES.map(term);
        low += if own { now } else { terms[0].min(terms[1]) };
        high += if own { now } else { terms[0].max(terms[1]) };
    }
    if sum.cmp(&0) != says || sum < low || sum > high {
        tested.fails(field, "Lemma 3", pair[0], finish);
    }
}

/// Lemma 4: a goal is called reached or missed only when every way the coin
/// can fall agrees.
fn tosses_stay_open(field: &Field, finish: &Finish, places: &[Places; 32], tested: &mut Tested) {
    for team in Team::all() {
        for seed in 1..=DIVISION_SEEDS + field.wild_cards {
            tested.judged += 1;
            let goal = Goal::seeded(seed, field.wild_cards);
            let (ends, better) = (places[team.index()], or_better(seed));
            let holds = match value(field, team, goal, &finish.results) {
                Some(Value::In) => ends & !better == 0,
                Some(Value::Out) => ends & better == 0,
                Some(Value::Open) => true,
                None => false,
            };
            if !holds {
                tested.fails(field, "Lemma 4", team, finish);
            }
        }
    }
}

/// Lemma 6: each result moves only the records its step counts.
fn results_reach_only_their_steps(field: &Field, tested: &mut Tested) {
    let finish = Finish::of(field, &vec![Outcome::HomeWin; field.left.len()]);
    let before = &finish.standings;
    for (index, game) in field.left.iter().enumerate() {
        let mut results = finish.results.clone();
        results[index] = Outcome::AwayWin;
        let other = Finish::of(field, &results);
        let after = &other.standings;
        let same_division = game.home.division() == game.away.division();
        let same_conference = game.home.conference() == game.away.conference();
        for team in Team::all() {
            tested.reach += 1;
            let plays = game.has(team);
            let met = |other: Team| before.record_against(team, other).games() > 0;
            let holds = (plays || before.record(team) == after.record(team))
                && ((plays && same_division)
                    || before.division_record(team) == after.division_record(team))
                && ((plays && same_conference)
                    || before.conference_record(team) == after.conference_record(team))
                && Team::all()
                    .filter(|&other| !(plays && game.has(other)))
                    .all(|t| before.record_against(team, t) == after.record_against(team, t))
                && (met(game.home)
                    || met(game.away)
                    || (before.strength_of_victory(team) == after.strength_of_victory(team)
                        && before.strength_of_schedule(team) == after.strength_of_schedule(team)));
            if !holds {
                tested.fails(field, "Lemma 6", team, &other);
            }
        }
    }
}
