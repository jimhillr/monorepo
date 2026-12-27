//! A tie we can't settle only counts when it can change the goal: the range
//! of seeds a finish leaves a team ([`crate::rules::seed_range`]), held
//! against finishes played through the standings code.

use bear_down_core::{Conference, Outcome, Schedule, Score, Standings, Team, Tiebreak};

use crate::field::{Field, Goal};
use crate::rules::{self, played, unsettled};
use crate::verify::needs;
use crate::week::{Result, Span, scenarios};

/// Every 2002 to 2025 game; see `core/fixtures/README.md`.
const SEASONS: &str = include_str!("../../core/fixtures/seasons.csv");
/// The 2026 season through week 15, with the Bears 11-3.
const WEEK_15: &str = include_str!("../../core/fixtures/season-2026-week-15.csv");

fn team(abbr: &str) -> Team {
    match Team::from_abbr(abbr) {
        Some(team) => team,
        None => panic!("{abbr} is no team"),
    }
}

fn parse(csv: &str) -> Schedule {
    match Schedule::parse(csv) {
        Ok(schedule) => schedule,
        Err(error) => panic!("the fixture should parse: {error}"),
    }
}

fn field(schedule: &Schedule, year: u16) -> Field {
    let Some(season) = schedule.season(year) else {
        panic!("no {year} season");
    };
    match Field::new(&season) {
        Ok(field) => field,
        Err(error) => panic!("{year} should be ranked by wins: {error}"),
    }
}

/// 2026 once the Bears beat the Packers on December 25, and with `more`
/// finals (id, away, home) besides: Bears 12-3.
fn bears_at_12_and_3(more: &[(&str, u16, u16)]) -> Field {
    let mut games = parse(WEEK_15).games().to_vec();
    for &(id, away, home) in [("2026_16_GB_CHI", 19, 21)].iter().chain(more) {
        match games.iter_mut().find(|game| game.id == id) {
            Some(game) => game.score = Some(Score { away, home }),
            None => panic!("{id} is not in the fixture"),
        }
    }
    field(&Schedule::from_games(games), 2026)
}

/// A small xorshift, so every run checks the same finishes.
struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 >> 33).unwrap_or(0) % sides
    }

    fn result(&mut self) -> Outcome {
        match self.roll(20) {
            0 => Outcome::Tie,
            roll if roll % 2 == 0 => Outcome::HomeWin,
            _ => Outcome::AwayWin,
        }
    }
}

/// [`rules::seed_range`] with strength still open, or `decided`.
fn range(finish: &Standings, team: Team, field: &Field, decided: bool) -> (usize, usize) {
    let open = |tie: &Tiebreak| unsettled(tie, decided);
    rules::seed_range(finish, team, field.wild_cards, &open)
}

/// Where the standings code seeds `team`, one past the last seed for a team
/// that misses the playoffs, with `coin` for what is level to the end.
fn place(
    standings: &Standings,
    team: Team,
    wild_cards: usize,
    coin: &mut impl FnMut(usize) -> usize,
) -> usize {
    let seeds = standings.seeds(team.conference(), wild_cards, coin);
    let at = seeds.iter().position(|&seed| seed == team);
    at.map_or(4 + wild_cards + 1, |index| index + 1)
}

/// The range always holds the real seed. A finish is judged as one whose
/// strength steps are still open, and then the games of the other
/// conference, which move nothing for this one but strength of victory and
/// schedule, are played again and again with the last coin tossed each
/// way. Wherever the standings code then puts the team has to be inside
/// the range, and a range of one seed has to be that seed every time.
#[test]
fn the_range_always_holds_the_seed_a_team_ends_on() {
    let full = parse(SEASONS);
    let mut dice = Dice(88_172_645_463_325_252);
    let (mut open, mut narrow, mut moved) = (0, 0, 0);
    // Two and three wild cards, with much and with little left to play.
    for (year, week) in [(2004, 14), (2017, 16), (2020, 15), (2023, 17), (2025, 12)] {
        let Ok(before) = full.as_of(year, week) else {
            panic!("{year} should go back to week {week}");
        };
        let field = field(&before, year);
        for _ in 0..400 {
            let results: Vec<Outcome> = field.left.iter().map(|_| dice.result()).collect();
            let finish = played(&field, |index| results[index]);
            let ranges: Vec<(Team, (usize, usize))> = Team::all()
                .map(|team| (team, range(&finish, team, &field, false)))
                .collect();
            for conference in Conference::ALL {
                let mut seen: Vec<Vec<usize>> = vec![Vec::new(); 32];
                for _ in 0..8 {
                    let again: Vec<Outcome> = field
                        .left
                        .iter()
                        .zip(&results)
                        .map(|(game, &was)| {
                            let other = |team: Team| team.conference() != conference;
                            if other(game.home) && other(game.away) {
                                dice.result()
                            } else {
                                was
                            }
                        })
                        .collect();
                    let standings = played(&field, |index| again[index]);
                    let toss = dice.roll(12);
                    for &(team, (best, worst)) in &ranges {
                        if team.conference() != conference {
                            continue;
                        }
                        let ended = place(&standings, team, field.wild_cards, &mut |_| toss);
                        assert!(
                            best <= ended && ended <= worst,
                            "{year} week {week}: {team} ended on {ended}, not in {best} to {worst}"
                        );
                        // With every result known the range is no wider.
                        let known = range(&standings, team, &field, true);
                        assert!(known.0 <= ended && ended <= known.1);
                        assert!(best <= known.0 && known.1 <= worst);
                        if !seen[team.index()].contains(&ended) {
                            seen[team.index()].push(ended);
                        }
                    }
                }
                moved += seen.iter().filter(|places| places.len() > 1).count();
            }
            for (_, (best, worst)) in ranges {
                open += usize::from(best < worst);
                narrow += usize::from(best < worst && worst <= 4);
            }
        }
    }
    assert!(open > 800, "only {open} ranges were open");
    assert!(narrow > 100, "only {narrow} were between winners' seeds");
    assert!(moved > 100, "only {moved} teams moved with strength");
}

/// The Bears and the 49ers both win their divisions at 13-4 and strength of
/// victory decides between them, so the Bears are the 1 or the 2 seed: the
/// 2 seed or better is certain and the 1 seed is not.
#[test]
fn a_tie_for_the_top_seed_leaves_the_second_certain() {
    let field = bears_at_12_and_3(&[]);
    let bears = team("CHI");
    let niners = team("SF");
    let mut dice = Dice(2_685_821_657_736_338_717);
    let mut seen = 0;
    for _ in 0..20_000 {
        let results: Vec<Outcome> = field.left.iter().map(|_| dice.result()).collect();
        let finish = played(&field, |index| results[index]);
        if range(&finish, bears, &field, false) == (1, 2) {
            assert_eq!(finish.record(bears), finish.record(niners));
            assert_eq!(range(&finish, niners, &field, false), (1, 2));
            seen += 1;
        }
    }
    assert!(seen > 10, "only {seen} finishes came down to it");
}

/// Winning the North is enough for the 2 seed in 2026, so its ways and its
/// numbers are the division's: only the 49ers can finish ahead of a North
/// champion, and a tie with them can't cost more than the 1 seed.
#[test]
fn the_bears_second_seed_takes_what_the_division_takes() {
    let field = bears_at_12_and_3(&[]);
    let bears = team("CHI");
    let second = Goal::seeded(2, field.wild_cards);
    let ways = |goal| scenarios(&field, bears, goal, Span::Season);
    let of = |way: &Vec<Result>| -> Vec<(String, Team)> {
        way.iter()
            .map(|result| (field.left[result.game].id.clone(), result.winner))
            .collect()
    };
    let division = ways(Goal::Division);
    assert_eq!(ways(second), division);
    // Beating the Lions and any Vikings loss, to anyone.
    let lions = ("2026_17_DET_CHI".to_string(), bears);
    for loss in [
        ("2026_16_WAS_MIN", "WAS"),
        ("2026_17_MIN_NYJ", "NYJ"),
        ("2026_18_CHI_MIN", "CHI"),
    ] {
        let vikings = (loss.0.to_string(), team(loss.1));
        assert!(
            division
                .iter()
                .map(of)
                .any(|way| way.len() == 2 && way.contains(&lions) && way.contains(&vikings)),
            "{loss:?} is not in {division:?}"
        );
    }
    let (north, seeded) = (
        needs(&field, bears, Goal::Division),
        needs(&field, bears, second),
    );
    assert_eq!(seeded.wins, north.wins);
    assert_eq!(seeded.rivals, north.rivals);
}

/// Once the Vikings lose to the Commanders, beating the Lions is enough for
/// the North and so for the 2 seed, whoever wins a tie with the 49ers.
#[test]
fn after_a_vikings_loss_beating_the_lions_is_enough() {
    let field = bears_at_12_and_3(&[("2026_16_WAS_MIN", 20, 17)]);
    let bears = team("CHI");
    for goal in [Goal::Division, Goal::seeded(2, field.wild_cards)] {
        let ways = scenarios(&field, bears, goal, Span::Season);
        let lions = ways.iter().any(|way| {
            let [only] = way.as_slice() else { return false };
            field.left[only.game].id == "2026_17_DET_CHI" && only.winner == bears
        });
        assert!(lions, "{goal:?}: {ways:?}");
    }
}
