//! What each result of a game does, against finishes played out.

use bear_down_core::{Outcome, Schedule, Score, Team};

use crate::field::{Field, Goal};
use crate::moves::{By, DecidedBy, Move, moves};
use crate::numbers::{Needs, State};
use crate::rules::{OUTCOMES, Value, played, value};
use crate::strength::{better_result, comes_down_to_it, settled_by_it};
use crate::verify::needs;

const SEASONS: &str = include_str!("../../core/fixtures/seasons.csv");
/// The 2026 season through week 15.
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

fn open(field: &Field, team: Team) -> Vec<Needs> {
    [Goal::Playoffs, Goal::Division, Goal::TOP_SEED]
        .map(|goal| needs(field, team, goal))
        .into_iter()
        .filter(|needs| needs.state == State::Open)
        .collect()
}

fn found(field: &Field, abbr: &str) -> Vec<Move> {
    moves(field, team(abbr), &open(field, team(abbr)))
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

    fn finish(&mut self, field: &Field) -> Vec<Outcome> {
        let result = |dice: &mut Dice| match dice.roll(20) {
            0 => Outcome::Tie,
            roll if roll % 2 == 0 => Outcome::HomeWin,
            _ => Outcome::AwayWin,
        };
        field.left.iter().map(|_| result(self)).collect()
    }
}

/// Jim, 2026-12-27: "root for commanders or vikings? Because vikings helps
/// us with #1 seed but that is pretty unlikely to happen?"
#[test]
fn the_bears_root_for_the_commanders_and_the_top_seed_tiebreaker_does_not() {
    let field = bears_12_3();
    let game = index(&field, "2026_16_WAS_MIN");
    let all = found(&field, "CHI");
    let Some(found) = all.iter().find(|found| found.game == game) else {
        panic!("Commanders at Vikings has a side");
    };
    assert_eq!(found.root_for, team("WAS"));
    assert_eq!(found.decided_by, DecidedBy::Rules);
    let side = |goal, strength| {
        let mut sides = found.sides.iter();
        sides
            .find(|side| side.goal == goal && matches!(side.by, By::Strength(_)) == strength)
            .map(|side| side.root_for)
    };
    assert_eq!(side(Goal::Division, false), Some(team("WAS")));
    assert_eq!(side(Goal::TOP_SEED, true), Some(team("MIN")));
    // Winning out puts the Vikings behind, so their loss is no step toward
    // the No. 1 seed.
    assert_eq!(side(Goal::TOP_SEED, false), None);
}

/// Jim, 2026-12-27: "Is a tie in the vikings commanders game ideal". With a
/// Bears win over the Lions it does what a Vikings loss does.
#[test]
fn a_vikings_tie_or_loss_and_a_bears_win_over_the_lions_win_the_north() {
    let field = bears_12_3();
    let state = |vikings: Outcome| {
        let after = field.after(index(&field, "2026_16_WAS_MIN"), vikings);
        let after = after.after(index(&after, "2026_17_DET_CHI"), Outcome::HomeWin);
        needs(&after, team("CHI"), Goal::Division).state
    };
    assert_eq!(state(Outcome::AwayWin), State::Clinched);
    assert_eq!(state(Outcome::Tie), State::Clinched);
    assert_eq!(state(Outcome::HomeWin), State::Open);
}

/// Jim, 2026-12-27: "there should be lots of games that have impact this
/// week, not just the 3 we have listed". The side is the team the Bears beat
/// and the 49ers didn't, or the one that beat neither of them less.
#[test]
fn games_that_only_move_strength_of_victory_have_a_side() {
    let field = bears_12_3();
    let picks: Vec<(&str, &str)> = found(&field, "CHI")
        .iter()
        .filter(|found| found.decided_by == DecidedBy::Strength)
        .map(|found| (field.left[found.game].id.as_str(), found.root_for.abbr()))
        .collect();
    assert_eq!(
        picks,
        [
            ("2026_16_BUF_DEN", "BUF"),
            ("2026_16_LA_SEA", "SEA"),
            ("2026_16_ARI_NO", "NO"),
            ("2026_16_CAR_PIT", "CAR"),
            ("2026_16_JAX_DAL", "JAX"),
            ("2026_16_LAC_MIA", "MIA"),
            ("2026_16_TEN_LV", "TEN"),
        ]
    );
}

/// The Bears win out and the 49ers lose to the Chiefs and the Cardinals: 14-3
/// each, and strength of victory gives the No. 1 seed.
#[test]
fn the_top_seed_can_come_down_to_strength_of_victory() {
    let field = bears_12_3();
    let (bears, niners) = (team("CHI"), team("SF"));
    let Some(finish) = comes_down_to_it(&field, bears, Goal::TOP_SEED, niners) else {
        panic!("there is such a finish");
    };
    assert!(settled_by_it(
        &field,
        bears,
        Goal::TOP_SEED,
        niners,
        &finish
    ));
    // Any other goal, or the same finish cut short, isn't.
    assert!(!settled_by_it(
        &field,
        bears,
        Goal::Playoffs,
        niners,
        &finish
    ));
    assert!(!settled_by_it(
        &field,
        bears,
        Goal::TOP_SEED,
        niners,
        &finish[1..]
    ));
}

/// The side raises the team's strength of victory against the rival's in
/// every finish that has them level, by the standings code's own count.
#[test]
fn a_strength_side_is_better_in_every_level_finish() {
    let full = parse(SEASONS);
    let mut dice = Dice(88_172_645_463_325_252);
    let mut checked = 0;
    let mut fields = vec![bears_12_3()];
    for (year, week) in [(2023, 17), (2024, 17)] {
        match full.as_of(year, week) {
            Ok(before) => fields.push(field(&before, year)),
            Err(error) => panic!("{year} week {week}: {error}"),
        }
    }
    for field in &fields {
        for _ in 0..60 {
            let mut results = dice.finish(field);
            for team in Team::all() {
                for rival in team.conference().teams().filter(|&rival| rival != team) {
                    let place = dice.roll(field.left.len() as u64) as usize;
                    let game = &field.left[place];
                    let Some(winner) = better_result(field, team, rival, game, false) else {
                        continue;
                    };
                    let mut margin = |outcome: Outcome| {
                        results[place] = outcome;
                        let end = played(field, |index| results[index]);
                        let record = |team| {
                            let record = end.record(team);
                            2 * record.wins + record.ties
                        };
                        let strength = |team| end.strength_of_victory(team).pct();
                        (record(team) == record(rival)).then(|| strength(team) - strength(rival))
                    };
                    let good = margin(game.win(winner));
                    let bad = margin(game.win(game.opponent(winner)));
                    if let (Some(good), Some(bad)) = (good, bad) {
                        assert!(good > bad - 1e-12, "{team} and {rival}: {}", game.id);
                        checked += 1;
                    }
                }
            }
        }
    }
    assert!(checked > 300, "only {checked} finishes were level");
}

/// A result taken as final is the season with that game played.
#[test]
fn a_fixed_result_is_the_same_answer_as_the_final() {
    let field_before = bears_12_3();
    let mut games = parse(WEEK_15).games().to_vec();
    for game in &mut games {
        match game.id.as_str() {
            "2026_16_GB_CHI" => game.score = Some(Score { away: 19, home: 21 }),
            "2026_16_WAS_MIN" => game.score = Some(Score { away: 24, home: 20 }),
            _ => {}
        }
    }
    let final_field = field(&Schedule::from_games(games), 2026);
    let fixed = field_before.after(index(&field_before, "2026_16_WAS_MIN"), Outcome::AwayWin);
    assert_eq!(fixed.points, final_field.points);
    assert_eq!(fixed.left, final_field.left);
    for team in ["CHI", "MIN", "DET", "SEA"].map(team) {
        for goal in [Goal::Playoffs, Goal::Division, Goal::TOP_SEED] {
            let now = needs(&fixed, team, goal);
            assert_eq!(now, needs(&final_field, team, goal), "{team}");
        }
    }
}

/// What a card calls clinched or out after a result is so in every finish
/// with that result, and a team's own game is never rooted against.
#[test]
fn what_a_result_settles_holds_in_random_finishes() {
    let full = parse(SEASONS);
    let mut dice = Dice(362_436_069_362_436_069);
    let mut held = 0;
    for (year, week) in [(2020, 16), (2024, 17), (2025, 18), (2023, 18)] {
        let Ok(before) = full.as_of(year, week) else {
            panic!("{year} should go back to week {week}");
        };
        let field = field(&before, year);
        let finishes: Vec<Vec<Outcome>> = (0..60).map(|_| dice.finish(&field)).collect();
        for team in Team::all() {
            for found in moves(&field, team, &open(&field, team)) {
                let game = &field.left[found.game];
                if game.has(team) {
                    assert_eq!(found.root_for, team, "{year} week {week}");
                }
                for (ledgers, outcome) in found.after.iter().zip(OUTCOMES) {
                    for needs in ledgers.iter().filter(|needs| needs.state != State::Open) {
                        let want = match needs.state {
                            State::Clinched => Value::In,
                            _ => Value::Out,
                        };
                        for finish in &finishes {
                            let mut finish = finish.clone();
                            finish[found.game] = outcome;
                            let got = value(&field, team, needs.goal, &finish);
                            assert_eq!(got, Some(want), "{year} week {week}, {team}: {}", game.id);
                            held += 1;
                        }
                    }
                }
            }
        }
    }
    assert!(held > 5_000, "only {held} facts were held against a finish");
}

/// Over random finishes the side a goal takes reaches it more often. The
/// order is by what is certain, so a few sides may do worse; more than one
/// in a hundred is a bug (decision 0025, "A side is really the better
/// side").
#[test]
fn a_side_reaches_its_goal_more_often() {
    let full = parse(SEASONS);
    let mut dice = Dice(521_288_629_546_311);
    let (mut better, mut worse) = (0, 0);
    for (year, week) in [(2017, 16), (2020, 16), (2023, 18), (2024, 17), (2025, 17)] {
        let Ok(before) = full.as_of(year, week) else {
            panic!("{year} should go back to week {week}");
        };
        let field = field(&before, year);
        let finishes: Vec<(Vec<Outcome>, Vec<Vec<Team>>)> = (0..1_500)
            .map(|_| {
                let results = dice.finish(&field);
                let end = played(&field, |index| results[index]);
                let seeds = ["CHI", "BUF"].map(|abbr| {
                    let conference = team(abbr).conference();
                    end.seeds(conference, field.wild_cards, &mut |_| 0)
                });
                (results, seeds.to_vec())
            })
            .collect();
        for team in Team::all() {
            for found in moves(&field, team, &open(&field, team)) {
                let game = &field.left[found.game];
                for side in found.sides.iter().filter(|side| side.by == By::Ledger) {
                    let seed = side.goal.seed(field.wild_cards);
                    let chance = |winner: Team| {
                        let with = finishes
                            .iter()
                            .filter(|(results, _)| results[found.game] == game.win(winner));
                        let made = with.clone().filter(|(_, seeds)| {
                            seeds
                                .iter()
                                .any(|s| s.iter().take(seed).any(|&t| t == team))
                        });
                        let count = with.count() as f64;
                        (made.count() as f64 / count, count)
                    };
                    let (good, n) = chance(side.root_for);
                    let (bad, m) = chance(game.opponent(side.root_for));
                    let error = (good * (1.0 - good) / n + bad * (1.0 - bad) / m).sqrt();
                    if good - bad > 3.0 * error {
                        better += 1;
                    } else if bad - good > 3.0 * error {
                        worse += 1;
                    }
                }
            }
        }
    }
    assert!(better > 200, "only {better} sides could be told apart");
    assert!(
        worse * 100 < better,
        "{worse} sides did worse, {better} better"
    );
}

/// Week 16 of 2026 as played, all but Giants at Lions on Monday night.
const WEEK_16: [(&str, u16, u16); 15] = [
    ("2026_16_HOU_PHI", 17, 13),
    ("2026_16_GB_CHI", 19, 21),
    ("2026_16_BUF_DEN", 24, 20),
    ("2026_16_LA_SEA", 13, 20),
    ("2026_16_CIN_IND", 41, 23),
    ("2026_16_WAS_MIN", 17, 10),
    ("2026_16_TB_ATL", 26, 9),
    ("2026_16_CLE_BAL", 20, 23),
    ("2026_16_LAC_MIA", 22, 20),
    ("2026_16_ARI_NO", 16, 41),
    ("2026_16_NE_NYJ", 0, 34),
    ("2026_16_CAR_PIT", 16, 6),
    ("2026_16_TEN_LV", 10, 16),
    ("2026_16_SF_KC", 9, 20),
    ("2026_16_JAX_DAL", 30, 24),
];

/// 2026 before the Lions' Monday night game, the last one of week 16.
fn lions_on_monday() -> Field {
    let mut games = parse(WEEK_15).games().to_vec();
    for (id, away, home) in WEEK_16 {
        match games.iter_mut().find(|game| game.id == id) {
            Some(game) => game.score = Some(Score { away, home }),
            None => panic!("{id} is not in the fixture"),
        }
    }
    field(&Schedule::from_games(games), 2026)
}

/// The goal's magic number as the page shows it after a result, behind where
/// the goal stands: the smaller, the closer.
fn shown(needs: &Needs) -> (u8, u32) {
    let state = match needs.state {
        State::Clinched => 0,
        State::Open => 1,
        State::Out => 2,
    };
    (state, needs.number().unwrap_or(u32::MAX))
}

/// The live audit of 2026-12-28: the Lions' card said "A Lions win or a tie
/// counts toward the NFC No. 1 seed." A tie left that number at 4, as a loss
/// did, and the card left out the NFC North, which a win or a tie took from
/// 4 to 3. In a team's own game no rival is playing, so every number moves.
#[test]
fn the_lions_own_game_counts_every_number_and_a_tie_only_where_it_does_as_much() {
    let field = lions_on_monday();
    let all = found(&field, "DET");
    let [card] = all.as_slice() else {
        panic!("one game is left this week, not {}", all.len());
    };
    assert_eq!(field.left[card.game].id, "2026_16_NYG_DET");
    assert_eq!(card.root_for, team("DET"));
    assert_eq!(card.decided_by, DecidedBy::Rules);
    let number = |result: usize, goal: Goal| {
        let mut ledgers = card.after[result].iter();
        ledgers
            .find(|needs| needs.goal == goal)
            .and_then(Needs::number)
    };
    // A home win, an away win, a tie.
    let north = [0, 1, 2].map(|result| number(result, Goal::Division));
    assert_eq!(north, [Some(3), Some(4), Some(3)]);
    let top = [0, 1, 2].map(|result| number(result, Goal::TOP_SEED));
    assert_eq!(top, [Some(3), Some(4), Some(4)]);
    let or_tie = |goal: Goal| {
        let mut sides = card.sides.iter();
        sides
            .find(|side| side.goal == goal && side.by == By::Ledger)
            .map(|side| (side.root_for, side.or_tie))
    };
    assert_eq!(or_tie(Goal::Division), Some((team("DET"), true)));
    assert_eq!(or_tie(Goal::TOP_SEED), Some((team("DET"), false)));
}

/// "Or a tie" is said of a team's own game only where the tie leaves the
/// goal where the win does, by the numbers the page shows after each. Held
/// for all 32 teams in weeks with one to three games left.
#[test]
fn a_tie_in_a_teams_own_game_counts_only_where_it_does_as_much_as_a_win() {
    let full = parse(SEASONS);
    let mut fields = vec![lions_on_monday(), bears_12_3()];
    for (year, week) in [(2024, 17), (2025, 17)] {
        let Ok(before) = full.as_of(year, week) else {
            panic!("{year} should go back to week {week}");
        };
        fields.push(field(&before, year));
    }
    let (mut with_tie, mut win_only) = (0, 0);
    for field in &fields {
        for team in Team::all() {
            for card in moves(field, team, &open(field, team)) {
                let game = &field.left[card.game];
                if !game.has(team) {
                    continue;
                }
                let win = usize::from(game.away == team);
                for side in card.sides.iter().filter(|side| side.by == By::Ledger) {
                    let after = |result: usize| {
                        let mut ledgers = card.after[result].iter();
                        match ledgers.find(|needs| needs.goal == side.goal) {
                            Some(needs) => shown(needs),
                            None => panic!("{team}: {} has no ledger", game.id),
                        }
                    };
                    let (won, lost, tied) = (after(win), after(1 - win), after(2));
                    assert_eq!(side.root_for, team, "{}", game.id);
                    assert!(won <= lost, "{team}, {:?}: {won:?} and {lost:?}", side.goal);
                    if side.or_tie {
                        assert!(tied <= won, "{team}, {:?}: {tied:?}", side.goal);
                        with_tie += 1;
                    } else {
                        win_only += 1;
                    }
                }
            }
        }
    }
    assert!(with_tie > 5, "only {with_tie} sides said \"or a tie\"");
    assert!(win_only > 5, "only {win_only} sides were for a win alone");
}
