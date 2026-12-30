//! Random finishes of the whole league, played once and read by every team:
//! where a game changes a seed, and which finishes sit at a goal's edge.
//! Part of the search ([`crate::pair_search`]), and not trusted.

use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use bear_down_core::{Conference, Outcome, Team};

use crate::field::{DIVISION_SEEDS, Field, Goal};
use crate::pair::{PairClaim, breaks};
use crate::pair_search::{Dice, SEED};
use crate::rules::played;

/// Random finishes, each with every one of this week's games as a home win
/// and as an away win: where each goal's value changes. One sample serves
/// every team.
pub struct Sample {
    /// This week's games, by their place in [`Field::left`].
    games: Vec<usize>,
    finishes: Vec<Vec<Outcome>>,
    /// Up to [`KEPT`] finishes (their place in `finishes`) in which the
    /// home win is worth more, and as many in which the away win is, by
    /// game, team and seed.
    shows: Vec<[Vec<u32>; 2]>,
    /// Finishes in which a team is on a seed or just past it and level with
    /// the team across, by team and seed.
    edge: Vec<Vec<u32>>,
}

/// How many finishes are drawn.
const DRAWN: u32 = 1_500;

/// How many finishes at a goal's edge are kept.
const EDGES: usize = 12;

/// How many finishes are kept for one answer. A seed taken with a coin toss
/// is not one, so the first may not do.
const KEPT: usize = 4;

/// How many fields' samples are kept, the last asked for first.
const FIELDS: usize = 8;

const SEEDS: usize = DIVISION_SEEDS + 3;

type Slot = (Field, Arc<OnceLock<Arc<Sample>>>);

/// The samples of the last [`FIELDS`] fields asked about. Tests and past
/// weeks ask about several side by side, and with room for one alone every
/// question drew its sample again.
pub(crate) struct Recent(Mutex<Vec<Slot>>);

impl Recent {
    pub(crate) const fn new() -> Recent {
        Recent(Mutex::new(Vec::new()))
    }

    pub(crate) fn of(&self, field: &Field) -> Arc<Sample> {
        let slot = {
            let mut recent = self.0.lock().unwrap_or_else(PoisonError::into_inner);
            let known = recent.iter().position(|(known, _)| known == field);
            let (known, slot) = match known {
                Some(place) => recent.remove(place),
                None => (field.clone(), Arc::default()),
            };
            recent.truncate(FIELDS - 1);
            recent.insert(0, (known, Arc::clone(&slot)));
            slot
        };
        // Drawn outside the lock, so only the same field's askers wait.
        Arc::clone(slot.get_or_init(|| Arc::new(Sample::draw(field))))
    }
}

impl Sample {
    /// `field`'s sample, drawn once and kept for the next team.
    pub fn of(field: &Field) -> Arc<Sample> {
        static RECENT: Recent = Recent::new();
        RECENT.of(field)
    }

    fn draw(field: &Field) -> Sample {
        let games: Vec<usize> = (0..field.left.len())
            .filter(|&index| Some(field.left[index].week) == field.week)
            .collect();
        let mut sample = Sample {
            shows: vec![Default::default(); games.len() * 32 * SEEDS],
            edge: vec![Vec::new(); 32 * SEEDS],
            finishes: Vec::new(),
            games,
        };
        let mut dice = Dice(SEED);
        for finish in 0..DRAWN {
            let results: Vec<Outcome> = field.left.iter().map(|_| dice.result()).collect();
            sample.edges(field, &results, finish);
            for place in 0..sample.games.len() {
                sample.play(field, &results, place, finish);
            }
            sample.finishes.push(results);
        }
        sample
    }

    fn edges(&mut self, field: &Field, results: &[Outcome], finish: u32) {
        let standings = played(field, |index| results[index]);
        for conference in [Conference::Afc, Conference::Nfc] {
            // One more than get in, for the last seed's edge.
            let seeds = standings.seeds(conference, field.wild_cards + 1, &mut |_| 0);
            for (index, pair) in seeds.windows(2).enumerate() {
                let records = [pair[0], pair[1]].map(|team| standings.record(team));
                if records[0].cmp_pct(records[1]) != std::cmp::Ordering::Equal {
                    continue;
                }
                for team in pair {
                    let kept = &mut self.edge[team.index() * SEEDS + index];
                    if kept.len() < EDGES {
                        kept.push(finish);
                    }
                }
            }
        }
    }

    /// Every finish drawn.
    pub fn finishes(&self) -> &[Vec<Outcome>] {
        &self.finishes
    }

    /// The drawn finishes in which `team` sits at `goal`'s edge.
    pub fn at_the_edge(&self, field: &Field, team: Team, goal: Goal) -> Vec<Vec<Outcome>> {
        let seed = goal.seed(field.wild_cards);
        self.edge[team.index() * SEEDS + seed - 1]
            .iter()
            .map(|&finish| self.finishes[finish as usize].clone())
            .collect()
    }

    fn play(&mut self, field: &Field, results: &[Outcome], place: usize, finish: u32) {
        let game = self.games[place];
        let seeds = [Outcome::HomeWin, Outcome::AwayWin].map(|result| {
            let standings = played(field, |index| {
                if index == game {
                    result
                } else {
                    results[index]
                }
            });
            let mut at = [SEEDS + 1; 32];
            for conference in [Conference::Afc, Conference::Nfc] {
                let seeds = standings.seeds(conference, field.wild_cards, &mut |_| 0);
                for (index, team) in seeds.into_iter().enumerate() {
                    at[team.index()] = index + 1;
                }
            }
            at
        });
        for team in Team::all() {
            let [home, away] = [seeds[0][team.index()], seeds[1][team.index()]];
            // Between the two seeds the goals differ.
            for seed in home.min(away)..home.max(away).min(SEEDS + 1) {
                let shows = &mut self.shows[(place * 32 + team.index()) * SEEDS + seed - 1];
                let kept = &mut shows[usize::from(away < home)];
                if kept.len() < KEPT {
                    kept.push(finish);
                }
            }
        }
    }

    /// A drawn finish that breaks `claim`, a home win against an away win.
    pub fn breaks(&self, field: &Field, claim: PairClaim) -> Option<Vec<Outcome>> {
        let place = self.games.iter().position(|&game| game == claim.game)?;
        let seed = claim.goal.seed(field.wild_cards);
        let shows = &self.shows[(place * 32 + claim.team.index()) * SEEDS + seed - 1];
        // The finishes in which the worse result is worth more.
        shows[usize::from(claim.worse == Outcome::AwayWin)]
            .iter()
            .map(|&finish| &self.finishes[finish as usize])
            .find(|results| breaks(field, claim, results))
            .cloned()
    }
}
