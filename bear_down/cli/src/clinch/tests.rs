//! Every claim is checked against played-out finishes: what the section
//! calls certain has to hold in each of them.

use bear_down_core::{Outcome, Schedule, Score, Team};

use super::field::{Field, Goal, points};
use super::numbers::{Needs, State, needs};
use super::search::reaches;
use super::week::{Result, Span, scenarios};
use super::{Clinch, Marks, section};

/// Every 2002 to 2025 game; see `core/fixtures/README.md`.
const SEASONS: &str = include_str!("../../../core/fixtures/seasons.csv");
/// The 2026 season through week 15, with the Bears 11-3.
const WEEK_15: &str = include_str!("../../../core/fixtures/season-2026-week-15.csv");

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

/// Late in 2026, with `scores` (id, away, home) filled in.
fn late_2026(scores: &[(&str, u16, u16)]) -> Schedule {
    let mut games = parse(WEEK_15).games().to_vec();
    for &(id, away, home) in scores {
        match games.iter_mut().find(|game| game.id == id) {
            Some(game) => {
                game.score = Some(Score { away, home });
            }
            None => panic!("{id} is not in the fixture"),
        }
    }
    Schedule::from_games(games)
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

fn clinch(schedule: &Schedule, abbr: &str) -> Clinch {
    let section = schedule
        .season(2026)
        .and_then(|season| section(&season, team(abbr)));
    match section {
        Some(clinch) => clinch,
        None => panic!("the {abbr} should have a section"),
    }
}

/// The Bears beat the Packers 21-19 on December 25, 2026.
const BEARS_WIN: (&str, u16, u16) = ("2026_16_GB_CHI", 19, 21);

#[test]
fn the_bears_are_two_wins_away_with_magic_numbers_three_and_two() {
    let schedule = late_2026(&[BEARS_WIN]);
    let field = field(&schedule, 2026);
    let bears = needs(&field, team("CHI"), Goal::Division);
    assert_eq!(bears.state, State::Open);
    assert_eq!(bears.rivals, vec![(team("DET"), 3), (team("MIN"), 2)]);
    assert_eq!(bears.wins, Some(2), "winning out is enough");

    let clinch = clinch(&schedule, "CHI");
    assert!(clinch.clinched(Goal::Playoffs));
    assert!(!clinch.clinched(Goal::Division));
    let Some(north) = clinch.goals.iter().find(|goal| goal.goal == "division") else {
        panic!("no NFC North entry");
    };
    assert_eq!(north.title, "NFC North");
    assert_eq!(north.value, "2 wins away");
    assert_eq!(
        north.lines,
        [
            "The Bears clinch by winning out, whatever anyone else does.",
            "Magic numbers: 3 against the Lions and 2 against the Vikings. Both have to reach zero.",
            "Beating the Lions takes 3 off: it is a Bears win, a Lions loss and the tiebreaker. Losing to them could cost the Bears a tie.",
        ]
    );
    assert!(!north.ways.is_empty());
}

/// Jim, 2026-12-26: "in order from least favorable to most. So playoffs,
/// division, #3 seed, #2 seed, #1 seed."
#[test]
fn goals_go_from_the_least_to_the_most_a_team_can_clinch() {
    let clinch = clinch(&late_2026(&[BEARS_WIN]), "CHI");
    let titles: Vec<&str> = clinch
        .goals
        .iter()
        .map(|goal| goal.title.as_str())
        .collect();
    assert_eq!(
        titles,
        [
            "Playoffs",
            "NFC North",
            "No. 3 seed or better",
            "No. 2 seed or better",
            "NFC No. 1 seed",
        ]
    );
}

/// Each goal is part of the next, so none is ever clinched, out or closer
/// out of order.
#[test]
fn a_better_goal_is_never_easier() {
    let full = parse(SEASONS);
    let rank = |state| match state {
        State::Clinched => 0,
        State::Open => 1,
        State::Out => 2,
    };
    for (year, week) in [(2023, 17), (2024, 17), (2025, 18)] {
        let Ok(before) = full.as_of(year, week) else {
            panic!("{year} should go back to week {week}");
        };
        let field = field(&before, year);
        for team in Team::all() {
            let all = Goal::ALL.map(|goal| needs(&field, team, goal));
            for pair in all.windows(2) {
                let [easier, better] = pair else { continue };
                let context = format!("{year} week {week}, {team}: {easier:?}, {better:?}");
                assert!(rank(easier.state) <= rank(better.state), "{context}");
                if let (Some(wins), State::Open) = (better.wins, easier.state) {
                    assert!(easier.wins.is_some_and(|fewer| fewer <= wins), "{context}");
                }
            }
        }
    }
}

/// A wild card can't be a top three seed, so a team out of its division
/// isn't told so three times.
#[test]
fn a_team_out_of_its_division_has_no_second_or_third_seed_to_read() {
    let schedule = late_2026(&[BEARS_WIN]);
    let field = field(&schedule, 2026);
    let mut seen = 0;
    for team in Team::all() {
        let Some(clinch) = super::entry::section(&field, team) else {
            continue;
        };
        if clinch.out(Goal::Division) == Some(true) {
            seen += 1;
            assert_eq!(clinch.out(Goal::ThirdSeed), None, "{team}");
            assert_eq!(clinch.out(Goal::SecondSeed), None, "{team}");
        }
    }
    assert!(seen > 0, "some team is out of its division by week 16");
}

/// Why the Lions' number is 3 and not 2: with one Bears win and one Lions
/// loss, the Lions can still win the division.
#[test]
fn any_two_results_are_not_enough_against_the_lions() {
    let schedule = late_2026(&[
        BEARS_WIN,
        ("2026_16_WAS_MIN", 20, 17),
        ("2026_16_NYG_DET", 20, 17),
        ("2026_17_MIN_NYJ", 17, 20),
        ("2026_17_DET_CHI", 20, 17),
        ("2026_18_CHI_MIN", 20, 17),
        ("2026_18_DET_GB", 20, 17),
    ]);
    let field = field(&schedule, 2026);
    let record = |abbr| field.points[team(abbr).index()];
    assert_eq!((record("CHI"), record("DET")), (26, 26), "both 13-4");
    let north = |abbr| needs(&field, team(abbr), Goal::Division).state;
    assert_eq!(north("DET"), State::Clinched);
    assert_eq!(north("CHI"), State::Out);
}

/// Jim, 2026-12-26: "if we didn't play them, then the magic number would be 2
/// due to tie breaker". The Bears won the first game, so without the second
/// they win any tie with the Lions; with it, the Lions can still even the
/// series and win the tie on division record.
#[test]
fn without_a_second_lions_game_the_number_would_be_two() {
    let mut games = late_2026(&[BEARS_WIN]).games().to_vec();
    // The Lions go to Arizona and the Raiders come to Chicago instead.
    for game in &mut games {
        match game.id.as_str() {
            "2026_17_DET_CHI" => game.home_team = "ARI".to_string(),
            "2026_17_LV_ARI" => game.home_team = "CHI".to_string(),
            _ => {}
        }
    }
    let field = field(&Schedule::from_games(games), 2026);
    let bears = needs(&field, team("CHI"), Goal::Division);
    assert_eq!(bears.rivals, vec![(team("DET"), 2), (team("MIN"), 2)]);
    assert_eq!(bears.tiebreak_games, []);
}

/// Beating the Lions finishes them: their number goes from 3 to nothing.
#[test]
fn beating_the_lions_takes_all_three_off() {
    let schedule = late_2026(&[BEARS_WIN]);
    let before = field(&schedule, 2026);
    let (bears, lions) = (team("CHI"), team("DET"));
    assert_eq!(
        needs(&before, bears, Goal::Division).tiebreak_games,
        [lions]
    );
    let Some(after) = before.after_win(bears, lions) else {
        panic!("they play in week 17");
    };
    let left = needs(&after, bears, Goal::Division);
    assert_eq!(left.rivals, vec![(team("MIN"), 1)]);
}

/// The definition the page links to: games + 1 - wins - the rival's losses,
/// or one less when the team is sure to win a tie.
#[test]
fn every_number_is_the_standard_formula_or_one_less() {
    let full = parse(SEASONS);
    let mut checked = 0;
    for (year, week) in [(2023, 16), (2024, 17), (2025, 17)] {
        let Ok(before) = full.as_of(year, week) else {
            panic!("{year} should go back to week {week}");
        };
        let field = field(&before, year);
        for team in Team::all() {
            for goal in [Goal::Division, Goal::TopSeed] {
                for (rival, number) in needs(&field, team, goal).rivals {
                    let own = field.standings.record(team);
                    let other = field.standings.record(rival);
                    if own.ties + other.ties > 0 {
                        continue;
                    }
                    let formula = 17 + 1 - own.wins - other.losses;
                    assert!(
                        number == formula || number + 1 == formula,
                        "{year} week {week}, {team} against {rival}: {number}, formula {formula}"
                    );
                    checked += 1;
                }
            }
        }
    }
    assert!(checked > 50, "only {checked} numbers were checked");
}

/// The app's tests read both fixtures (`web/src/screens/clinch.rs`), so the
/// app and the prerendered page show the same words in the same markup.
#[test]
fn the_apps_fixtures_are_what_this_writes() {
    let clinch = clinch(&late_2026(&[BEARS_WIN]), "CHI");
    let json = include_str!("../../../web/tests/fixtures/clinch.json");
    match serde_json::from_str::<Clinch>(json) {
        Ok(fixture) => assert_eq!(fixture, clinch),
        Err(error) => panic!("clinch.json: {error}"),
    }
    let html = include_str!("../../../web/tests/fixtures/clinch.html");
    assert_eq!(super::html::section(&clinch), html.trim_end());
}

#[test]
fn a_game_that_counts_toward_a_goal_says_so() {
    let clinch = clinch(&late_2026(&[BEARS_WIN]), "CHI");
    let line = clinch
        .helps
        .iter()
        .find(|help| help.id.contains("DET"))
        .map(|help| help.line.as_str());
    assert!(
        line.is_some_and(|line| line.starts_with("A Lions loss counts toward the NFC North")),
        "{line:?}"
    );
    assert_eq!(clinch.help("2026_17_DET_CHI"), None, "not this week's game");
}

#[test]
fn nothing_is_said_before_it_is_certain_or_close() {
    let full = parse(SEASONS);
    let Ok(early) = full.as_of(2024, 5) else {
        panic!("2024 should go back to week 5");
    };
    let Some(season) = early.season(2024) else {
        panic!("no 2024 season");
    };
    for team in Team::all() {
        assert_eq!(section(&season, team), None, "{team}");
    }
}

#[test]
fn nothing_is_left_to_say_once_the_season_is_over() {
    let full = parse(SEASONS);
    let Some(season) = full.season(2024) else {
        panic!("no 2024 season");
    };
    assert_eq!(section(&season, team("CHI")), None);
    assert!(Marks::new(&season).is_none());
}

#[test]
fn a_season_with_a_canceled_game_has_no_numbers() {
    // The 2022 Bills at Bengals game was never played, so seeds went by
    // win percentage and wins alone can't rank them.
    let full = parse(SEASONS);
    let Ok(before) = full.as_of(2022, 18) else {
        panic!("2022 should go back to week 18");
    };
    let Some(season) = before.season(2022) else {
        panic!("no 2022 season");
    };
    assert!(Field::new(&season).is_err());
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

    /// One game's result: a tie now and then, else either side.
    fn result(&mut self) -> Outcome {
        match self.roll(20) {
            0 => Outcome::Tie,
            roll if roll % 2 == 0 => Outcome::HomeWin,
            _ => Outcome::AwayWin,
        }
    }
}

/// One team's goal and what the code says about it.
struct Claim {
    team: Team,
    needs: Needs,
    ways: Vec<Vec<Result>>,
}

fn claims(field: &Field) -> Vec<Claim> {
    Team::all()
        .flat_map(|team| Goal::ALL.map(|goal| (team, goal)))
        .map(|(team, goal)| {
            let needs = needs(field, team, goal);
            let ways = if needs.state == State::Open && field.games_left(team) <= 2 {
                scenarios(field, team, goal, Span::Season)
            } else {
                Vec::new()
            };
            Claim { team, needs, ways }
        })
        .collect()
}

/// Whether `claim` says the finish in `results` clinches the goal.
fn promises(claim: &Claim, field: &Field, end: &[u32; 32], results: &[Outcome]) -> bool {
    let needs = &claim.needs;
    let gained = end[claim.team.index()] - field.points[claim.team.index()];
    let reached = |&(rival, number): &(Team, u32)| {
        let lost = field.most(rival) - end[rival.index()];
        gained + lost >= 2 * number
    };
    let by_number = !needs.rivals.is_empty()
        && if needs.goal == Goal::Playoffs {
            needs.rivals.iter().any(reached)
        } else {
            needs.rivals.iter().all(reached)
        };
    let happened = |result: &Result| {
        results[result.game] == field.left[result.game].win(result.winner)
            || (result.or_tie && results[result.game] == Outcome::Tie)
    };
    needs.state == State::Clinched
        || needs.wins.is_some_and(|wins| gained >= 2 * wins)
        || by_number
        || claim.ways.iter().any(|way| way.iter().all(happened))
}

#[test]
fn every_claim_holds_in_every_finish_played_out() {
    let full = parse(SEASONS);
    let mut dice = Dice(88_172_645_463_325_252);
    let mut kept = 0;
    // 2017 week 15 and 2020 week 16 are the hardest ties found so far.
    for (year, week) in [(2017, 15), (2020, 16), (2023, 17), (2024, 18)] {
        let Ok(before) = full.as_of(year, week) else {
            panic!("{year} should go back to week {week}");
        };
        let field = field(&before, year);
        let claims = claims(&field);
        for _ in 0..100 {
            let mut standings = field.standings.clone();
            let mut end = field.points;
            let results: Vec<Outcome> = field.left.iter().map(|_| dice.result()).collect();
            for (game, &result) in field.left.iter().zip(&results) {
                standings.add_result(game.home, game.away, result);
                let (home, away) = points(result);
                end[game.home.index()] += home;
                end[game.away.index()] += away;
            }
            for claim in &claims {
                let goal = claim.needs.goal;
                // A finish the points steps would settle proves nothing.
                let Some(made) = reaches(&standings, claim.team, goal, field.wild_cards, true)
                else {
                    continue;
                };
                let context = format!("{year} week {week}, {}: {:?}", claim.team, claim.needs);
                if claim.needs.state == State::Out {
                    assert!(!made, "{context}");
                } else if promises(claim, &field, &end, &results) {
                    kept += 1;
                    assert!(made, "{context}");
                }
            }
        }
    }
    assert!(kept > 5_000, "only {kept} promises were put to the test");
}

/// The header after a win says what it settled, by the rules (BEAR-023).
#[test]
fn a_win_says_what_became_certain() {
    let lines = |scores: &[(&str, u16, u16)], abbr: &str| {
        crate::banner::of(&late_2026(scores), team(abbr)).map(|banner| banner.lines)
    };
    let said = lines(&[BEARS_WIN], "CHI").unwrap_or_default();
    assert_eq!(
        said,
        ["In the playoffs.", "2 wins away from the NFC North."]
    );
    // Their latest game before it was a loss, so no header.
    assert_eq!(lines(&[], "CHI"), None);
}
