//! Whether two teams can meet in the playoffs, and how (Jim, 2026-12-28:
//! "someone asks if it's possible to play a certain team in the playoffs ...
//! it tells them what scenarios exist to make that happen").
//!
//! The regular season sets the seeds, and the seeds set who can meet in
//! which round. So a scenario is a pair of seeds, one for each team, with a
//! whole finish of the regular season that ends on them. [`check`] plays
//! that finish through the standings code, and only a checked scenario is
//! published. What the playoff games before a round then have to do is
//! [`meetings`], which goes through every way a bracket can go.
//!
//! [`Table::search`] looks for the finishes and isn't trusted. With few
//! games left it plays every finish without a tie game, and "can't happen"
//! then means none of them. With more it tries many finishes, and a round
//! it found no finish for is ruled out only by a proof: one of the two is
//! out of the playoffs ([`crate::verify::state`]), or no pair of seeds the
//! two can still end on ([`crate::verify::possible_seeds`]) leads to that
//! round. Anything else is "not known", never "no".
//!
//! No game still to play is taken to end in a tie (Jim, 2026-12-28), as in
//! [`crate::side`]. The two proofs above hold with ties too.

use std::collections::HashMap;

use bear_down_core::{Outcome, Team};

use crate::field::{DIVISION_SEEDS, Field, Goal};
use crate::numbers::State;
use crate::rules::{played, seed_range, unsettled};
use crate::verify::{possible_seeds, state};

/// A playoff round two teams can meet in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Round {
    WildCard,
    Divisional,
    Championship,
    SuperBowl,
}

impl Round {
    /// The rounds two teams of one conference can meet in, first to last.
    pub const CONFERENCE: [Round; 3] = [Round::WildCard, Round::Divisional, Round::Championship];
}

/// One round two seeds of a conference can meet in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Meeting {
    pub round: Round,
    /// The wild card games that have to go one way for it, as (winner,
    /// loser) seeds. The two teams' own games are among them.
    pub wins: Vec<(usize, usize)>,
    /// Whether `wins`, and both winning every game of their own before the
    /// round, are all it takes. When not, the two also have to be kept
    /// apart in the divisional round, which other wild card games decide.
    pub enough: bool,
}

/// The wild card games of a conference with `seeds` playoff teams, as
/// (better, worse) seeds, and how many seeds sit that round out. `None` for
/// a field the NFL has never had.
fn wild_card_games(seeds: usize) -> Option<(usize, Vec<(usize, usize)>)> {
    let byes = match seeds {
        7 => 1,
        6 => 2,
        _ => return None,
    };
    let games = (seeds - byes) / 2;
    let pairs = (0..games).map(|k| (byes + 1 + k, seeds - k)).collect();
    Some((byes, pairs))
}

/// Every round the seeds `a` and `b` of one conference can meet in, over
/// every way the games before it can go, in a conference with `seeds`
/// playoff teams. The better seed left plays the worst one left in each
/// round, as the NFL has it. Empty for one seed twice, a seed outside the
/// field, or a field of another size.
pub fn meetings(seeds: usize, a: usize, b: usize) -> Vec<Meeting> {
    let Some((byes, games)) = wild_card_games(seeds) else {
        return Vec::new();
    };
    let inside = |seed: usize| (1..=seeds).contains(&seed);
    if a == b || !inside(a) || !inside(b) {
        return Vec::new();
    }
    let (first, second) = (a.min(b), a.max(b));
    if games.contains(&(first, second)) {
        return vec![Meeting {
            round: Round::WildCard,
            wins: Vec::new(),
            enough: true,
        }];
    }
    // Each way the wild card round can go, as a bit for each game: set when
    // the worse seed wins.
    let mut divisional = Vec::new();
    let mut championship = Vec::new();
    for mask in 0..1_u32 << games.len() {
        let mut left: Vec<usize> = (1..=byes).collect();
        for (index, &(better, worse)) in games.iter().enumerate() {
            left.push(if mask >> index & 1 == 1 {
                worse
            } else {
                better
            });
        }
        left.sort_unstable();
        if !(left.contains(&first) && left.contains(&second)) {
            continue;
        }
        let paired = |x: usize, y: usize| (left[x], left[y]) == (first, second);
        if paired(0, 3) || paired(1, 2) {
            divisional.push(mask);
        } else {
            championship.push(mask);
        }
    }
    let meeting = |round: Round, masks: &[u32]| {
        let (&any, rest) = masks.split_first()?;
        let mut wins = Vec::new();
        let mut free = 0;
        for (index, &(better, worse)) in games.iter().enumerate() {
            let bit = any >> index & 1;
            if rest.iter().all(|mask| mask >> index & 1 == bit) {
                wins.push(if bit == 1 {
                    (worse, better)
                } else {
                    (better, worse)
                });
            } else {
                free += 1;
            }
        }
        Some(Meeting {
            round,
            wins,
            enough: masks.len() == 1 << free,
        })
    };
    [
        meeting(Round::Divisional, &divisional),
        meeting(Round::Championship, &championship),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// A pair of seeds the two teams can end on, with a finish that does it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scenario {
    /// Our team's seed in its conference.
    pub ours: usize,
    /// The other team's seed in its conference.
    pub theirs: usize,
    /// A result for every game in [`Field::left`], none of them a tie.
    pub finish: Vec<Outcome>,
}

/// Whether `scenario` is what it says: a whole finish without a tie game in
/// which `ours` and `theirs` end on exactly its seeds, with no tie left to
/// a coin toss or to points. The standings code plays it, and nothing of
/// the search is read.
pub fn check(field: &Field, ours: Team, theirs: Team, scenario: &Scenario) -> bool {
    let whole = scenario.finish.len() == field.left.len();
    if !whole || scenario.finish.contains(&Outcome::Tie) || ours == theirs {
        return false;
    }
    let standings = played(field, |index| scenario.finish[index]);
    let ends_on = |team: Team, seed: usize| {
        let open = |tie: &bear_down_core::Tiebreak| unsettled(tie, true);
        seed_range(&standings, team, field.wild_cards, &open) == (seed, seed)
    };
    let last = DIVISION_SEEDS + field.wild_cards;
    let seeded = |seed: usize| (1..=last).contains(&seed);
    seeded(scenario.ours)
        && seeded(scenario.theirs)
        && ends_on(ours, scenario.ours)
        && ends_on(theirs, scenario.theirs)
}

/// The result a game left has when nothing asks for another: a win for the
/// team with the better record so far, or for the home team when the two
/// are level.
pub fn expected(field: &Field, game: usize) -> Option<Outcome> {
    let game = field.left.get(game)?;
    let record = |team: Team| field.standings.record(team);
    Some(side(
        record(game.away).cmp_pct(record(game.home)) == std::cmp::Ordering::Greater,
    ))
}

/// `scenario` with every game the two teams don't play in turned to its
/// [`expected`] result, wherever the finish still ends on the same seeds.
/// So the results left that differ are ones this finish needs: turning any
/// one of them alone would change a seed. It says nothing of other finishes.
/// The scenario is given back as it was unless the tidied one passes
/// [`check`].
#[must_use]
pub fn tidied(field: &Field, ours: Team, theirs: Team, scenario: &Scenario) -> Scenario {
    let mut tidy = scenario.clone();
    if !check(field, ours, theirs, &tidy) {
        return tidy;
    }
    // A game that couldn't be turned at first may be free once others are.
    for _ in 0..3 {
        let mut turned = false;
        for (index, game) in field.left.iter().enumerate() {
            let Some(usual) = expected(field, index) else {
                continue;
            };
            if game.has(ours) || game.has(theirs) || tidy.finish[index] == usual {
                continue;
            }
            let was = tidy.finish[index];
            tidy.finish[index] = usual;
            if check(field, ours, theirs, &tidy) {
                turned = true;
            } else {
                tidy.finish[index] = was;
            }
        }
        if !turned {
            break;
        }
    }
    tidy
}

/// Why a round can't happen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Why {
    /// This team is out of the playoffs, by a certificate the checker
    /// accepted.
    Out(Team),
    /// No pair of seeds the two can still end on leads to the round. A seed
    /// is ruled out only by a certificate the checker accepted.
    Seeds,
    /// Every finish without a tie game was played, and none leads to it.
    EveryFinish,
}

/// What is known of one round.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// A checked scenario leads to it, or both teams are already in.
    Can,
    Cannot(Why),
    /// No finish was found and nothing rules it out.
    NotKnown,
}

/// Whether and how two teams can meet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answer {
    /// Each round the two could meet in, first to last: the three rounds of
    /// their conference, or the Super Bowl alone.
    pub rounds: Vec<(Round, Verdict)>,
    /// Every pair of seeds found that leads to a game, each checked and
    /// [`tidied`]. The earliest round first, then our best seed, then
    /// theirs.
    pub scenarios: Vec<Scenario>,
    /// Whether both teams have clinched a playoff spot.
    pub both_in: bool,
}

impl Answer {
    /// Whether some round can still happen.
    pub fn can(&self) -> bool {
        self.rounds
            .iter()
            .any(|(_, verdict)| *verdict == Verdict::Can)
    }

    /// Whether every round is ruled out.
    pub fn cannot(&self) -> bool {
        let ruled_out = |(_, verdict): &(Round, Verdict)| matches!(verdict, Verdict::Cannot(_));
        self.rounds.iter().all(ruled_out)
    }
}

/// How hard to look.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Work {
    /// With at most this many games left, every finish is played.
    pub every: usize,
    /// Otherwise, the finishes to try at random.
    pub tries: u32,
    /// And the finishes to try, in all, aiming at pairs of seeds still
    /// missing.
    pub aimed: u32,
}

impl Work {
    /// What a site build spends: a few seconds on four cores' worth of one.
    pub const BUILD: Work = Work {
        every: 17,
        tries: 150_000,
        aimed: 400_000,
    };
}

/// Where each team ended in one finish: its seed, or 0 outside the
/// playoffs. `None` for a conference with a tie left to a coin toss.
type Ended = [Option<[u8; 16]>; 2];

/// The finishes found for every pair of teams. Built once for the league,
/// since one finish seeds all of it.
pub struct Table {
    /// The finishes kept, each the first seen for some pair of seeds.
    kept: Vec<Vec<Outcome>>,
    /// For two teams of one conference (lower index first) and their seeds,
    /// the place in `kept` of a finish that ends on them.
    pairs: HashMap<(u8, u8, u8, u8), u32>,
    /// For two teams of different conferences (lower index first), a finish
    /// with both in the playoffs.
    both: HashMap<(u8, u8), u32>,
    /// Whether every finish without a tie game was played.
    pub every_finish: bool,
    /// How many finishes were played.
    pub played: u64,
    seeds: Vec<Vec<usize>>,
    states: Vec<State>,
}

/// A small generator with a fixed start, so a build gives the same page
/// twice.
struct Dice(u64);

impl Dice {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    /// A number below `limit`, which is above zero.
    fn below(&mut self, limit: usize) -> usize {
        let limit = u64::try_from(limit).unwrap_or(u64::MAX).max(1);
        usize::try_from((self.next() >> 11) % limit).unwrap_or(0)
    }
}

impl Table {
    /// Looks for finishes for every pair of teams, and works out what each
    /// team can still end on.
    pub fn search(field: &Field, work: Work) -> Table {
        let mut table = Table {
            kept: Vec::new(),
            pairs: HashMap::new(),
            both: HashMap::new(),
            every_finish: false,
            played: 0,
            seeds: Team::all()
                .map(|team| possible_seeds(field, team))
                .collect(),
            states: Team::all()
                .map(|team| state(field, team, Goal::Playoffs))
                .collect(),
        };
        let games = field.left.len();
        let mut finish = vec![Outcome::HomeWin; games];
        if games <= work.every {
            for mask in 0..1_u64 << games {
                for (index, result) in finish.iter_mut().enumerate() {
                    *result = side(mask >> index & 1 == 1);
                }
                table.note(field, &finish);
            }
            table.every_finish = true;
            return table;
        }
        let mut dice = Dice(0x9E37_79B9_7F4A_7C15);
        for round in 0..work.tries {
            // A third of the finishes toss a coin for each game. The rest
            // give every team a strength first, so that some teams win out
            // and others lose out far more often than coins would have it.
            let strengths: [u64; 32] = std::array::from_fn(|_| dice.next() >> 40);
            for (result, game) in finish.iter_mut().zip(&field.left) {
                let (home, away) = (strengths[game.home.index()], strengths[game.away.index()]);
                *result = match round % 3 {
                    0 => side(dice.next() >> 63 == 1),
                    1 => side(home > away),
                    _ => side(dice.next() % (home + away + 2) <= home),
                };
            }
            table.note(field, &finish);
        }
        table.aim(field, work.aimed, &mut dice);
        table
    }

    /// Plays one finish and keeps it for every pair of seeds it is the
    /// first to end on.
    fn note(&mut self, field: &Field, finish: &[Outcome]) -> Ended {
        self.played += 1;
        let ended = ended(field, finish);
        let mut place = None;
        let mut keep = |kept: &mut Vec<Vec<Outcome>>| {
            *place.get_or_insert_with(|| {
                kept.push(finish.to_vec());
                u32::try_from(kept.len() - 1).unwrap_or(u32::MAX)
            })
        };
        for (conference, seeds) in ended.iter().enumerate() {
            let Some(seeds) = seeds else { continue };
            for i in 0..16 {
                for j in i + 1..16 {
                    if seeds[i] == 0 || seeds[j] == 0 {
                        continue;
                    }
                    let key = (
                        team_at(conference, i),
                        team_at(conference, j),
                        seeds[i],
                        seeds[j],
                    );
                    if !self.pairs.contains_key(&key) {
                        let at = keep(&mut self.kept);
                        self.pairs.insert(key, at);
                    }
                }
            }
        }
        if let [Some(first), Some(second)] = ended {
            for i in (0..16).filter(|&i| first[i] != 0) {
                for j in (0..16).filter(|&j| second[j] != 0) {
                    let key = (team_at(0, i), team_at(1, j));
                    if !self.both.contains_key(&key) {
                        let at = keep(&mut self.kept);
                        self.both.insert(key, at);
                    }
                }
            }
        }
        ended
    }

    /// Looks for the pairs of seeds that each team can end on alone and no
    /// finish has shown together: from a random finish, one game at a time
    /// is turned around, and the change is kept when the two are no further
    /// from the seeds aimed at.
    fn aim(&mut self, field: &Field, mut budget: u32, dice: &mut Dice) {
        let games = field.left.len();
        let mut missing = Vec::new();
        for i in 0..32_u8 {
            for j in i + 1..32 {
                if i / 16 != j / 16 {
                    continue;
                }
                for &a in &self.seeds[usize::from(i)] {
                    for &b in &self.seeds[usize::from(j)] {
                        let key = (i, j, small(a), small(b));
                        if a != b && !self.pairs.contains_key(&key) {
                            missing.push(key);
                        }
                    }
                }
            }
        }
        if missing.is_empty() || games == 0 {
            return;
        }
        let each = (budget / u32::try_from(missing.len()).unwrap_or(u32::MAX)).clamp(40, 1_500);
        let past = u8::try_from(DIVISION_SEEDS + field.wild_cards + 1).unwrap_or(u8::MAX);
        for key in missing {
            if budget < each {
                return;
            }
            budget -= each;
            if self.pairs.contains_key(&key) {
                continue;
            }
            let (i, j, a, b) = key;
            let conference = usize::from(i / 16);
            let far = |ended: &Ended| {
                let Some(seeds) = &ended[conference] else {
                    return u8::MAX;
                };
                let at = |team: u8| match seeds[usize::from(team % 16)] {
                    0 => past,
                    seed => seed,
                };
                at(i).abs_diff(a) + at(j).abs_diff(b)
            };
            let mut finish: Vec<Outcome> =
                (0..games).map(|_| side(dice.next() >> 63 == 1)).collect();
            let mut now = far(&self.note(field, &finish));
            for _ in 1..each {
                if now == 0 {
                    break;
                }
                let game = dice.below(games);
                finish[game] = other(finish[game]);
                let then = far(&self.note(field, &finish));
                if then <= now {
                    now = then;
                } else {
                    finish[game] = other(finish[game]);
                }
            }
        }
    }

    /// Whether and how `ours` and `theirs` can meet. Every scenario in the
    /// answer passed [`check`].
    pub fn answer(&self, field: &Field, ours: Team, theirs: Team) -> Answer {
        let state = |team: Team| self.states[team.index()];
        let both_in = state(ours) == State::Clinched && state(theirs) == State::Clinched;
        let out = [ours, theirs]
            .into_iter()
            .find(|&team| state(team) == State::Out);
        let ruled_out = |seeds_say_no: bool| match out {
            Some(team) => Verdict::Cannot(Why::Out(team)),
            None if self.every_finish => Verdict::Cannot(Why::EveryFinish),
            None if seeds_say_no => Verdict::Cannot(Why::Seeds),
            None => Verdict::NotKnown,
        };
        let (low, high, swapped) = if ours.index() < theirs.index() {
            (ours, theirs, false)
        } else {
            (theirs, ours, true)
        };
        let scenario = |a: u8, b: u8, at: u32| {
            let (ours_seed, theirs_seed) = if swapped { (b, a) } else { (a, b) };
            let scenario = Scenario {
                ours: usize::from(ours_seed),
                theirs: usize::from(theirs_seed),
                finish: self.kept.get(usize::try_from(at).ok()?)?.clone(),
            };
            check(field, ours, theirs, &scenario).then(|| tidied(field, ours, theirs, &scenario))
        };
        let (i, j) = (small(low.index()), small(high.index()));
        if ours.conference() != theirs.conference() {
            let found = self.both.get(&(i, j)).and_then(|&at| {
                let finish = self.kept.get(usize::try_from(at).ok()?)?;
                let ended = ended(field, finish);
                let seed = |team: Team| ended[team.index() / 16].map(|s| s[team.index() % 16]);
                let (a, b) = (seed(low)?, seed(high)?);
                scenario(a, b, at)
            });
            let verdict = if both_in || found.is_some() {
                Verdict::Can
            } else {
                ruled_out(false)
            };
            return Answer {
                rounds: vec![(Round::SuperBowl, verdict)],
                scenarios: if both_in {
                    Vec::new()
                } else {
                    found.into_iter().collect()
                },
                both_in,
            };
        }
        let last = DIVISION_SEEDS + field.wild_cards;
        let mut scenarios: Vec<Scenario> = self
            .pairs
            .iter()
            .filter(|((x, y, _, _), _)| (*x, *y) == (i, j))
            .filter_map(|(&(_, _, a, b), &at)| scenario(a, b, at))
            .collect();
        let leads = |a: usize, b: usize, round: Round| {
            meetings(last, a, b)
                .iter()
                .any(|meeting| meeting.round == round)
        };
        // The earliest round first, then our best seed, then theirs.
        scenarios.sort_by_key(|s| {
            let first = meetings(last, s.ours, s.theirs).first().map(|m| m.round);
            (first, s.ours, s.theirs)
        });
        let rounds = Round::CONFERENCE
            .into_iter()
            .filter(|&round| (1..=last).any(|a| (1..=last).any(|b| leads(a, b, round))))
            .map(|round| {
                let shown = scenarios.iter().any(|s| leads(s.ours, s.theirs, round));
                let open = self.seeds[ours.index()].iter().any(|&a| {
                    self.seeds[theirs.index()]
                        .iter()
                        .any(|&b| leads(a, b, round))
                });
                let verdict = if shown {
                    Verdict::Can
                } else {
                    ruled_out(!open)
                };
                (round, verdict)
            })
            .collect();
        Answer {
            rounds,
            scenarios,
            both_in,
        }
    }
}

fn side(away: bool) -> Outcome {
    if away {
        Outcome::AwayWin
    } else {
        Outcome::HomeWin
    }
}

fn other(outcome: Outcome) -> Outcome {
    side(outcome == Outcome::HomeWin)
}

fn small(number: usize) -> u8 {
    u8::try_from(number).unwrap_or(u8::MAX)
}

/// The team at place `index` of `conference`, by [`Team::index`]: a
/// conference's 16 teams follow each other.
fn team_at(conference: usize, index: usize) -> u8 {
    small(conference * 16 + index)
}

/// Where every team ends in `finish`.
fn ended(field: &Field, finish: &[Outcome]) -> Ended {
    let standings = played(field, |index| finish[index]);
    let mut ended: Ended = [None, None];
    for conference in bear_down_core::Conference::ALL {
        let mut coin = false;
        let seeds = standings.seeds_traced(conference, field.wild_cards, &mut |_| 0, &mut |tie| {
            coin |= unsettled(&tie, true);
        });
        if coin {
            continue;
        }
        let Some(first) = seeds.first() else { continue };
        let mut places = [0_u8; 16];
        for (seed, team) in seeds.iter().enumerate() {
            places[team.index() % 16] = small(seed + 1);
        }
        ended[first.index() / 16] = Some(places);
    }
    ended
}
