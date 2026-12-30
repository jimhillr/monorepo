//! What a game can do to a goal, against finishes played out: every one of
//! a small season's end, and random ones of a whole week.

use bear_down_core::{Outcome, Schedule, Score, Team};

use crate::certificate::{Leaf, Node};
use crate::check::Refusal;
use crate::field::{Field, Goal, Left};
use crate::moves::slate;
use crate::numbers::{Needs, State};
use crate::pair::{PairClaim, check, ends, rank};
use crate::pair_search::{MOST_POSITIONS, prove};
use crate::rules::{OUTCOMES, value};
use crate::stake::{Stake, Stakes};
use crate::verify::needs;

const SEASONS: &str = include_str!("../../core/fixtures/seasons.csv");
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
    match schedule.season(year).map(|season| Field::new(&season)) {
        Some(Ok(field)) => field,
        _ => panic!("{year} should be ranked by wins"),
    }
}

/// `year` before the games of `week`.
fn before(full: &Schedule, year: u16, week: u8) -> Field {
    match full.as_of(year, week) {
        Ok(schedule) => field(&schedule, year),
        Err(error) => panic!("{year} week {week}: {error}"),
    }
}

/// 2026 before Sunday of week 16, with the Bears 12-3.
fn bears_12_3() -> Field {
    let mut games = parse(WEEK_15).games().to_vec();
    for game in &mut games {
        if game.id == "2026_16_GB_CHI" {
            game.score = Some(Score { away: 19, home: 21 });
        }
    }
    field(&Schedule::from_games(games), 2026)
}

fn index(field: &Field, id: &str) -> usize {
    match field.left.iter().position(|game| game.id == id) {
        Some(index) => index,
        None => panic!("{id} is not left"),
    }
}

fn stake(field: &Field, abbr: &str, goal: Goal, id: &str) -> Stake {
    let game = index(field, id);
    match Stakes::new(field, team(abbr), goal).of(&[game]).first() {
        Some(&(_, stake)) => stake,
        None => panic!("{id} was asked about"),
    }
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

    fn result(&mut self) -> Outcome {
        match self.roll(20) {
            0 => Outcome::Tie,
            roll if roll % 2 == 0 => Outcome::HomeWin,
            _ => Outcome::AwayWin,
        }
    }
}

/// Every finish of `field`, ties included.
fn every_finish(field: &Field) -> Vec<Vec<Outcome>> {
    let mut finishes = vec![Vec::new()];
    for _ in &field.left {
        finishes = finishes
            .into_iter()
            .flat_map(|start| {
                OUTCOMES.map(|result| {
                    let mut finish = start.clone();
                    finish.push(result);
                    finish
                })
            })
            .collect();
    }
    finishes
}

/// Which orders of a home win, an away win and a tie are seen in the
/// finishes: a home win better than an away win, the reverse, and a tie
/// apart from a home win.
#[derive(Default, Clone, Copy)]
struct Seen {
    home: bool,
    away: bool,
    tie: bool,
}

impl Seen {
    fn add(&mut self, [home, away, tie]: [u8; 3]) {
        self.home |= home > away;
        self.away |= away > home;
        self.tie |= tie != home;
    }

    /// The most that can be said of the game.
    fn truth(self, home: Team, away: Team) -> Stake {
        match (self.home, self.away) {
            (true, true) => Stake::Depends,
            (true, false) => Stake::Helps(home),
            (false, true) => Stake::Helps(away),
            (false, false) if self.tie => Stake::OnlyATie,
            (false, false) => Stake::Never,
        }
    }
}

/// The last `keep` games open of a season whose others are drawn: every
/// stake of every team is what all their finishes, ties too, say it is.
#[test]
fn every_stake_is_true_in_every_finish_of_a_small_field() {
    let full = parse(SEASONS);
    let mut dice = Dice(2_463_534_242);
    let mut counts = [0_u32; 4];
    let mut unknown = 0;
    let starts = [
        (2002, 17, "BUF"),
        (2008, 16, "CHI"),
        (2013, 16, "BUF"),
        (2015, 17, "CHI"),
        (2020, 16, "CHI"),
        (2021, 17, "BUF"),
        (2023, 17, "BUF"),
        (2023, 17, "CHI"),
        (2024, 17, "BUF"),
        (2024, 17, "CHI"),
        (2025, 16, "CHI"),
    ];
    for (year, week, abbr) in starts {
        let conference = team(abbr).conference();
        let mut field = before(&full, year, week);
        // Settles the other conference's games first, then those of teams
        // far from a wild card, so the last ones are in a close race.
        while field.left.len() > 6 {
            let mut points: Vec<u32> = conference
                .teams()
                .map(|team| field.points[team.index()])
                .collect();
            points.sort_unstable_by(|a, b| b.cmp(a));
            let line = points[field.wild_cards + 3];
            let far = |team: Team| field.points[team.index()].abs_diff(line);
            let dull = |game: &Left| {
                let ours = [game.home, game.away].map(|team| team.conference() == conference);
                (ours.contains(&false), far(game.home) + far(game.away))
            };
            let most = field.left.iter().map(dull).max();
            let Some(place) = field.left.iter().position(|game| Some(dull(game)) == most) else {
                break;
            };
            field = field.after(place, dice.result());
        }
        let finishes = every_finish(&field);
        let games: Vec<usize> = (0..field.left.len()).collect();
        for team in Team::all() {
            for goal in [
                Goal::Playoffs,
                Goal::Division,
                Goal::Seed(2),
                Goal::TOP_SEED,
            ] {
                let values: Vec<u8> = finishes
                    .iter()
                    .map(|finish| value(&field, team, goal, finish).map_or(0, rank))
                    .collect();
                for (game, stake) in Stakes::new(&field, team, goal).of(&games) {
                    let step = OUTCOMES.len().pow((field.left.len() - 1 - game) as u32);
                    let mut seen = Seen::default();
                    for start in (0..values.len()).filter(|at| (at / step).is_multiple_of(3)) {
                        seen.add([0, step, 2 * step].map(|more| values[start + more]));
                    }
                    let left = &field.left[game];
                    let truth = seen.truth(left.home, left.away);
                    let say = format!("{year}, {team} {goal:?}, {}", left.id);
                    match stake {
                        Stake::Unknown => unknown += 1,
                        Stake::AtLeast(winner) => {
                            assert!(
                                [Stake::Helps(winner), Stake::Depends].contains(&truth),
                                "{say}"
                            );
                            unknown += 1;
                        }
                        stake => assert_eq!(stake, truth, "{say}"),
                    }
                    counts[match stake {
                        Stake::Never => 0,
                        Stake::Helps(_) => 1,
                        Stake::Depends => 2,
                        _ => 3,
                    }] += 1;
                }
            }
        }
    }
    eprintln!(
        "never {}, helps {}, depends {}, other {} ({unknown} not settled)",
        counts[0], counts[1], counts[2], counts[3]
    );
    assert!(counts[1] > 50 && counts[2] > 0, "{counts:?}");
}

/// The same over a whole week, in random finishes.
#[test]
fn every_stake_of_a_week_holds_in_random_finishes() {
    let full = parse(SEASONS);
    let mut dice = Dice(1_181_783_497_276_652_981);
    let mut held = 0;
    let fields = [
        bears_12_3(),
        before(&full, 2019, 17),
        before(&full, 2024, 17),
        before(&full, 2025, 18),
    ];
    for field in &fields {
        let finishes: Vec<Vec<Outcome>> = (0..40)
            .map(|_| field.left.iter().map(|_| dice.result()).collect())
            .collect();
        for team in Team::all() {
            for goal in [Goal::Division, Goal::TOP_SEED] {
                for (game, stake) in Stakes::new(field, team, goal).all() {
                    let left = &field.left[game];
                    let mut seen = Seen::default();
                    for finish in &finishes {
                        let mut finish = finish.clone();
                        seen.add(OUTCOMES.map(|result| {
                            finish[game] = result;
                            value(field, team, goal, &finish).map_or(0, rank)
                        }));
                    }
                    let fits = match stake {
                        Stake::Never => !seen.home && !seen.away && !seen.tie,
                        Stake::Helps(winner) if winner == left.home => !seen.away,
                        Stake::Helps(_) => !seen.home,
                        Stake::OnlyATie => !seen.home && !seen.away,
                        _ => continue,
                    };
                    assert!(fits, "{team} {goal:?}, {}: {stake:?}", left.id);
                    held += 1;
                }
            }
        }
    }
    assert!(held > 2_000, "only {held} were held against finishes");
}

/// Jim, 2026-12-27: "there should be lots of games that have impact this
/// week, not just the 3 we have listed".
#[test]
fn the_bears_top_seed_before_the_games_of_december_27() {
    let field = bears_12_3();
    let seed = |id| stake(&field, "CHI", Goal::TOP_SEED, id);
    for (id, side) in [
        ("2026_16_ARI_NO", "NO"),
        ("2026_16_JAX_DAL", "JAX"),
        ("2026_16_CAR_PIT", "CAR"),
        ("2026_16_LAC_MIA", "MIA"),
        ("2026_16_TEN_LV", "TEN"),
        // The Eagles are in the race, but only their number was read before.
        ("2026_16_HOU_PHI", "PHI"),
    ] {
        assert_eq!(seed(id), Stake::Helps(team(side)), "{id}");
    }
    // Good for strength of victory, bad for the race.
    for id in ["2026_16_WAS_MIN", "2026_16_NYG_DET"] {
        assert_eq!(seed(id), Stake::Depends, "{id}");
    }
    for (id, side) in [("2026_16_WAS_MIN", "WAS"), ("2026_16_NYG_DET", "NYG")] {
        let north = stake(&field, "CHI", Goal::Division, id);
        assert_eq!(north, Stake::Helps(team(side)), "{id}");
    }
    assert_eq!(seed("2026_16_CLE_BAL"), Stake::Never);
    assert_eq!(seed("2026_16_NE_NYJ"), Stake::Never);

    let slate = slate(&field, team("CHI"), &open(&field, "CHI"));
    let ids: Vec<&str> = slate
        .cannot_matter
        .iter()
        .map(|&game| field.left[game].id.as_str())
        .collect();
    assert_eq!(
        ids,
        ["2026_16_CIN_IND", "2026_16_CLE_BAL", "2026_16_NE_NYJ"]
    );
}

fn open(field: &Field, abbr: &str) -> Vec<Needs> {
    [Goal::Playoffs, Goal::Division, Goal::TOP_SEED]
        .map(|goal| needs(field, team(abbr), goal))
        .into_iter()
        .filter(|needs| needs.state == State::Open)
        .collect()
}

/// Jim, 2026-12-27: "Is there a scenario where the bears vikings game
/// doesn't matter?" Two, and a week in which it does.
#[test]
fn bears_at_vikings_can_stop_mattering() {
    let field = bears_12_3();
    let after = |results: &[(&str, Outcome)]| {
        results.iter().fold(field.clone(), |field, &(id, result)| {
            field.after(index(&field, id), result)
        })
    };
    let game = "2026_18_CHI_MIN";
    let every = |field: &Field, want: bool| {
        let never = |goal| stake(field, "CHI", goal, game) == Stake::Never;
        assert_eq!(field.goals().into_iter().all(never), want);
    };
    for vikings in [Outcome::AwayWin, Outcome::Tie] {
        every(
            &after(&[
                ("2026_17_DET_CHI", Outcome::HomeWin),
                ("2026_16_WAS_MIN", vikings),
                ("2026_16_SF_KC", Outcome::AwayWin),
                ("2026_17_PHI_SF", Outcome::HomeWin),
            ]),
            true,
        );
    }
    every(
        &after(&[
            ("2026_16_NYG_DET", Outcome::HomeWin),
            ("2026_17_DET_CHI", Outcome::AwayWin),
            ("2026_16_WAS_MIN", Outcome::AwayWin),
            ("2026_17_MIN_NYJ", Outcome::HomeWin),
        ]),
        true,
    );
    every(&field, false);
}

/// The five sides that did worse over random finishes: none is said to
/// never hurt any more.
#[test]
fn the_sides_that_did_worse_are_not_called_better() {
    let full = parse(SEASONS);
    let cases = [
        (2017, 15, "LV", Goal::Division, "2017_15_LAC_KC", "KC"),
        (2019, 16, "SF", Goal::TOP_SEED, "2019_16_GB_MIN", "GB"),
        (2023, 16, "CIN", Goal::Playoffs, "2023_16_CLE_HOU", "HOU"),
        (2023, 16, "IND", Goal::Playoffs, "2023_16_CLE_HOU", "HOU"),
        (2024, 16, "LA", Goal::Division, "2024_16_SF_MIA", "MIA"),
    ];
    for (year, week, abbr, goal, id, picked) in cases {
        let field = before(&full, year, week);
        let stake = stake(&field, abbr, goal, id);
        let other = field.left[index(&field, id)].opponent(team(picked));
        assert!(
            [Stake::Depends, Stake::Helps(other)].contains(&stake),
            "{abbr} {id}: {stake:?}"
        );
    }
}

/// The two finishes behind "it depends", for readers that show them.
#[test]
fn a_broken_claim_has_a_finish_with_both_ends() {
    let field = bears_12_3();
    let claim = PairClaim {
        team: team("CHI"),
        goal: Goal::TOP_SEED,
        game: index(&field, "2026_16_WAS_MIN"),
        better: Outcome::AwayWin,
        worse: Outcome::HomeWin,
    };
    let found = prove(&field, &[claim], MOST_POSITIONS);
    let finish = found.broken.first().map(|(_, finish)| finish.clone());
    let finish = finish.or_else(|| {
        let sample = crate::pair_sample::Sample::of(&field);
        sample.breaks(&field, claim)
    });
    if let Some(finish) = finish {
        let Some((better, worse)) = ends(&field, claim, &finish) else {
            panic!("it is a finish");
        };
        assert!(rank(better) < rank(worse));
    }
    assert_eq!(ends(&field, claim, &[]), None);
}

/// The checker takes the search's tree, and none that skips a step.
#[test]
fn a_bad_proof_about_a_game_is_refused() {
    let field = bears_12_3();
    let game = index(&field, "2026_16_ARI_NO");
    let claim = PairClaim {
        team: team("CHI"),
        goal: Goal::TOP_SEED,
        game,
        better: Outcome::HomeWin,
        worse: Outcome::AwayWin,
    };
    let found = prove(&field, &[claim], 20_000);
    let Some(tree) = found.tree else {
        panic!("a Saints win never hurts the Bears");
    };
    assert!(check(&field, &[claim], &tree).is_ok());

    // The same proof for the other side, or for no claim.
    let back = PairClaim {
        better: claim.worse,
        worse: claim.better,
        ..claim
    };
    assert!(check(&field, &[back], &tree).is_err());
    assert_eq!(check(&field, &[], &tree), Err(Refusal::NotAClaim));
    let nowhere = PairClaim { game: 999, ..claim };
    assert_eq!(
        check(&field, &[nowhere], &tree),
        Err(Refusal::NoSuchGame(999))
    );

    // A leaf where nothing is known yet.
    for leaf in [
        Leaf::Records,
        Leaf::Settled,
        Leaf::Margin,
        Leaf::Untouched,
        Leaf::Shift,
        Leaf::OwnGame,
        Leaf::Capped(team("SF")),
    ] {
        assert_eq!(
            check(&field, &[claim], &Node::Leaf(leaf)),
            Err(Refusal::PairLeaf(leaf))
        );
    }

    // A branch taken out.
    let mut short = tree.clone();
    if let Node::Split { branches, .. } = &mut short {
        branches[0] = None;
    }
    assert!(matches!(
        check(&field, &[claim], &short),
        Err(Refusal::MissingBranch { .. })
    ));

    // A split on the claimed game itself compares nothing.
    let split = Node::Split {
        game,
        branches: [(); 3].map(|()| Some(Box::new(tree.clone()))),
    };
    assert!(check(&field, &[claim], &split).is_err());

    // Nor may a game be set to one result.
    let set = Node::Own {
        game: index(&field, "2026_17_DET_CHI"),
        result: Outcome::HomeWin,
        then: Box::new(tree),
    };
    assert!(matches!(
        check(&field, &[claim], &set),
        Err(Refusal::NotOwnResult(_))
    ));
}

/// Several fields asked about in turn, as tests and past weeks do side by
/// side, each keep their sample. With room for one, every question drew
/// 1,500 finishes again.
#[test]
fn fields_asked_about_in_turn_keep_their_samples() {
    let samples = crate::pair_sample::Recent::new();
    let one = bears_12_3();
    let mut other = one.clone();
    other.left.pop();
    let (first, second) = (samples.of(&one), samples.of(&other));
    assert!(!std::sync::Arc::ptr_eq(&first, &second));
    assert_ne!(first.finishes()[0].len(), second.finishes()[0].len());
    assert!(std::sync::Arc::ptr_eq(&first, &samples.of(&one)));
}
