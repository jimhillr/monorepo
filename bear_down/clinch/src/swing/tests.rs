//! The method against a plain listing of every finish, and against the
//! plan's counts for week 1 of 2026.

use bear_down_core::{Conference, Schedule, Season, Team};

use super::league::{Game, Games, Odds};
use super::{BASIS, Refusal, SEEDS, Swing, Swings, swings, work_out};
use crate::curve::{YEARLY, Yearly};
use crate::tests::{Dice, seasons};

/// Every 2026 game, with the scores of the first 15 weeks.
const THIS_SEASON: &str = include_str!("../../../core/fixtures/season-2026-week-15.csv");

fn yearly() -> Yearly {
    Yearly::parse(YEARLY).unwrap_or_else(|error| panic!("{error}"))
}

fn season(schedule: &Schedule, year: u16) -> Season<'_> {
    schedule
        .season(year)
        .unwrap_or_else(|| panic!("no {year} season"))
}

/// `year` with made-up results, except for `open` games with made-up chances.
fn made_up(year: u16, open: usize, seed: u64) -> (Games, Vec<usize>) {
    let schedule = seasons();
    let mut dice = Dice(seed);
    let Ok(mut games) = Games::new(&season(&schedule, year), |_, _, _| 0.5) else {
        panic!("{year} should have the league's shape");
    };
    let sure = |win: bool| Odds {
        win: f64::from(u8::from(win)),
        loss: f64::from(u8::from(!win)),
    };
    for game in &mut games.0 {
        game.odds = sure(dice.roll(2) == 0);
        game.left = false;
    }
    let mut left = Vec::new();
    while left.len() < open {
        let index = usize::try_from(dice.roll(games.0.len() as u64)).unwrap_or(0);
        if !left.contains(&index) {
            let win = [0.2, 0.35, 0.5, 0.6, 0.85][left.len() % 5];
            games.0[index].odds = Odds {
                win,
                loss: 1.0 - win,
            };
            games.0[index].left = true;
            left.push(index);
        }
    }
    (games, left)
}

/// A season with every game decided: `[a][b]` is a's wins over b.
type Results = [[u8; 32]; 32];

/// The short rules, played out in the plainest way there is. `toss` picks
/// one of some teams.
fn seed_by_hand(
    results: &Results,
    team: Team,
    toss: &mut dyn FnMut(usize) -> usize,
) -> Option<usize> {
    let sum = |team: Team, others: &mut dyn Iterator<Item = Team>| -> u8 {
        others.map(|o| results[team.index()][o.index()]).sum()
    };
    let wins = |t: Team| sum(t, &mut Team::all());
    let inside = |t: Team| sum(t, &mut t.conference().teams());
    let division = |t: Team| sum(t, &mut t.division().teams().into_iter());
    let mut ranked: Vec<Vec<Team>> = Vec::new();
    for d in team.conference().divisions() {
        let mut left = d.teams().to_vec();
        let mut order = Vec::new();
        while !left.is_empty() {
            let mut tied = left.clone();
            let keep = |tied: &mut Vec<Team>, score: &dyn Fn(Team) -> u8| {
                let best = tied.iter().map(|&t| score(t)).max();
                tied.retain(|&t| Some(score(t)) == best);
            };
            keep(&mut tied, &wins);
            loop {
                let before = tied.clone();
                keep(&mut tied, &|t| sum(t, &mut before.iter().copied()));
                if tied.len() == before.len() {
                    keep(&mut tied, &division);
                }
                if tied.len() == before.len() {
                    keep(&mut tied, &inside);
                }
                if tied.len() == before.len() {
                    break;
                }
            }
            let first = if tied.len() == 1 {
                tied[0]
            } else {
                tied[toss(tied.len())]
            };
            left.retain(|&t| t != first);
            order.push(first);
        }
        ranked.push(order);
    }
    let mut ahead = |rival: Team| {
        let head_to_head = |a: Team, b: Team| results[a.index()][b.index()];
        let one = (wins(rival), head_to_head(rival, team), inside(rival));
        let other = (wins(team), head_to_head(team, rival), inside(team));
        match one.cmp(&other) {
            std::cmp::Ordering::Greater => true,
            std::cmp::Ordering::Less => false,
            std::cmp::Ordering::Equal => toss(2) == 0,
        }
    };
    let (mut winners, mut others, mut position) = (0, 0, 0);
    for order in &ranked {
        if let Some(at) = order.iter().position(|&t| t == team) {
            position = at;
            continue;
        }
        winners += usize::from(ahead(order[0]));
        others += order[1..].iter().take_while(|&&t| ahead(t)).count();
    }
    let seed = if position == 0 {
        winners
    } else {
        3 + position + others
    };
    (seed < SEEDS).then_some(seed)
}

/// The chance of each seed over every way the tosses can fall.
fn every_toss(results: &Results, team: Team) -> [f64; SEEDS] {
    let mut seeds = [0.0; SEEDS];
    // The tosses so far: which way, out of how many.
    let mut script: Vec<(usize, usize)> = Vec::new();
    loop {
        let mut at = 0;
        let seed = seed_by_hand(results, team, &mut |sides| {
            if at == script.len() {
                script.push((0, sides));
            }
            at += 1;
            script[at - 1].0
        });
        if let Some(seed) = seed {
            seeds[seed] += script
                .iter()
                .map(|&(_, sides)| 1.0 / sides as f64)
                .product::<f64>();
        }
        // The next script: the last toss that has a side left takes it.
        while script.last().is_some_and(|&(way, sides)| way + 1 == sides) {
            script.pop();
        }
        match script.last_mut() {
            Some(last) => last.0 += 1,
            None => return seeds,
        }
    }
}

/// `games` with every finish listed: each team's seeds, and with each of the
/// `left` games won by the home team less lost.
fn listed(games: &Games, left: &[usize]) -> Vec<Vec<[f64; SEEDS]>> {
    let mut sums = vec![vec![[0.0; SEEDS]; left.len() + 1]; 32];
    for finish in 0..1_usize << left.len() {
        let mut results = [[0; 32]; 32];
        for (index, game) in games.0.iter().enumerate() {
            let home = match left.iter().position(|&l| l == index) {
                Some(bit) => finish >> bit & 1 == 1,
                None => game.odds.win == 1.0,
            };
            let (won, lost) = if home {
                (game.home, game.away)
            } else {
                (game.away, game.home)
            };
            results[won.index()][lost.index()] += 1;
        }
        let odds = |bit: usize| {
            let Game { odds, .. } = games.0[left[bit]];
            if finish >> bit & 1 == 1 {
                (odds.win, 1.0)
            } else {
                (odds.loss, -1.0)
            }
        };
        let chance = |except: Option<usize>| -> f64 {
            (0..left.len())
                .map(|bit| {
                    if Some(bit) == except {
                        odds(bit).1
                    } else {
                        odds(bit).0
                    }
                })
                .product()
        };
        for team in Team::all() {
            let seeds = every_toss(&results, team);
            for (which, sum) in sums[team.index()].iter_mut().enumerate() {
                let chance = chance(which.checked_sub(1));
                for (sum, seed) in sum.iter_mut().zip(seeds) {
                    *sum += chance * seed;
                }
            }
        }
    }
    sums
}

fn agree(ours: &[f64; SEEDS], listed: &[f64; SEEDS], what: &str) {
    for (ours, listed) in ours.iter().zip(listed) {
        assert!((ours - listed).abs() < 1e-12, "{what}: {ours} for {listed}");
    }
}

/// Every seed of every team, and what each game left does to it, against a
/// listing of all 256 finishes. Made-up results have far more level teams
/// than a real season.
#[test]
fn swings_are_what_every_finish_adds_up_to() {
    for (year, seed) in [(2020, 11), (2024, 12), (2025, 13)] {
        let (games, left) = made_up(year, 8, seed);
        let Ok((chances, found)) = work_out(&games, &left) else {
            panic!("{year} should be worked out");
        };
        let listed = listed(&games, &left);
        let moved = found
            .iter()
            .flat_map(|s| s.seeds)
            .filter(|c| c.abs() > 0.01);
        assert!(moved.count() > 25, "{year} should have games that matter");
        for team in Team::all() {
            agree(&chances[team.abbr()], &listed[team.index()][0], team.abbr());
            for (which, &game) in left.iter().enumerate() {
                let game = &games.0[game];
                let expected = &listed[team.index()][which + 1];
                let what = format!("{year} {team} {}", game.id);
                match found.iter().find(|s| s.team == team && s.game == game.id) {
                    Some(swing) => agree(&swing.seeds, expected, &what),
                    None => agree(&[0.0; SEEDS], expected, &what),
                }
            }
        }
    }
}

/// What each seed is worth when the home team wins 56.8% of games between
/// even teams (decision 0027, point 1).
const WORTH: [f64; SEEDS] = [0.1613, 0.0792, 0.0684, 0.0614, 0.0467, 0.0427, 0.0403];

fn worth(swing: &Swing) -> f64 {
    swing.seeds.iter().zip(WORTH).map(|(s, w)| s * w).sum()
}

/// The swings of 2026 before `week`.
fn this_season(week: u8) -> Swings {
    let Ok(full) = Schedule::parse(THIS_SEASON) else {
        panic!("the fixture should parse");
    };
    let Ok(schedule) = full.as_of(2026, week) else {
        panic!("2026 should go back to week {week}");
    };
    let past = seasons();
    match swings(
        &season(&schedule, 2026),
        Some(&season(&past, 2025)),
        &yearly(),
    ) {
        Ok(swings) => swings,
        Err(error) => panic!("{error}"),
    }
}

/// The team-games of a team's own, and the others.
fn own_and_other(found: &Swings) -> (Vec<&Swing>, Vec<&Swing>) {
    found
        .games
        .iter()
        .partition(|swing| swing.team == swing.home || swing.team == swing.away)
}

/// A real week: seven teams of a conference get in, and winning its own
/// game helps every team that can still get in.
#[test]
fn a_real_week_adds_up() {
    let found = this_season(14);
    assert_eq!((found.week, found.basis), (14, BASIS));
    for conference in Conference::ALL {
        let mut teams = [0.0; SEEDS];
        for team in conference.teams() {
            for (sum, chance) in teams.iter_mut().zip(found.chances[team.abbr()]) {
                *sum += chance;
            }
        }
        // Not quite 1: teams are compared two at a time, so in a circle of
        // ties two teams can both hold a seed, or nobody.
        assert!(
            teams.iter().all(|sum| (sum - 1.0).abs() < 0.05),
            "{conference:?}: {teams:?}"
        );
    }
    let (own, _) = own_and_other(&found);
    for swing in own {
        let better = if swing.team == swing.home { 1.0 } else { -1.0 };
        assert!(better * worth(swing) >= 0.0, "{swing:?}");
    }
}

/// The plan's table for week 1. The trial counted 209 sides, with the home
/// edge at neutral sites too; leaving it out of 49ers at Rams makes it 210.
#[test]
#[ignore = "3 minutes on four cores in a release build"]
fn week_one_of_2026_has_the_plans_counts() {
    let found = this_season(1);
    let (own, conference) = own_and_other(&found);
    assert_eq!((own.len(), conference.len()), (32, 288));
    assert!(
        own.iter()
            .all(|swing| (worth(swing) > 0.0) == (swing.team == swing.home))
    );
    let clear = conference
        .iter()
        .filter(|swing| worth(swing).abs() >= 0.0002)
        .count();
    assert_eq!(clear, 210);
}

#[test]
fn the_wrong_season_week_or_shape_is_refused() {
    let past = seasons();
    let mut yearly = yearly();
    let year = |year| season(&past, year);
    assert_eq!(
        swings(&year(2025), None, &yearly),
        Err(Refusal::AnotherSeason)
    );
    let refused = |yearly: &mut Yearly, year: u16, week: u8| {
        yearly.seasons.to = year - 1;
        let Ok(schedule) = past.as_of(year, week) else {
            panic!("{year} should go back to week {week}");
        };
        swings(&season(&schedule, year), None, yearly).err()
    };
    // Before week 15 the last week it takes is still to play.
    assert_eq!(refused(&mut yearly, 2024, 15), Some(Refusal::TooLate));
    assert_eq!(refused(&mut yearly, 2024, 18), Some(Refusal::TooLate));
    // Bills at Bengals was never played.
    assert_eq!(refused(&mut yearly, 2022, 5), Some(Refusal::Shape));
    // Two wild cards.
    assert_eq!(refused(&mut yearly, 2019, 5), Some(Refusal::Shape));
}

#[test]
fn every_season_with_seven_seeds_has_the_shape() {
    let past = seasons();
    for year in [2020, 2021, 2023, 2024, 2025] {
        let Ok(games) = Games::new(&season(&past, year), |_, _, _| 0.5) else {
            panic!("{year}");
        };
        for conference in Conference::ALL {
            assert!(
                super::league::Groups::new(conference, &games).is_ok(),
                "{year}"
            );
        }
    }
}

#[test]
fn the_basis_says_what_it_rests_on() {
    assert!(BASIS.contains("not a proof"));
    assert!(BASIS.contains("coin toss"));
}
