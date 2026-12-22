//! The inputs key: one hash of everything a guide's numbers come from
//! (decision 0019 points 1 and 2). Two builds with the same key give the
//! same odds, so a run whose key matches the live guide's has nothing new
//! to compute (`bear_down stale`).
//!
//! The key covers:
//!
//! - **the schedule**: every game in `games.csv` as the simulator reads it,
//!   so a new final, a corrected score, a moved betting line or a flexed
//!   game each change it;
//! - **the model**: [`bear_down_core::MODEL_VERSION`];
//! - **the simulator**: the `bear_down/core` source, hashed by `build.rs`;
//! - **the simulation count**, which `--simulations` can change from
//!   [`bear_down_core::sim::DEFAULT_SIMULATIONS`].
//!
//! It is the first 128 bits of a SHA-384 of those, as 32 lowercase hex
//! digits (risk decision 0002 point 2 names SHA-384 for new hashing).
//! Anything new that moves a published number joins the key in the PR that
//! adds it.

use std::fmt::Write as _;

use bear_down_core::Schedule;
use sha2::{Digest, Sha384};

/// The hash of the `bear_down/core` source this binary was built from.
pub const SIMULATOR: &str = env!("BEAR_DOWN_CORE_SOURCE");

/// The simulator's hash as guides name it: its first 128 bits, as 32
/// lowercase hex digits, like the key.
#[must_use]
pub fn simulator() -> &'static str {
    SIMULATOR.get(..32).unwrap_or(SIMULATOR)
}

/// What a key is made of; [`Inputs::key`] hashes it.
#[derive(Debug, Clone, Copy)]
pub struct Inputs<'a> {
    pub schedule: &'a Schedule,
    pub model: &'a str,
    pub simulator: &'a str,
    /// The seasons simulated; `None` is the default count.
    pub simulations: Option<u32>,
}

impl<'a> Inputs<'a> {
    /// The inputs this binary would use for `schedule`.
    pub fn now(schedule: &'a Schedule, simulations: Option<u32>) -> Self {
        Inputs {
            schedule,
            model: bear_down_core::MODEL_VERSION,
            simulator: SIMULATOR,
            simulations,
        }
    }

    /// The key, as 32 lowercase hex digits.
    pub fn key(&self) -> String {
        let simulations = self
            .simulations
            .unwrap_or(bear_down_core::sim::DEFAULT_SIMULATIONS);
        let mut text = format!(
            "bear_down inputs 1\nmodel {}\nsimulator {}\nsimulations {simulations}\n",
            self.model, self.simulator
        );
        // Every field of every game, in the schedule's own order (season,
        // week, date, id). The derived `Debug` form names each field, so a
        // field added to `Game` joins the key, and changing `Game` changes
        // the simulator's hash anyway.
        for game in self.schedule.games() {
            let _ = writeln!(text, "game {game:?}");
        }
        hex(&text)
    }
}

/// The key `bear_down` writes into every guide it builds from `schedule`.
pub fn key(schedule: &Schedule, simulations: Option<u32>) -> String {
    Inputs::now(schedule, simulations).key()
}

/// The key of a provisional computation (fast-guide-refresh step 4): `key`
/// is the key of the schedule with our live feed's finals filled in, and
/// `games` names those finals. It is never the key nflverse's own
/// `games.csv` makes once it has the same scores, so the provisional rows
/// and the later nflverse-only rows are two computations, and only the
/// second can become current (decision 0019 point 5).
pub fn provisional_key(key: &str, games: &[String]) -> String {
    let mut text = format!("bear_down provisional 1\nkey {key}\n");
    for game in games {
        let _ = writeln!(text, "live final {game}");
    }
    hex(&text)
}

/// The first 128 bits of the SHA-384 of `text`, as 32 lowercase hex digits.
fn hex(text: &str) -> String {
    Sha384::digest(text.as_bytes())
        .iter()
        .take(16)
        .fold(String::new(), |mut hex, byte| {
            let _ = write!(hex, "{byte:02x}");
            hex
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEADER: &str = "game_id,season,game_type,week,gameday,gametime,away_team,away_score,home_team,home_score,location,spread_line,div_game";

    /// A small week: one final, the Bears' game as given, one unplayed.
    fn schedule(bears: &str) -> Schedule {
        let csv = format!(
            "{HEADER}\n\
             2026_13_KC_LA,2026,REG,13,2026-12-03,20:15,KC,17,LA,10,Home,-2.5,0\n\
             {bears}\n\
             2026_13_DAL_SEA,2026,REG,13,2026-12-07,16:25,DAL,,SEA,,Home,3,0\n"
        );
        match Schedule::parse(&csv) {
            Ok(schedule) => schedule,
            Err(error) => panic!("the test schedule should parse: {error}"),
        }
    }

    const UNPLAYED: &str = "2026_13_JAX_CHI,2026,REG,13,2026-12-06,13:00,JAX,,CHI,,Home,-3.5,0";

    fn key_of(bears: &str) -> String {
        Inputs {
            schedule: &schedule(bears),
            model: "2026-12-05",
            simulator: "abc",
            simulations: None,
        }
        .key()
    }

    #[test]
    fn the_same_inputs_give_the_same_key() {
        assert_eq!(key_of(UNPLAYED), key_of(UNPLAYED));
        let key = key_of(UNPLAYED);
        assert_eq!(key.len(), 32);
        assert!(
            key.bytes()
                .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
        );
    }

    #[test]
    fn the_order_of_games_csv_does_not_matter() {
        let csv = |rows: [&str; 2]| format!("{HEADER}\n{}\n{}\n", rows[0], rows[1]);
        let other = "2026_13_DAL_SEA,2026,REG,13,2026-12-07,16:25,DAL,,SEA,,Home,3,0";
        let parse = |text: String| match Schedule::parse(&text) {
            Ok(schedule) => key(&schedule, None),
            Err(error) => panic!("should parse: {error}"),
        };
        assert_eq!(parse(csv([UNPLAYED, other])), parse(csv([other, UNPLAYED])));
    }

    #[test]
    fn a_new_final_changes_the_key() {
        let final_ = "2026_13_JAX_CHI,2026,REG,13,2026-12-06,13:00,JAX,13,CHI,27,Home,-3.5,0";
        assert_ne!(key_of(UNPLAYED), key_of(final_));
    }

    #[test]
    fn a_corrected_score_changes_the_key() {
        let final_ = "2026_13_JAX_CHI,2026,REG,13,2026-12-06,13:00,JAX,13,CHI,27,Home,-3.5,0";
        let corrected = "2026_13_JAX_CHI,2026,REG,13,2026-12-06,13:00,JAX,13,CHI,24,Home,-3.5,0";
        assert_ne!(key_of(final_), key_of(corrected));
    }

    #[test]
    fn a_provisional_key_is_never_the_nflverse_key_for_the_same_scores() {
        let final_ = "2026_13_JAX_CHI,2026,REG,13,2026-12-06,13:00,JAX,13,CHI,27,Home,-3.5,0";
        let nflverse = key_of(final_);
        let games = vec!["2026_13_JAX_CHI".to_string()];
        let provisional = provisional_key(&nflverse, &games);
        assert_ne!(provisional, nflverse);
        assert_eq!(provisional.len(), 32);
        assert_eq!(provisional, provisional_key(&nflverse, &games));
        assert_ne!(provisional, provisional_key(&key_of(UNPLAYED), &games));
    }

    #[test]
    fn a_moved_betting_line_changes_the_key() {
        let moved = "2026_13_JAX_CHI,2026,REG,13,2026-12-06,13:00,JAX,,CHI,,Home,-4.5,0";
        assert_ne!(key_of(UNPLAYED), key_of(moved));
    }

    #[test]
    fn a_new_game_on_the_schedule_changes_the_key() {
        let base = schedule(UNPLAYED);
        let mut games = base.games().to_vec();
        let mut playoff = games[0].clone();
        playoff.id = "2026_19_LA_KC".to_string();
        playoff.week = 19;
        playoff.score = None;
        games.push(playoff);
        assert_ne!(key(&base, None), key(&Schedule::from_games(games), None));
    }

    #[test]
    fn a_new_model_version_changes_the_key() {
        let schedule = schedule(UNPLAYED);
        let inputs = Inputs::now(&schedule, None);
        let newer = Inputs {
            model: "2099-01-01",
            ..inputs
        };
        assert_ne!(inputs.key(), newer.key());
    }

    #[test]
    fn a_change_to_the_simulator_changes_the_key() {
        let schedule = schedule(UNPLAYED);
        let inputs = Inputs::now(&schedule, None);
        let changed = Inputs {
            simulator: "a different core tree",
            ..inputs
        };
        assert_ne!(inputs.key(), changed.key());
    }

    #[test]
    fn guides_name_the_simulator_in_32_hex_digits() {
        assert_eq!(simulator().len(), 32);
        assert!(SIMULATOR.starts_with(simulator()));
    }

    #[test]
    fn a_different_simulation_count_changes_the_key() {
        let schedule = schedule(UNPLAYED);
        assert_ne!(key(&schedule, None), key(&schedule, Some(2_000)));
        assert_eq!(
            key(&schedule, None),
            key(&schedule, Some(bear_down_core::sim::DEFAULT_SIMULATIONS)),
            "the default count, given or not, is one input"
        );
    }

    #[test]
    fn the_simulator_hash_is_built_in() {
        assert_eq!(SIMULATOR.len(), 96, "a SHA-384 in hex: {SIMULATOR}");
    }
}
