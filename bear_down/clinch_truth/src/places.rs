//! Where every team ends in one finish: the ground truth. It reads only the
//! standings code in `core`, nothing of the calculator it judges. A tie that
//! ends on a coin toss is played every way the toss can go, so a team's
//! place is a set.

use bear_down_core::standings::Conference;
use bear_down_core::{Standings, Team};

use crate::finish::Dice;

/// The places a team can end on: bit 0 for the No. 1 seed, bit 1 for the
/// No. 2, and so on, and [`OUT`] for no playoff spot.
pub type Places = u8;

/// Out of the playoffs.
pub const OUT: Places = 1 << 7;

/// Every place that is `seed` or better.
pub fn or_better(seed: usize) -> Places {
    ((1_u16 << seed.min(7)) - 1) as Places
}

/// The place that is exactly `seed`.
pub fn exactly(seed: usize) -> Places {
    if (1..=7).contains(&seed) {
        1 << (seed - 1)
    } else {
        0
    }
}

/// The most ways of tossing the coins to play for one finish of a real season,
/// more than any has needed.
pub const TOSSES: usize = 64;

/// The same for a made-up short season, which has so many ties that the ways
/// run into the thousands.
pub const FEW_TOSSES: usize = 4;

/// Every team's places in these final `standings`, over the ways the coin
/// tosses can go: all of them when there are no more than `most` for a conference. Past
/// that the last quarter of `most` is drawn at random. Each is a way the
/// season can really end, so what is left out never makes a right answer look
/// wrong.
pub fn places(standings: &Standings, wild_cards: usize, most: usize) -> [Places; 32] {
    let mut all = [0; 32];
    for conference in Conference::ALL {
        // The tosses to make first in the next run, then heads all the way.
        let mut script: Vec<usize> = Vec::new();
        let mut dice = Dice::new(1);
        for run in 0..most {
            let drawn = run >= most - most.div_ceil(4);
            let mut sides: Vec<usize> = Vec::new();
            let seeds = standings.seeds(conference, wild_cards, &mut |tied| {
                let toss = if drawn {
                    dice.roll(tied as u64) as usize
                } else {
                    script.get(sides.len()).copied().unwrap_or(0)
                };
                sides.push(tied);
                toss
            });
            let mut now = [OUT; 32];
            for (index, team) in seeds.iter().enumerate() {
                now[team.index()] = 1 << index;
            }
            for team in conference.teams() {
                all[team.index()] |= now[team.index()];
            }
            if drawn {
                continue;
            }
            // The last toss that has a side left to try.
            script.resize(sides.len(), 0);
            while let Some(last) = script.pop() {
                if last + 1 < sides[script.len()] {
                    script.push(last + 1);
                    break;
                }
            }
            if script.is_empty() {
                break;
            }
        }
    }
    all
}

/// `places` in words, for a report.
pub fn words(places: Places) -> String {
    let mut words: Vec<String> = (1..=7)
        .filter(|&seed| places & exactly(seed) != 0)
        .map(|seed| format!("seed {seed}"))
        .collect();
    if places & OUT != 0 {
        words.push("out".to_string());
    }
    words.join(" or ")
}

/// Every team in `conference` but `team`.
pub fn others(team: Team) -> impl Iterator<Item = Team> {
    team.conference()
        .teams()
        .filter(move |&other| other != team)
}
