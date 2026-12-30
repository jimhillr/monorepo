//! The proofs against every finish of small season ends, the named games of
//! decision 0027, and proofs broken on purpose.

use bear_down_core::{Outcome, Schedule, Score, Season, Standings, Team, Tiebreak};

use crate::curve::{YEARLY, Yearly};
use crate::field::Field;
use crate::rules::{played, seed_range, unsettled};
use crate::side::level;
use crate::side::merge;
use crate::side::position::{Position, RESULTS};
use crate::side::search::search;
use crate::side::sum::{Chance, SURE, WORTH, least};
use crate::side::total::Total;
use crate::side::worth::{COLUMNS, ON_THE_CURVE, Worth, roads};
use crate::side::{Answer, MOST_WORK, Odds, Refusal, Side, Step, Work, check, side};

const SEASONS: &str = include_str!("../../../core/fixtures/seasons.csv");
const WEEK_15: &str = include_str!("../../../core/fixtures/season-2026-week-15.csv");

/// The finals of week 16 of 2026 before its Sunday: away and home score.
const BEFORE_SUNDAY: [(&str, u16, u16); 6] = [
    ("2026_16_HOU_PHI", 17, 13),
    ("2026_16_GB_CHI", 19, 21),
    ("2026_16_BUF_DEN", 24, 20),
    ("2026_16_LA_SEA", 13, 20),
    ("2026_16_CIN_IND", 41, 23),
    ("2026_16_WAS_MIN", 17, 10),
];

fn yearly() -> Yearly {
    Yearly::parse(YEARLY).unwrap_or_else(|error| panic!("{error}"))
}

fn team(abbr: &str) -> Team {
    Team::from_abbr(abbr).unwrap_or_else(|| panic!("{abbr} is no team"))
}

fn parse(csv: &str) -> Schedule {
    Schedule::parse(csv).unwrap_or_else(|error| panic!("the fixture should parse: {error}"))
}

fn field(schedule: &Schedule, year: u16) -> Field {
    match schedule.season(year).map(|season| Field::new(&season)) {
        Some(Ok(field)) => field,
        _ => panic!("{year} should be ranked by wins"),
    }
}

fn season(schedule: &Schedule, year: u16) -> Season<'_> {
    schedule
        .season(year)
        .unwrap_or_else(|| panic!("no {year} season"))
}

/// 2026 before Sunday of week 16.
fn before_sunday() -> Field {
    let mut games = parse(WEEK_15).games().to_vec();
    for game in &mut games {
        for (id, away, home) in BEFORE_SUNDAY {
            if game.id == id {
                game.score = Some(Score { away, home });
            }
        }
    }
    let field = field(&Schedule::from_games(games), 2026);
    assert_eq!(field.left.len(), 42);
    field
}

fn index(field: &Field, id: &str) -> usize {
    let place = field.left.iter().position(|game| game.id == id);
    place.unwrap_or_else(|| panic!("{id} is not left"))
}

fn odds(field: &Field) -> Odds {
    odds_after(field, None)
}

fn odds_after(field: &Field, last: Option<&Standings>) -> Odds {
    Odds::on(field, last, &yearly()).unwrap_or_else(|| panic!("the yearly curve should be usable"))
}

fn root_for(field: &Field, abbr: &str, id: &str) -> Side {
    let last = Standings::from_season(&season(&parse(SEASONS), 2025));
    let odds = odds_after(field, last.ok().as_ref());
    match side(
        field,
        &odds,
        team(abbr),
        index(field, id),
        Work::up_to(MOST_WORK),
    )
    .0
    {
        Answer::RootFor(side) => side,
        other => panic!("{abbr}, {id}: {other:?}"),
    }
}

/// The home rates of `yearly-curve/curve.toml` as the sums use them, in whole
/// ten-thousandths: the range rounded outward, and the curve's own.
const LOW: f64 = 0.5157;
const HIGH: f64 = 0.5836;
const USUAL: f64 = 0.5708;

/// A swing in hundredths of a point of title chance.
fn hundredths(side: Side) -> i64 {
    side.swing * 10_000 / WORTH
}

#[test]
fn the_bears_named_games_are_right_in_every_finish() {
    let field = before_sunday();
    for (id, winner) in [
        ("2026_16_SF_KC", "KC"),
        ("2026_16_ARI_NO", "NO"),
        ("2026_16_JAX_DAL", "JAX"),
        ("2026_16_CAR_PIT", "CAR"),
        ("2026_16_TEN_LV", "TEN"),
        ("2026_16_LAC_MIA", "MIA"),
    ] {
        let side = root_for(&field, "CHI", id);
        assert_eq!((side.team, side.every_finish), (team(winner), true), "{id}");
        assert!(side.swing > 0, "{id}");
    }
}

#[test]
fn giants_over_lions_holds_on_the_curve() {
    let field = before_sunday();
    let bears = root_for(&field, "CHI", "2026_16_NYG_DET");
    assert_eq!((bears.team, bears.every_finish), (team("NYG"), false));
    assert_eq!(hundredths(bears), 29);
    let vikings = root_for(&field, "MIN", "2026_16_NYG_DET");
    assert_eq!((vikings.team, vikings.every_finish), (team("NYG"), false));
    assert_eq!(hundredths(vikings), 1);
}

#[test]
fn games_that_cannot_change_the_bears_seed_have_no_side() {
    let field = before_sunday();
    let odds = odds(&field);
    for id in ["2026_16_CLE_BAL", "2026_16_NE_NYJ", "2026_16_TB_ATL"] {
        let answer = side(
            &field,
            &odds,
            team("CHI"),
            index(&field, id),
            Work::up_to(MOST_WORK),
        )
        .0;
        assert_eq!(answer, Answer::CannotMatter, "{id}");
    }
}

/// The same question in every week: nothing but the work it takes decides
/// whether there is an answer.
#[test]
fn it_answers_in_any_week_or_says_it_ran_out_of_time() {
    let full = parse(SEASONS);
    let last = Standings::from_season(&season(&full, 2023)).ok();
    let mut answered = [0; 18];
    for week in 1..=18_u8 {
        let Ok(then) = full.as_of(2024, week) else {
            panic!("2024 should go back to week {week}");
        };
        let field = field(&then, 2024);
        let odds = odds_after(&field, last.as_ref());
        for game in 0..field.left.len() {
            let left = &field.left[game];
            if left.week == week && !left.has(team("CHI")) {
                let (answer, _) = side(&field, &odds, team("CHI"), game, Work::up_to(500));
                answered[usize::from(week) - 1] += u32::from(answer != Answer::OutOfTime);
            }
        }
    }
    assert_eq!(answered[0], 0, "{answered:?}");
    assert_eq!(answered[17], 15, "{answered:?}");
}

#[test]
fn last_season_counts_in_the_chances_of_this_one() {
    let field = before_sunday();
    let last = Standings::from_season(&season(&parse(SEASONS), 2025)).ok();
    assert_ne!(odds(&field).home, odds_after(&field, last.as_ref()).home);
}

#[test]
fn a_curve_for_another_season_proves_nothing() {
    let field = before_sunday();
    assert!(Odds::of(&field, 2026, None, &yearly()).is_some());
    assert!(Odds::of(&field, 2025, None, &yearly()).is_none());
    assert!(Odds::of(&field, 2027, None, &yearly()).is_none());
}

#[test]
fn a_neutral_site_has_no_home_edge() {
    let mut field = before_sunday();
    field.left.truncate(1);
    let home = odds(&field).home[0].low;
    field.left[0].neutral = true;
    assert!(odds(&field).home[0].low < home);
}

/// Section 3 of the proof, doubled so that the numbers are whole.
#[test]
fn the_roads_are_those_of_the_proof() {
    assert_eq!(
        roads(7),
        [
            [0, 0, 1, 0, 0, 0, 0],
            [0, 0, 0, 2, -2, 0, 0],
            [0, 0, 0, 4, -8, 4, 0],
            [0, 0, 0, 7, -20, 19, -6],
            [0, 0, 7, -27, 39, -25, 6],
            [0, 3, -11, 15, -9, 2, 0],
            [1, -3, 3, -1, 0, 0, 0],
        ]
    );
}

/// The road's value at home rate `h`.
fn at(road: &[i64], h: f64) -> f64 {
    #[allow(clippy::cast_precision_loss)]
    let terms = road
        .iter()
        .rev()
        .fold(0.0, |sum, &term| sum * h + term as f64);
    terms / 2.0
}

#[test]
fn one_team_of_two_equal_conferences_wins() {
    for seeds in [6, 7] {
        for h in [LOW, 0.55, HIGH] {
            let all: f64 = roads(seeds).iter().map(|road| at(road, h)).sum();
            assert!((all - 0.5).abs() < 1e-12, "{seeds} seeds at {h}");
        }
    }
}

#[allow(clippy::cast_precision_loss)]
fn value(parts: i64) -> f64 {
    parts as f64 / WORTH as f64
}

/// The seven columns with their Bernstein weights are the road again.
#[test]
fn the_columns_add_up_to_the_road() {
    let choices = [1.0, 6.0, 15.0, 20.0, 15.0, 6.0, 1.0];
    for seeds in [6, 7] {
        let worth = Worth::of(seeds, &yearly()).unwrap_or_else(|| panic!("{seeds} seeds"));
        for (place, road) in roads(seeds).iter().enumerate() {
            let columns = worth.gap(place + 1, seeds + 1);
            for t in [0.0, 0.3, 0.8, 1.0_f64] {
                let sum: f64 = (0..7)
                    .zip(choices)
                    .map(|(j, choice)| {
                        let weight = choice * t.powi(j) * (1.0 - t).powi(6 - j);
                        weight * value(columns[usize::try_from(j).unwrap_or(0)])
                    })
                    .sum();
                let h = LOW + t * (HIGH - LOW);
                assert!((sum - at(road, h)).abs() < 1e-8, "seed {}", place + 1);
            }
            let curve = value(columns[ON_THE_CURVE]);
            assert!((curve - at(road, USUAL)).abs() < 1e-8);
        }
    }
}

#[test]
fn a_home_rate_that_breaks_the_order_of_seeds_is_refused() {
    let mut upside_down = yearly();
    upside_down.home_range.low = 0.4;
    assert!(Worth::of(7, &upside_down).is_none());
    let mut empty = yearly();
    empty.home_range.high = 0.5;
    assert!(Worth::of(7, &empty).is_none());
}

#[test]
fn a_step_takes_the_worse_end_of_the_chance_and_rounds_down() {
    let [low, high] = [SURE / 4, SURE / 2];
    let range = Chance { low, high };
    assert_eq!(least(1000, 0, range), 250);
    assert_eq!(least(0, 1000, range), 500);
    let even = Chance { low: high, high };
    // Rounded down on both sides of zero.
    assert_eq!(least(1, 0, even), 0);
    assert_eq!(least(-1, 0, even), -1);
}

#[test]
fn a_chance_is_strictly_between_never_and_always() {
    for chance in [0.0, 1.0, -0.1, f64::NAN, 1e-12, 1.0 - 1e-12] {
        assert_eq!(Chance::around(chance), None, "{chance}");
    }
    let third = Chance::around(1.0 / 3.0);
    assert!(third.is_some_and(|c| 3 * c.low < SURE && SURE < 3 * c.high));
}

/// A small xorshift, so every run checks the same finishes.
struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % sides
    }
}

/// `year` before `week` with all but `keep` of its games drawn. The games of
/// the teams furthest from the last wild card go first.
fn small(full: &Schedule, year: u16, week: u8, near: Team, keep: usize, dice: &mut Dice) -> Field {
    let schedule = full.as_of(year, week);
    let schedule = schedule.unwrap_or_else(|error| panic!("{year} week {week}: {error}"));
    let mut field = field(&schedule, year);
    while field.left.len() > keep {
        let teams = near.conference().teams();
        let mut points: Vec<u32> = teams.map(|team| field.points[team.index()]).collect();
        points.sort_unstable_by(|a, b| b.cmp(a));
        let line = points[field.wild_cards + 3];
        let far = |team: Team| {
            let outside = u32::from(team.conference() != near.conference()) * 6;
            field.points[team.index()].abs_diff(line) + outside
        };
        let game = (0..field.left.len())
            .max_by_key(|&game| far(field.left[game].home) + far(field.left[game].away));
        let result = [Outcome::HomeWin, Outcome::AwayWin][usize::from(dice.roll(2) == 1)];
        field = field.after(game.unwrap_or(0), result);
    }
    field
}

/// Our seeds in a whole finish, and every tie at our record on the way.
fn ended(field: &Field, standings: &Standings, team: Team) -> ((usize, usize), Vec<Tiebreak>) {
    let ties = std::cell::RefCell::new(Vec::new());
    let seeds = seed_range(standings, team, field.wild_cards, &|tie| {
        if !ties.borrow().contains(tie) {
            ties.borrow_mut().push(tie.clone());
        }
        unsettled(tie, true)
    });
    (seeds, ties.into_inner())
}

/// One finish of the other games: its results, and the least that a home win
/// of the game is worth more in seeds: the worst seed after it and the best
/// after an away win, and the other way round.
struct Played {
    results: Vec<Outcome>,
    home: (usize, usize),
    away: (usize, usize),
}

/// Every finish of the other games of `field` for `team`.
fn every_finish(field: &Field, team: Team, game: usize) -> Vec<Played> {
    let others = field.left.len() - 1;
    (0..1_usize << others)
        .map(|mut code| {
            let mut results = Vec::new();
            for index in 0..field.left.len() {
                results.push(if index == game {
                    Outcome::Tie
                } else {
                    let result = [Outcome::HomeWin, Outcome::AwayWin][code % 2];
                    code /= 2;
                    result
                });
            }
            let with = |result| {
                let standings = played(field, |index| {
                    if index == game {
                        result
                    } else {
                        results[index]
                    }
                });
                ended(field, &standings, team)
            };
            let (home, home_ties) = with(Outcome::HomeWin);
            let (away, away_ties) = with(Outcome::AwayWin);
            // The very same ties come out the same way (axiom 5).
            let same = home == away && home_ties == away_ties;
            Played {
                results,
                home: if same { (1, 1) } else { home },
                away: if same { (1, 1) } else { away },
            }
        })
        .collect()
}

/// The least a home win is worth more than an away win, over `finishes` with
/// this home rate.
fn swing(finishes: &[Played], field: &Field, odds: &Odds, game: usize, h: f64) -> [f64; 2] {
    let seeds = 4 + field.wild_cards;
    let mut worth: Vec<f64> = roads(seeds).iter().map(|road| at(road, h)).collect();
    worth.push(0.0);
    let mut sums = [0.0; 2];
    for finish in finishes {
        let mut chance = 1.0;
        for (index, result) in finish.results.iter().enumerate() {
            if index == game {
                continue;
            }
            #[allow(clippy::cast_precision_loss)]
            let home = odds.home[index].low as f64 / SURE as f64;
            chance *= match result {
                Outcome::HomeWin => home,
                Outcome::AwayWin => 1.0 - home,
                Outcome::Tie => 0.0,
            };
        }
        sums[0] += chance * (worth[finish.home.1 - 1] - worth[finish.away.0 - 1]);
        sums[1] += chance * (worth[finish.away.1 - 1] - worth[finish.home.0 - 1]);
    }
    sums
}

/// What `total` says is true of `finishes`: never above the true swing,
/// "never worse" just when no finish is, and no swing worth having missed.
fn holds(
    context: &str,
    total: &Total,
    finishes: &[Played],
    field: &Field,
    odds: &Odds,
    game: usize,
) {
    let mut truth = [f64::INFINITY; 2];
    for (end, h) in [LOW, HIGH].into_iter().enumerate() {
        let true_swing = swing(finishes, field, odds, game, h);
        for (place, case) in [&total.home, &total.away].into_iter().enumerate() {
            let least = value(case.least[[0, COLUMNS - 1][end]]);
            assert!(
                least <= true_swing[place] + 1e-8,
                "{context}: {least} is above {}",
                true_swing[place]
            );
            truth[place] = truth[place].min(true_swing[place]);
        }
    }
    let never_worse = [
        finishes.iter().all(|f| f.home.1 <= f.away.0),
        finishes.iter().all(|f| f.away.1 <= f.home.0),
    ];
    for (place, case) in [&total.home, &total.away].into_iter().enumerate() {
        assert!(never_worse[place] || !case.never_worse, "{context}");
        assert!(never_worse[place] == case.never_worse, "{context}: missed");
        if case.can_be_better {
            let better = |f: &&Played| {
                let (won, lost) = [(f.home, f.away), (f.away, f.home)][place];
                won.1 < lost.0 && f.results.iter().filter(|&&r| r == Outcome::Tie).count() == 1
            };
            assert!(finishes.iter().any(|f| better(&f)), "{context}");
        }
        if truth[place] > 1e-4 {
            assert!(
                case.proven(),
                "{context}: a swing of {} is missed",
                truth[place]
            );
        }
    }
}

/// For the ends of real seasons with a few games left: what the checker says
/// is never above the true swing, whatever the home rate, it says
/// "every finish" and "can't matter" just when every finish does, and it
/// misses no swing worth having.
#[test]
fn every_answer_is_true_in_every_finish_of_a_small_field() {
    let full = parse(SEASONS);
    let mut dice = Dice(2_463_534_242);
    let mut seen = [0_u32; 4];
    for (year, week, abbr, keep) in [
        (2002, 17, "BUF", 6),
        (2008, 16, "CHI", 6),
        (2013, 16, "BUF", 6),
        (2015, 17, "CHI", 6),
        (2020, 16, "CHI", 6),
        (2021, 17, "BUF", 6),
        (2023, 17, "BUF", 6),
        (2024, 17, "CHI", 7),
        (2025, 16, "CHI", 6),
        (2025, 17, "BUF", 6),
    ] {
        let near = team(abbr);
        let field = small(&full, year, week, near, keep, &mut dice);
        let odds = odds(&field);
        for ours in near.conference().teams() {
            // One game each, so that this stays quick in a debug build.
            let others = (0..keep).filter(|&game| !field.left[game].has(ours));
            let others: Vec<usize> = others.collect();
            let pick = dice.roll(u64::try_from(others.len()).unwrap_or(1));
            let game = others[usize::try_from(pick).unwrap_or(0)];
            let context = format!("{year}, {ours}, {}", field.left[game].id);
            let finishes = every_finish(&field, ours, game);
            let (answer, proof) = side(&field, &odds, ours, game, Work::up_to(MOST_WORK));
            let total = check(&field, &odds, ours, game, &proof)
                .unwrap_or_else(|error| panic!("{context}: {error}"));

            holds(&context, &total, &finishes, &field, &odds, game);
            // The merged sum says the same, and adds every end up here.
            let Some(merged) = merge::total(&field, &odds, ours, game, Work::up_to(MOST_WORK))
            else {
                panic!("{context}: too many positions");
            };
            holds(&context, &merged.total, &finishes, &field, &odds, game);
            assert!(merged.exact, "{context}");
            let sides = [total, merged.total].map(|total| total.side().map(|(side, _)| side));
            assert_eq!(sides[0], sides[1], "{context}");
            assert_eq!(
                total.cannot_matter(),
                merged.total.cannot_matter(),
                "{context}"
            );
            let sort = match answer {
                Answer::CannotMatter => 0,
                Answer::RootFor(side) if side.every_finish => 1,
                Answer::RootFor(_) => 2,
                Answer::NotProven => 3,
                Answer::OutOfTime => panic!("{context} ran out of time"),
            };
            seen[sort] += 1;
        }
    }
    assert!(seen.iter().take(3).all(|&count| count >= 3), "{seen:?}");
}

/// Theorem 5 against every finish. In the ends of real seasons, at every
/// way the games of the teams that can still end level with ours can go,
/// the limit is never above the true swing over the games that are left,
/// at either end of the home range. It says "can't matter" only when no
/// finish differs, and where a tie can turn it is closer than leaving the
/// tie open.
#[test]
fn a_tie_the_game_can_turn_is_limited_by_the_spread_of_the_other_games() {
    let full = parse(SEASONS);
    let mut dice = Dice(88_172_645_463_325_252);
    let (mut ties, mut closer) = (0, 0);
    for (year, week, abbr, keep) in [
        (2008, 16, "CHI", 9),
        (2013, 16, "BUF", 9),
        (2020, 16, "CHI", 9),
        (2021, 17, "BUF", 9),
        (2023, 17, "BUF", 9),
        (2024, 17, "CHI", 9),
        (2025, 16, "CHI", 9),
        (2025, 17, "BUF", 9),
    ] {
        let near = team(abbr);
        let field = small(&full, year, week, near, keep, &mut dice);
        let odds = odds(&field);
        for ours in near.conference().teams() {
            let others = (0..keep).filter(|&game| !field.left[game].has(ours));
            let others: Vec<usize> = others.collect();
            let pick = dice.roll(u64::try_from(others.len()).unwrap_or(1));
            let game = others[usize::try_from(pick).unwrap_or(0)];
            let context = format!("{year}, {ours}, {}", field.left[game].id);
            let finishes = every_finish(&field, ours, game);
            // The games of the teams that can end level with ours, and ours.
            let mut position = Position::new(&field, ours, game);
            let races = RESULTS.map(|outcome| position.race(outcome));
            let live: Vec<Team> = position
                .list(races[0].near | races[1].near)
                .chain([ours])
                .collect();
            let theirs: Vec<usize> = (0..keep)
                .filter(|&index| index != game)
                .filter(|&index| live.iter().any(|&team| field.left[index].has(team)))
                .collect();
            for way in 0..1_usize << theirs.len() {
                let result = |place: usize| RESULTS[way >> place & 1];
                for (place, &index) in theirs.iter().enumerate() {
                    position.give(index, result(place));
                }
                let limit = level::turned(&position, &odds);
                let open = level::rows(&position, &odds);
                for &index in &theirs {
                    position.take_back(index);
                }
                let (Some((total, _)), Some(open)) = (limit, open) else {
                    continue;
                };
                let here: Vec<&Played> = finishes
                    .iter()
                    .filter(|finish| {
                        let given = theirs.iter().enumerate();
                        given
                            .into_iter()
                            .all(|(place, &index)| finish.results[index] == result(place))
                    })
                    .collect();
                for (end, h) in [LOW, HIGH].into_iter().enumerate() {
                    let truth = swing_of(&here, &field, &odds, &theirs, game, h);
                    for (place, case) in [&total.home, &total.away].into_iter().enumerate() {
                        let least = value(case.least[[0, COLUMNS - 1][end]]);
                        assert!(
                            least <= truth[place] + 1e-8,
                            "{context}, way {way}: {least}"
                        );
                    }
                }
                if total.cannot_matter() {
                    let differs = here.iter().any(|finish| finish.home != finish.away);
                    assert!(!differs, "{context}, way {way}: a finish differs");
                }
                let gain = |total: &Total| total.home.swing() + total.away.swing();
                assert!(gain(&total) >= gain(&open), "{context}, way {way}");
                ties += u32::from(gain(&open) < 0);
                closer += u32::from(gain(&total) > gain(&open));
            }
        }
    }
    assert!(ties >= 40 && closer >= 20, "{ties} ties, {closer} closer");
}

/// As [`swing`], over `finishes` that agree on the games in `given`: those
/// games' chances are left out.
fn swing_of(
    finishes: &[&Played],
    field: &Field,
    odds: &Odds,
    given: &[usize],
    game: usize,
    h: f64,
) -> [f64; 2] {
    let seeds = 4 + field.wild_cards;
    let mut worth: Vec<f64> = roads(seeds).iter().map(|road| at(road, h)).collect();
    worth.push(0.0);
    let mut sums = [0.0; 2];
    for finish in finishes {
        let mut chance = 1.0;
        for (index, result) in finish.results.iter().enumerate() {
            if index == game || given.contains(&index) {
                continue;
            }
            #[allow(clippy::cast_precision_loss)]
            let home = odds.home[index].low as f64 / SURE as f64;
            chance *= if *result == Outcome::HomeWin {
                home
            } else {
                1.0 - home
            };
        }
        sums[0] += chance * (worth[finish.home.1 - 1] - worth[finish.away.0 - 1]);
        sums[1] += chance * (worth[finish.away.1 - 1] - worth[finish.home.0 - 1]);
    }
    sums
}

/// A tree that stops early claims less, never more.
#[test]
fn stopping_early_only_loses() {
    let field = before_sunday();
    let odds = odds(&field);
    let (ours, game) = (team("CHI"), index(&field, "2026_16_NYG_DET"));
    let (_, proof) = side(&field, &odds, ours, game, Work::up_to(MOST_WORK));
    let ask = |proof: &[Step]| {
        check(&field, &odds, ours, game, proof).unwrap_or_else(|error| panic!("{error}"))
    };
    let whole = ask(&proof);
    let ends = proof.iter().enumerate();
    let ends = ends.filter(|(_, step)| matches!(step, Step::Level | Step::OutOfReach));
    let places: Vec<usize> = ends.map(|(place, _)| place).collect();
    for &place in places.iter().step_by(places.len() / 8 + 1) {
        let mut cut = proof.clone();
        cut[place] = Step::Records;
        let less = ask(&cut);
        for (one, other) in [(less.home, whole.home), (less.away, whole.away)] {
            let lower = one
                .least
                .iter()
                .zip(&other.least)
                .all(|(less, all)| less <= all);
            assert!(lower);
            assert!(other.never_worse || !one.never_worse);
        }
    }
    let nothing = ask(&[Step::Records]);
    assert_eq!(nothing.side(), None);
}

#[test]
fn a_broken_proof_is_refused() {
    let field = before_sunday();
    let odds = odds(&field);
    let (ours, game) = (team("CHI"), index(&field, "2026_16_NYG_DET"));
    let (_, proof) = side(&field, &odds, ours, game, Work::up_to(MOST_WORK));
    let ask = |proof: &[Step]| check(&field, &odds, ours, game, proof).map(|_| ());
    let own = u16::try_from(game).unwrap_or(u16::MAX);
    assert_eq!(ask(&proof), Ok(()));
    assert_eq!(ask(&proof[..proof.len() - 1]), Err(Refusal::TooShort));
    let longer: Vec<Step> = proof.iter().copied().chain([Step::Records]).collect();
    assert_eq!(ask(&longer), Err(Refusal::TooLong));
    assert_eq!(ask(&[Step::Split(own)]), Err(Refusal::CannotSplit(own)));
    assert_eq!(ask(&[Step::Split(999)]), Err(Refusal::CannotSplit(999)));
    let twice = [Step::Split(0), Step::Split(0)];
    assert_eq!(ask(&twice), Err(Refusal::CannotSplit(0)));
    assert_eq!(ask(&[Step::OutOfReach]), Err(Refusal::WithinReach));
    assert_eq!(ask(&[Step::Level]), Err(Refusal::NotLevel));
    let other_game = check(&field, &odds, ours, 999, &proof);
    assert_eq!(other_game, Err(Refusal::WrongGames));
    let bears_own = field
        .left
        .iter()
        .position(|left| left.has(ours))
        .unwrap_or(0);
    let own_game = check(&field, &odds, ours, bears_own, &proof);
    assert_eq!(own_game, Err(Refusal::OwnGame));
}
/// The Texans' side in Chargers at Broncos, before week 17 of 2023, is too
/// close for a tree that leaves out branches under one in a hundred thousand.
#[test]
fn a_close_game_is_settled_by_going_on_to_less_likely_branches() {
    let full = parse(SEASONS);
    let last = Standings::from_season(&season(&full, 2022)).ok();
    let Ok(then) = full.as_of(2023, 17) else {
        panic!("2023 should go back to week 17");
    };
    let field = field(&then, 2023);
    let odds = odds_after(&field, last.as_ref());
    let (texans, game) = (team("HOU"), index(&field, "2023_17_LAC_DEN"));
    let Some(short) = search(&field, &odds, texans, game, 1e-5, MOST_WORK) else {
        panic!("it should be little enough work");
    };
    let total = check(&field, &odds, texans, game, &short.proof);
    assert!(short.cut && total.is_ok_and(|total| total.side().is_none()));
    let answer = side(&field, &odds, texans, game, Work::up_to(MOST_WORK)).0;
    assert!(
        matches!(answer, Answer::RootFor(side) if side.swing > 0),
        "{answer:?}"
    );
}

/// On the real games left before Sunday of week 16 of 2026, the merged sum
/// and the tree say the same about every game of the Bears and the Bills.
#[test]
fn the_merged_sum_agrees_with_the_tree() {
    let field = before_sunday();
    let odds = odds(&field);
    let mut merged_positions = 0;
    for ours in [team("CHI"), team("BUF")] {
        for game in 0..field.left.len() {
            if field.left[game].week != 16 || field.left[game].has(ours) {
                continue;
            }
            let context = format!("{ours}, {}", field.left[game].id);
            let Some(found) = search(&field, &odds, ours, game, 0.0, 4 * MOST_WORK) else {
                continue;
            };
            let tree = check(&field, &odds, ours, game, &found.proof)
                .unwrap_or_else(|error| panic!("{context}: {error}"));
            let Some(merged) = merge::total(&field, &odds, ours, game, Work::up_to(4 * MOST_WORK))
            else {
                panic!("{context}: too many positions");
            };
            merged_positions += 1;
            let sides = [tree, merged.total].map(|total| total.side().map(|(side, _)| side));
            assert_eq!(sides[0], sides[1], "{context}");
            assert_eq!(
                tree.cannot_matter(),
                merged.total.cannot_matter(),
                "{context}"
            );
            if merged.exact {
                // Both add up every finish; only the rounding differs.
                for (one, other) in [
                    (tree.home, merged.total.home),
                    (tree.away, merged.total.away),
                ] {
                    assert!((one.swing() - other.swing()).abs() < 1 << 12, "{context}");
                    assert_eq!(one.never_worse, other.never_worse, "{context}");
                    assert_eq!(one.can_be_better, other.can_be_better, "{context}");
                }
            }
        }
    }
    assert!(merged_positions >= 10);
}

/// The merged sum is a proof of one step, and the checker adds it up again.
#[test]
fn a_merged_sum_is_checked_by_adding_it_up_again() {
    let field = before_sunday();
    let odds = odds(&field);
    let (ours, game) = (team("CHI"), index(&field, "2026_16_NYG_DET"));
    let allowed = u32::try_from(MOST_WORK).unwrap_or(u32::MAX);
    // With the limit of theorem 5 and without it: each step names its own.
    for (step, limit) in [
        (Step::Limited(allowed), true),
        (Step::Merged(allowed), false),
    ] {
        let work = Work {
            most: MOST_WORK,
            limit,
        };
        let whole = check(&field, &odds, ours, game, &[step]);
        let Some(merged) = merge::total(&field, &odds, ours, game, work) else {
            panic!("too many positions");
        };
        assert_eq!(whole, Ok(merged.total));
        assert!(merged.total.away.proven() || merged.total.home.proven());
    }
    let too_few = check(&field, &odds, ours, game, &[Step::Merged(3)]);
    assert_eq!(too_few, Err(Refusal::TooMuch));
    let not_alone = check(
        &field,
        &odds,
        ours,
        game,
        &[Step::Merged(allowed), Step::Records],
    );
    assert_eq!(not_alone, Err(Refusal::TooMuch));
}
