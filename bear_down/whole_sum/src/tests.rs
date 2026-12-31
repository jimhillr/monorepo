//! The sum against a plain listing of every finish, ranked by the
//! standings code in `core` with all of the league's steps.

use bear_down_core::standings::Conference;
use bear_down_core::{Outcome, Schedule, Standings, Team};

use crate::part::{Seeds, Sum, Whole};
use crate::seed::OUT;
use crate::{Fixture, League};

/// Every 2002 to 2025 game; see `core/fixtures/README.md`.
const SEASONS: &str = include_str!("../../core/fixtures/seasons.csv");

/// How the games that aren't left open ended.
#[derive(Clone, Copy)]
enum Played {
    /// As they did.
    Really,
    /// The home team won, which leaves most teams near eight wins and many
    /// ties.
    HomeWon,
    /// A made-up mix.
    Mixed,
}

/// 2024 with the games `open` picks left to play.
#[expect(
    clippy::expect_used,
    reason = "a check may stop on a fixture that is not a season"
)]
fn season(played: Played, open: impl Fn(usize) -> bool) -> Vec<Fixture> {
    let schedule = Schedule::parse(SEASONS).expect("the fixture parses");
    let season = schedule.season(2024).expect("2024 is there");
    let mut fixtures = crate::fixtures(&season, |_, _| 0.5).expect("2024 has no tie");
    for (index, fixture) in fixtures.iter_mut().enumerate() {
        let (home, away) = (fixture.home.index(), fixture.away.index());
        fixture.chance = if open(index) {
            0.3 + 0.1 * (index % 5) as f64
        } else {
            match played {
                Played::Really => fixture.chance,
                Played::HomeWon => 1.0,
                Played::Mixed => ((home * 7 + away * 13 + index) % 2) as f64,
            }
        };
    }
    fixtures
}

/// Each team's chance of each seed, by listing every finish.
fn listed(fixtures: &[Fixture]) -> Vec<Seeds> {
    let mut standings = Standings::new();
    let mut open = Vec::new();
    for fixture in fixtures {
        if fixture.chance == 1.0 {
            standings.add_result(fixture.home, fixture.away, Outcome::HomeWin);
        } else if fixture.chance == 0.0 {
            standings.add_result(fixture.home, fixture.away, Outcome::AwayWin);
        } else {
            open.push(fixture);
        }
    }
    let mut seeds = vec![[0.0; OUT + 1]; 32];
    for finish in 0..1_u32 << open.len() {
        let mut standings = standings.clone();
        let mut chance = 1.0;
        for (number, game) in open.iter().enumerate() {
            if finish >> number & 1 == 1 {
                standings.add_result(game.home, game.away, Outcome::HomeWin);
                chance *= game.chance;
            } else {
                standings.add_result(game.home, game.away, Outcome::AwayWin);
                chance *= 1.0 - game.chance;
            }
        }
        for conference in Conference::ALL {
            let order = standings.seeds(conference, 3, &mut |_| 0);
            for team in conference.teams() {
                let seed = order
                    .iter()
                    .position(|&other| other == team)
                    .map_or(OUT, |at| at + 1);
                seeds[team.index()][seed] += chance;
            }
        }
    }
    seeds
}

/// Every team's sum, with up to `leave` of the least likely lines dropped.
#[expect(
    clippy::expect_used,
    reason = "a check may stop on a fixture that is not a season"
)]
fn summed(fixtures: &[Fixture], leave: f64) -> Vec<(Team, Sum)> {
    let mut sums = Vec::new();
    for conference in Conference::ALL {
        let league = League::new(conference, fixtures).expect("2024 has the league's shape");
        let whole = Whole::new(&league);
        for (number, &team) in league.teams.iter().enumerate() {
            sums.push((team, whole.all(number, leave)));
        }
    }
    sums
}

/// Holds the sum to the listing. Returns how many of the chances the sum
/// gives exactly, and how many it leaves a gap in.
fn check(fixtures: &[Fixture], leave: f64) -> (usize, usize) {
    let truth = listed(fixtures);
    let (mut exact, mut open) = (0, 0);
    for (team, sum) in summed(fixtures, leave) {
        let all: f64 = sum.best.iter().sum();
        assert!(
            (all - 1.0).abs() < 1e-12,
            "{}: the chances add up to {all}",
            team.abbr()
        );
        for seed in 1..OUT {
            let real: f64 = truth[team.index()][..=seed].iter().sum();
            let (least, most) = sum.reach(seed);
            assert!(
                least - 1e-12 <= real && real <= most + 1e-12,
                "{} seed {seed}: {real} is outside {least} to {most}",
                team.abbr()
            );
            if most - least < 1e-12 {
                exact += 1;
            } else {
                open += 1;
            }
        }
    }
    (exact, open)
}

#[test]
fn the_sum_holds_the_real_last_week() {
    // Week 18 of 2024: the last 16 games.
    let (exact, open) = check(&season(Played::Really, |index| index >= 256), 0.0);
    assert!(exact > open, "{exact} exact, {open} open");
}

#[test]
fn the_sum_holds_games_from_all_over_a_season() {
    for played in [Played::Really, Played::HomeWon, Played::Mixed] {
        for start in [0, 5, 11] {
            let (exact, open) = check(&season(played, |index| index % 19 == start), 0.0);
            assert!(exact + open == 32 * 7);
        }
    }
}

#[test]
fn dropping_unlikely_lines_only_widens_the_gap() {
    let fixtures = season(Played::Mixed, |index| index % 19 == 5);
    let (exact, open) = check(&fixtures, 0.0);
    let (fewer, more) = check(&fixtures, 0.2);
    assert!(
        fewer < exact && more > open,
        "{exact} and {open}, then {fewer} and {more}"
    );
}
