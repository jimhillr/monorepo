//! Whether any way the games left can go has a team miss, or reach, a goal.
//!
//! [`miss`] looks for a finish in which the team misses its goal; when there
//! is none the goal is clinched. [`can_make`] looks for a finish in which it
//! reaches it; when there is none the team is out. Both play the NFL's
//! tiebreakers on every finish that comes down to one, and both lean the
//! safe way on what our rules can't settle (strength of victory while games
//! are left, and the steps after strength of schedule): it counts against
//! a clinch and against an elimination. So a team is only ever called in or
//! out when it is certain.
//!
//! The team's own games are fixed first, at the worst (or best) results
//! allowed: another win never costs it a place, since every team level with
//! it would then be behind. That fixes its final record, and only teams
//! that could still finish level with or ahead of that record need playing
//! out, which keeps the search small.

use bear_down_core::{Outcome, Procedure, Standings, Step, Team, Tiebreak};

use super::field::{Allowed, DIVISION_SEEDS, Field, Goal, points};

/// How many positions one question may look at before giving up, which
/// counts as "not certain". Real questions from week 15 on use a few
/// hundred.
const MOST_NODES: u32 = 20_000;

/// What to assume about the games left.
#[derive(Clone)]
pub struct Given {
    /// The results each game in [`Field::left`] may have.
    pub allowed: Vec<Allowed>,
    /// The most half wins each team may finish on.
    pub caps: [u32; 32],
}

impl Given {
    /// Nothing assumed.
    pub fn nothing(field: &Field) -> Given {
        Given {
            allowed: vec![Allowed::ANY; field.left.len()],
            caps: [u32::MAX; 32],
        }
    }
}

/// A finish in which the team misses its goal: the teams that finish level
/// with it or ahead of it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Finish {
    pub ahead: Vec<Team>,
    pub level: Vec<Team>,
    /// The search gave up, so this finish may not be a real one.
    pub unsure: bool,
}

/// A finish in which `team` misses `goal`, if there may be one.
pub fn miss(field: &Field, team: Team, goal: Goal, given: &Given) -> Option<Finish> {
    Hunt::new(field, team, goal, given, Want::Miss).run()
}

/// Whether there may be a finish in which `team` reaches `goal`.
pub fn can_make(field: &Field, team: Team, goal: Goal, given: &Given) -> bool {
    Hunt::new(field, team, goal, given, Want::Make)
        .run()
        .is_some()
}

/// Whether there may be a finish in which `team` ends on exactly `seed`.
/// `given` has to fix the team's own games.
pub fn can_end_on(field: &Field, team: Team, seed: usize, given: &Given) -> bool {
    let goal = Goal::seeded(seed, field.wild_cards);
    let better = (seed > 1).then(|| Goal::seeded(seed - 1, field.wild_cards));
    Hunt::new(field, team, goal, given, Want::Exactly(better))
        .run()
        .is_some()
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Want {
    Miss,
    Make,
    /// The goal and not the better one: one exact seed. The team's own games
    /// have to be fixed first, since another win can take it past the seed.
    Exactly(Option<Goal>),
}

struct Hunt<'a> {
    field: &'a Field,
    team: Team,
    goal: Goal,
    want: Want,
    caps: [u32; 32],
    allowed: Vec<Allowed>,
    pool: Vec<Team>,
    results: Vec<Option<Outcome>>,
    /// The fewest and most half wins each team can finish on, given the
    /// results fixed so far.
    low: [u32; 32],
    high: [u32; 32],
    nodes: u32,
}

const OUTCOMES: [Outcome; 3] = [Outcome::HomeWin, Outcome::AwayWin, Outcome::Tie];

/// The fewest and most half wins (home, away) a game can still give.
fn range(allowed: Allowed) -> ((u32, u32), (u32, u32)) {
    let mut low = (2, 2);
    let mut high = (0, 0);
    for outcome in OUTCOMES.into_iter().filter(|&o| allowed.allows(o)) {
        let (home, away) = points(outcome);
        low = (low.0.min(home), low.1.min(away));
        high = (high.0.max(home), high.1.max(away));
    }
    (low, high)
}

impl<'a> Hunt<'a> {
    fn new(field: &'a Field, team: Team, goal: Goal, given: &Given, want: Want) -> Self {
        let mut hunt = Hunt {
            field,
            team,
            goal,
            want,
            caps: given.caps,
            allowed: given.allowed.clone(),
            // Which seed a division winner gets is between all of them.
            pool: match want {
                Want::Exactly(_) => field.pool(team, Goal::Playoffs),
                Want::Miss | Want::Make => field.pool(team, goal),
            },
            results: vec![None; field.left.len()],
            low: field.points,
            high: field.points,
            nodes: 0,
        };
        for (game, allowed) in field.left.iter().zip(&mut hunt.allowed) {
            if game.has(team) {
                let win = game.win(team);
                let loss = game.win(game.opponent(team));
                let order = match want {
                    Want::Miss => [loss, Outcome::Tie, win],
                    Want::Make | Want::Exactly(_) => [win, Outcome::Tie, loss],
                };
                if let Some(result) = order.into_iter().find(|&o| allowed.allows(o)) {
                    *allowed = Allowed::only(result);
                }
            }
            let (low, high) = range(*allowed);
            hunt.low[game.home.index()] += low.0;
            hunt.low[game.away.index()] += low.1;
            hunt.high[game.home.index()] += high.0;
            hunt.high[game.away.index()] += high.1;
        }
        for index in 0..field.left.len() {
            hunt.results[index] = hunt.allowed[index].single();
        }
        hunt
    }

    fn run(mut self) -> Option<Finish> {
        self.step()
    }

    /// The team's final half wins.
    fn mark(&self) -> u32 {
        self.low[self.team.index()]
    }

    /// The most `team` can finish on, its cap included.
    fn top(&self, team: Team) -> u32 {
        self.high[team.index()].min(self.caps[team.index()])
    }

    /// Whether `goal` is missed when exactly `ahead` finish ahead.
    fn missed(&self, goal: Goal, ahead: impl Fn(Team) -> bool) -> bool {
        let count = |division: bear_down_core::Division| {
            division
                .teams()
                .into_iter()
                .filter(|&team| team != self.team && ahead(team))
                .count()
        };
        let own = count(self.team.division()) > 0;
        let counts = || self.team.conference().divisions().into_iter().map(count);
        let seed = goal.seed(self.field.wild_cards);
        if seed <= DIVISION_SEEDS {
            // A division with a team ahead has its winner ahead, so each one
            // takes a seed before this team gets one.
            own || counts().filter(|&count| count > 0).count() >= seed
        } else {
            // Of the teams ahead in each division one is its winner, and the
            // rest need wild cards before this team gets one.
            let gone: usize = counts().map(|count| count.saturating_sub(1)).sum();
            own && gone >= seed - DIVISION_SEEDS
        }
    }

    /// Whether the records alone still let the team end on exactly its seed.
    /// The goal and the better one are each looked at on their own, so a tie
    /// we can't settle could pass both in a way no one finish can. This
    /// counts the seeds ahead of the team in one go: at least those of the
    /// teams sure to be ahead, at most those that can still be level.
    fn may_end_there(&self) -> bool {
        let seed = self.goal.seed(self.field.wild_cards);
        let mark = self.mark();
        let own = self.team.division();
        let wild_card = seed > DIVISION_SEEDS;
        let taken = |ahead: &dyn Fn(Team) -> bool| -> usize {
            let divisions = self.team.conference().divisions().into_iter();
            divisions
                .map(|division| {
                    let teams = division.teams().into_iter();
                    let count = teams.filter(|&t| t != self.team && ahead(t)).count();
                    match (wild_card, division == own) {
                        // Each division's winner is ahead of every wild card.
                        (true, _) => count.saturating_sub(1),
                        // Winning the division puts the rest of it behind.
                        (false, true) => 0,
                        (false, false) => count.min(1),
                    }
                })
                .sum()
        };
        let before = if wild_card {
            seed - DIVISION_SEEDS - 1
        } else {
            seed - 1
        };
        let loses = own
            .teams()
            .into_iter()
            .any(|t| t != self.team && self.top(t) >= mark);
        (!wild_card || loses)
            && taken(&|t| self.low[t.index()] > mark) <= before
            && taken(&|t| self.top(t) >= mark) >= before
    }

    fn finish(&self) -> Finish {
        let mark = self.mark();
        let pool = || self.pool.iter().copied();
        Finish {
            ahead: pool().filter(|t| self.low[t.index()] > mark).collect(),
            level: pool()
                .filter(|&t| self.low[t.index()] <= mark && self.top(t) >= mark)
                .collect(),
            unsure: self.nodes > MOST_NODES,
        }
    }

    fn step(&mut self) -> Option<Finish> {
        self.nodes += 1;
        if self.nodes > MOST_NODES {
            // Not certain, which is the answer both questions are safe with.
            return Some(self.finish());
        }
        if Team::all().any(|t| self.low[t.index()] > self.caps[t.index()]) {
            return None;
        }
        let mark = self.mark();
        if matches!(self.want, Want::Exactly(_)) && !self.may_end_there() {
            return None;
        }
        let miss = self.missed(self.goal, |t| self.low[t.index()] > mark);
        let make = !self.missed(self.goal, |t| self.top(t) >= mark);
        // A cap still to be kept is played out, so the finish is a real one.
        let capped = Team::all().find(|t| self.high[t.index()] > self.caps[t.index()]);
        match self.want {
            Want::Miss if make => return None,
            Want::Make | Want::Exactly(_) if miss => return None,
            Want::Exactly(Some(better)) if !self.missed(better, |t| self.top(t) >= mark) => {
                return None;
            }
            Want::Exactly(better)
                if make
                    && capped.is_none()
                    && better
                        .is_none_or(|goal| self.missed(goal, |t| self.low[t.index()] > mark)) =>
            {
                return Some(self.finish());
            }
            Want::Miss if miss && capped.is_none() => return Some(self.finish()),
            Want::Make if make && capped.is_none() => return Some(self.finish()),
            _ => {}
        }
        let open = |team: Team| self.high[team.index()] > self.low[team.index()];
        let next = self
            .pool
            .iter()
            .copied()
            .filter(|&t| open(t) && self.low[t.index()] <= mark && self.top(t) >= mark)
            .max_by_key(|&t| self.top(t))
            .or(capped);
        let Some(team) = next else {
            return self.judge();
        };
        let index = (0..self.results.len())
            .find(|&i| self.results[i].is_none() && self.field.left[i].has(team))?;
        let game = &self.field.left[index];
        let win = game.win(team);
        let loss = game.win(game.opponent(team));
        let order = match self.want {
            Want::Miss => [win, loss, Outcome::Tie],
            Want::Make | Want::Exactly(_) => [loss, win, Outcome::Tie],
        };
        let (home, away) = (game.home.index(), game.away.index());
        let was = self.allowed[index];
        let (low, high) = range(was);
        for outcome in order.into_iter().filter(|&o| was.allows(o)) {
            let (h, a) = points(outcome);
            let before = [
                self.low[home],
                self.low[away],
                self.high[home],
                self.high[away],
            ];
            self.low[home] += h - low.0;
            self.low[away] += a - low.1;
            self.high[home] -= high.0 - h;
            self.high[away] -= high.1 - a;
            self.results[index] = Some(outcome);
            let found = self.step();
            self.results[index] = None;
            [
                self.low[home],
                self.low[away],
                self.high[home],
                self.high[away],
            ] = before;
            if found.is_some() {
                return found;
            }
        }
        None
    }

    /// Every team that can finish level with this one has played all its
    /// games, so only the tiebreakers are left. The other games don't
    /// matter except to strength of victory and of schedule, which count as
    /// unsettled unless the whole season is decided.
    fn judge(&self) -> Option<Finish> {
        let mut standings = self.field.standings.clone();
        let mut decided = true;
        for (index, game) in self.field.left.iter().enumerate() {
            let result = self.results[index].or_else(|| {
                decided = false;
                OUTCOMES
                    .into_iter()
                    .find(|&o| self.allowed[index].allows(o))
            });
            if let Some(result) = result {
                standings.add_result(game.home, game.away, result);
            }
        }
        let reached = |goal| {
            let wild_cards = self.field.wild_cards;
            reaches(&standings, self.team, goal, wild_cards, decided)
        };
        // What isn't settled may go either way, so it is never ruled out.
        let wanted = match self.want {
            Want::Miss => reached(self.goal) != Some(true),
            Want::Make => reached(self.goal) != Some(false),
            Want::Exactly(better) => {
                reached(self.goal) != Some(false)
                    && better.is_none_or(|goal| reached(goal) != Some(true))
            }
        };
        wanted.then(|| self.finish())
    }
}

/// Whether `team` reaches `goal` in these final `standings`, or `None` when
/// a tie it is in comes down to a step we can't settle: strength of victory
/// or schedule unless `decided` (every game has its real result), or the
/// steps after them.
pub fn reaches(
    standings: &Standings,
    team: Team,
    goal: Goal,
    wild_cards: usize,
    decided: bool,
) -> Option<bool> {
    let mut ties: Vec<Tiebreak> = Vec::new();
    let seeds = standings.seeds_traced(team.conference(), wild_cards, &mut |_| 0, &mut |tie| {
        ties.push(tie);
    });
    let unsettled = |tie: &Tiebreak| match tie.step {
        None => true,
        Some(Step::StrengthOfVictory | Step::StrengthOfSchedule) => !decided,
        Some(_) => false,
    };
    // Its own division first: who wins it is settled before any seeding.
    let mut winner_known = true;
    for tie in &ties {
        let own = tie.procedure == Procedure::Division && tie.group.contains(&team);
        if own && unsettled(tie) {
            winner_known = false;
        }
        if own && (tie.dropped(team) || tie.kept == [team]) {
            break;
        }
    }
    let wins_division = seeds.iter().take(4).any(|&seed| seed == team);
    let seed = goal.seed(wild_cards);
    if seed == DIVISION_SEEDS || (seed > DIVISION_SEEDS && wins_division) {
        return winner_known.then_some(wins_division);
    }
    let level = |other: Team| {
        standings.record(other).cmp_pct(standings.record(team)) == std::cmp::Ordering::Equal
    };
    if ties
        .iter()
        .any(|tie| unsettled(tie) && tie.group.first().is_some_and(|&other| level(other)))
    {
        return None;
    }
    Some(seeds.iter().take(seed).any(|&other| other == team))
}
