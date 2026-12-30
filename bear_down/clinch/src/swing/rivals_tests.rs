//! The rows against a plain listing of every finish, and against the
//! swings.

use bear_down_core::{Schedule, Team};

use super::league::Games;
use super::rivals::{Kind, LINES, Term, lines, rows, terms, worths};
use super::tests::{Results, THIS_SEASON, every_toss, made_up, season, yearly};
use super::{BASIS, SEEDS, swings};
use crate::tests::seasons;

/// One game's swing for one team, by which of the game's teams end next to
/// the team: neither, only the home team, only the away team, both.
type Kinds = [[f64; LINES]; 4];

/// `finish` of the `left` games: who beat whom, and each team's wins.
fn played(games: &Games, left: &[usize], finish: usize) -> (Results, [u8; 32]) {
    let mut results = [[0; 32]; 32];
    let mut wins = [0; 32];
    for (index, game) in games.0.iter().enumerate() {
        let home = match left.iter().position(|&l| l == index) {
            Some(bit) => finish >> bit & 1 == 1,
            None => game.odds.win > 0.5,
        };
        let (won, lost) = if home {
            (game.home, game.away)
        } else {
            (game.away, game.home)
        };
        results[won.index()][lost.index()] += 1;
        wins[won.index()] += 1;
    }
    (results, wins)
}

/// Every finish listed: for `team` and each of the `left` games, the swing
/// by kind of finish.
fn listed(games: &Games, left: &[usize], team: Team) -> Vec<Kinds> {
    let finishes: Vec<([f64; LINES], [u8; 32])> = (0..1_usize << left.len())
        .map(|finish| {
            let (results, wins) = played(games, left, finish);
            (lines(every_toss(&results, team)), wins)
        })
        .collect();
    let mut sums = vec![[[0.0; LINES]; 4]; left.len()];
    for (finish, (home_wins, wins)) in finishes.iter().enumerate() {
        for (bit, kinds) in sums.iter_mut().enumerate() {
            if finish >> bit & 1 == 0 {
                continue;
            }
            let game = &games.0[left[bit]];
            let (away_wins, _) = &finishes[finish ^ (1 << bit)];
            let chance: f64 = (0..left.len())
                .filter(|&other| other != bit)
                .map(|other| {
                    let odds = games.0[left[other]].odds;
                    if finish >> other & 1 == 1 {
                        odds.win
                    } else {
                        odds.loss
                    }
                })
                .product();
            // The game left out: the home team won it in this finish.
            let ours = wins[team.index()];
            let next = |rival: Team, without: u8| {
                rival.conference() == team.conference() && (without == ours || without + 1 == ours)
            };
            let home = next(game.home, wins[game.home.index()] - 1);
            let away = next(game.away, wins[game.away.index()]);
            let kind = usize::from(home) + 2 * usize::from(away);
            for line in 0..LINES {
                kinds[kind][line] += chance * (home_wins[line] - away_wins[line]);
            }
        }
    }
    sums
}

fn agree(ours: &[f64; LINES], listed: &[f64; LINES], sign: f64, what: &str) {
    for (ours, listed) in ours.iter().zip(listed) {
        assert!(
            (ours - sign * listed).abs() < 1e-12,
            "{what}: {ours} for {}",
            sign * listed
        );
    }
}

fn moves(lines: &[f64; LINES]) -> bool {
    lines.iter().any(|line| line.abs() > 1e-6)
}

/// Every part of every game for every team, against a listing of all 256
/// finishes of made-up seasons, which have far more level teams than a real
/// one. And the lemma itself: a finish with neither team next to ours moves
/// nothing.
#[test]
fn parts_are_what_every_finish_adds_up_to() {
    let mut seen = [0; 4];
    for (year, seed) in [(2020, 11), (2024, 12), (2025, 13)] {
        let (games, left) = made_up(year, 8, seed);
        for team in Team::all() {
            let Ok((_, found)) = terms(&games, team) else {
                panic!("{year} should be worked out");
            };
            let listed = listed(&games, &left, team);
            for (&index, [neither, home, away, both]) in left.iter().zip(&listed) {
                let game = &games.0[index];
                let what = format!("{year} {team} {}", game.id);
                if game.home == team || game.away == team {
                    continue;
                }
                agree(&[0.0; LINES], neither, 1.0, &what);
                let Some(term) = found.iter().find(|term| term.game == game.id) else {
                    // A game in the other conference.
                    assert!(!moves(home) && !moves(away) && !moves(both), "{what}");
                    continue;
                };
                agree(&term.home_part, home, -1.0, &what);
                agree(&term.away_part, away, 1.0, &what);
                agree(&term.between, both, 1.0, &what);
                for (seen, kind) in seen.iter_mut().zip([neither, home, away, both]) {
                    *seen += usize::from(moves(kind));
                }
                check_sum(term, &what);
            }
        }
    }
    assert_eq!(seen[0], 0);
    assert!(seen[1..].iter().all(|&seen| seen > 10), "{seen:?}");
}

/// The plan's equation, line by line: the swing is the away team's part
/// less the home team's plus the game between them. A game against the
/// other conference has its whole swing in the rival's part.
fn check_sum(term: &Term, what: &str) {
    for line in 0..LINES {
        let sum = term.away_part[line] - term.home_part[line] + term.between[line];
        assert!((sum - term.swing[line]).abs() < 1e-12, "{what}");
    }
    if term.home.conference() != term.away.conference() {
        assert!(!moves(&term.between), "{what}");
        let (rival, other) = if moves(&term.away_part) {
            (&term.away_part, &term.home_part)
        } else {
            (&term.home_part, &term.away_part)
        };
        assert!(!moves(other), "{what}");
        for line in 0..LINES {
            assert!((rival[line].abs() - term.swing[line].abs()).abs() < 1e-12);
        }
    }
}

/// A real week: the swings are the ones `swings` gives, every game adds
/// up, and a row is the sum of the rival's parts.
#[test]
fn a_real_week_is_the_swings_split() {
    let Ok(full) = Schedule::parse(THIS_SEASON) else {
        panic!("the fixture should parse");
    };
    let past = seasons();
    let (this, last) = (season(&full, 2026), season(&past, 2025));
    let team = Team::BEARS;
    let Ok(found) = rows(&this, Some(&last), &yearly(), team) else {
        panic!("the Bears' rows should be worked out");
    };
    let Ok(whole) = swings(&this, Some(&last), &yearly()) else {
        panic!("the swings should be worked out");
    };
    assert_eq!((found.week, found.basis), (whole.week, BASIS));
    let mut compared = 0;
    for term in &found.games {
        check_sum(term, &term.game);
        assert!(term.home != team && term.away != team);
        let swing = whole
            .games
            .iter()
            .find(|swing| swing.team == team && swing.game == term.game);
        if let Some(swing) = swing {
            agree(&term.swing, &lines(swing.seeds), 1.0, &term.game);
            compared += 1;
        }
    }
    assert!(compared > 8, "{compared} games of the week");
    assert_eq!(lines(whole.chances[team.abbr()]), found.chances);
    assert!(
        found
            .rows
            .windows(2)
            .all(|two| two[0].total() >= two[1].total())
    );
    for row in &found.rows {
        let mut sum = [0.0; LINES];
        for part in found
            .games
            .iter()
            .filter_map(|term| term.part_of(row.rival))
        {
            for (sum, part) in sum.iter_mut().zip(part) {
                *sum += part;
            }
        }
        agree(&row.lines, &sum, 1.0, row.rival.abbr());
        let kinds: f64 = Kind::ALL.iter().map(|&kind| row.of(kind)).sum();
        assert!((kinds - row.total()).abs() < 1e-12);
        assert!(row.rival != team && row.rival.conference() == team.conference());
    }
}

/// The plan's table of what each line is worth, in points of title chance.
#[test]
fn the_lines_are_worth_what_the_plan_says() {
    let worths = worths(&yearly());
    let plan = [8.3, 1.1, 0.7, 1.5, 0.4, 0.2, 4.0];
    for (worth, plan) in worths.iter().zip(plan) {
        assert!((100.0 * worth - plan).abs() < 0.05, "{worths:?}");
    }
    let seeds: [f64; SEEDS] = std::array::from_fn(|seed| if seed == 0 { 1.0 } else { 0.0 });
    assert_eq!(lines(seeds), [1.0; LINES]);
}
