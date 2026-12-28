//! Every claim is checked against played-out finishes: what the section
//! calls certain has to hold in each of them.

use bear_down_core::{Outcome, Schedule, Score, Team};

use super::entry::{no_harder_than_the_next, seed_title};
use super::{Clinch, Marks, section};
use bear_down_clinch::field::{DIVISION_SEEDS, points};
use bear_down_clinch::rules::reaches;
use bear_down_clinch::week::{Result, Span, scenarios};
use bear_down_clinch::{Field, Goal, Needs, State, needs, possible_seeds};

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

/// The day after, with the Vikings' loss to the Commanders.
const VIKINGS_LOST: [(&str, u16, u16); 2] = [BEARS_WIN, ("2026_16_WAS_MIN", 24, 17)];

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
}

/// Jim, 2026-12-26: "we should just list the seed they have clinched ...
/// Then only list scenarios that differ", each a "clear combination of win
/// division" and the seed it brings.
#[test]
fn the_bears_see_what_is_clinched_and_every_seed_they_can_end_on() {
    let schedule = late_2026(&[BEARS_WIN]);
    let clinch = clinch(&schedule, "CHI");
    let rows: Vec<[&str; 3]> = clinch
        .goals
        .iter()
        .map(|goal| {
            [
                goal.title.as_str(),
                goal.value.as_str(),
                goal.short.as_str(),
            ]
        })
        .collect();
    assert_eq!(
        rows,
        [
            ["Playoffs", "Clinched", "At least the 7 seed"],
            [
                "Wild card (6 seed)",
                "Magic number 1",
                "Win 1, or any of 7 other results"
            ],
            [
                "Wild card (5 seed)",
                "Magic number 2",
                "Beat Vikings, or win 1 + Vikings lose 1"
            ],
            [
                "Win division (2 seed)",
                "Magic number 3",
                "Win out, or beat Lions + Vikings lose 1"
            ],
            [
                "Win conference (1 seed)",
                "Magic number 5",
                "Win out + 49ers lose to Eagles and 1 more"
            ],
        ]
    );
}

/// Jim, 2026-12-27: "I meant one line then an accordion for ALL the details,
/// not an accordion for each scenario".
#[test]
fn a_row_is_one_line_with_every_way_behind_one_tap() {
    let clinch = clinch(&late_2026(&VIKINGS_LOST), "CHI");
    let rows: Vec<[&str; 3]> = clinch
        .goals
        .iter()
        .map(|goal| {
            [
                goal.title.as_str(),
                goal.short.as_str(),
                goal.value.as_str(),
            ]
        })
        .collect();
    assert_eq!(
        rows,
        [
            ["Playoffs", "At least the 6 seed", "Clinched"],
            [
                "Wild card (5 seed)",
                "Win 1 or Vikings lose 1",
                "Magic number 1"
            ],
            [
                "Win division (2 seed)",
                "Beat Lions, or win 1 + Lions lose 2",
                "Magic number 3"
            ],
            [
                "Win conference (1 seed)",
                "Win out + 49ers lose to Eagles and 1 more",
                "Magic number 5"
            ],
        ]
    );
    // Only the 1 seed's line leaves ways out, and it says so.
    let more: Vec<Option<&str>> = clinch.goals.iter().map(|g| g.more.as_deref()).collect();
    assert_eq!(
        more,
        [None, None, None, Some("Other ways exist, tap to see")]
    );
    let [playoffs, fifth, north, first] = clinch.goals.as_slice() else {
        panic!("four rows");
    };
    // Their lines say it all, so they have nothing to open.
    for row in [playoffs, fifth] {
        assert!(row.every.is_empty() && row.lines.is_empty() && row.maybe.is_none());
    }
    let titles = |row: &super::entry::GoalEntry| -> Vec<String> {
        row.every.iter().map(|way| way.title.clone()).collect()
    };
    // Why one game is enough is said once, on that way.
    assert!(north.lines.is_empty());
    let why = "Counts for all 3: a win, a Lions loss and the tiebreaker.";
    assert_eq!(north.every[0].why.as_deref(), Some(why));
    assert_eq!(
        titles(north),
        ["Beat Lions", "Beat Vikings + Lions lose to Giants, Packers"]
    );
    assert_eq!(
        titles(first),
        [
            "Win out + 49ers lose to Eagles, Chiefs",
            "Win out + 49ers lose to Eagles, Cardinals",
            "Beat Vikings + 49ers lose to Eagles, Chiefs, Cardinals + Lions lose to Giants, Packers"
        ]
    );
    let why = "At worst the Bears and the 49ers both finish 14-3, and the Bears win the tie, 5-1 to 4-2 against teams both played (Dolphins, Eagles, Vikings, Falcons and Seahawks).";
    assert_eq!(first.every[0].why.as_deref(), Some(why));
    let maybe = first.maybe.as_ref();
    assert_eq!(
        maybe.map(|maybe| maybe.title.as_str()),
        Some("2 more could come down to strength of victory")
    );
    // Both teams, now and at the lowest and highest, for each of the two.
    let strength = maybe.map_or(&[][..], |maybe| &maybe.strength);
    let teams: Vec<Vec<&str>> = strength
        .iter()
        .map(|teams| teams.iter().map(|entry| entry.team.as_str()).collect())
        .collect();
    assert_eq!(teams, [["Bears", "49ers"], ["Bears", "49ers"]]);
    let bears = &strength[0][0];
    assert_eq!(
        [&bears.now, &bears.low, &bears.high],
        [".456", ".450", ".525"]
    );
    // Each can end level, and strength of schedule is then the Bears'.
    let maybe = maybe.map(|maybe| (&maybe.level[..], maybe.schedule.as_deref()));
    assert_eq!(
        maybe,
        Some((
            &[
                "Level if, in the other games, teams the 49ers beat win exactly 5 more than teams the Bears beat.".to_string(),
                "Level if, in the other games, teams the Bears beat win exactly 1 more than teams the 49ers beat.".to_string(),
            ][..],
            Some("If it ends level, strength of schedule decides, and the Bears win it. Now: Bears .502, 49ers .465.")
        ))
    );
    assert!(first.note.is_some());
    let rule = clinch.rule.unwrap_or_default();
    assert!(rule.ends_with("Ways that need a tie game aren't listed."));
}

/// Two ways never have the same words, whoever the team is.
#[test]
fn no_two_ways_of_a_row_read_the_same() {
    let schedule = late_2026(&VIKINGS_LOST);
    let Some(season) = schedule.season(2026) else {
        panic!("no 2026 season");
    };
    let mut rows = 0;
    for team in Team::all() {
        for goal in section(&season, team).into_iter().flat_map(|c| c.goals) {
            let mut titles: Vec<&str> = goal.every.iter().map(|way| way.title.as_str()).collect();
            let count = titles.len();
            titles.sort_unstable();
            titles.dedup();
            assert_eq!(titles.len(), count, "{team}, {}: {titles:?}", goal.title);
            rows += usize::from(count > 0);
        }
    }
    assert!(rows > 10, "only {rows} rows list their ways");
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
            let mut all: Vec<Needs> = field
                .goals()
                .into_iter()
                .map(|goal| needs(&field, team, goal))
                .collect();
            no_harder_than_the_next(&mut all);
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
}

/// Beating the Lions finishes them: their number goes from 3 to nothing.
#[test]
fn beating_the_lions_takes_all_three_off() {
    let after = field(&late_2026(&[BEARS_WIN, ("2026_17_DET_CHI", 17, 20)]), 2026);
    let bears = team("CHI");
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
            for goal in [1, 2, 3, 4].map(|seed| Goal::seeded(seed, 3)) {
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
    let clinch = clinch(&late_2026(&VIKINGS_LOST), "CHI");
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
        line.is_some_and(
            |line| line.starts_with("A Lions loss or a tie counts toward the NFC North")
        ),
        "{line:?}"
    );
    assert_eq!(clinch.side("2026_17_DET_CHI"), None, "not this week's game");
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
        .flat_map(|team| field.goals().into_iter().map(move |goal| (team, goal)))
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
        && if needs.goal.seed(field.wild_cards) > DIVISION_SEEDS {
            needs.rivals.iter().any(reached)
        } else {
            needs.rivals.iter().all(reached)
        };
    let happened = |result: &Result| {
        results[result.game] == field.left[result.game].win(result.winner)
            || (result.or_tie && results[result.game] == Outcome::Tie)
    };
    // Winning out, with these losses to other teams besides.
    let won_out = gained == 2 * field.games_left(claim.team);
    let by_help = won_out
        && !needs.help.is_empty()
        && needs.help.iter().all(|&(rival, losses)| {
            let lost = field.most(rival) - end[rival.index()];
            let meetings = field.left.iter();
            let to_us: u32 = meetings
                .map(|game| u32::from(game.has(claim.team) && game.has(rival)))
                .sum();
            lost >= 2 * (losses + to_us)
        });
    needs.state == State::Clinched
        || by_help
        || needs.wins.is_some_and(|wins| gained >= 2 * wins)
        || by_number
        || claim.ways.iter().any(|way| way.iter().all(happened))
}

#[test]
fn every_claim_holds_in_every_finish_played_out() {
    let full = parse(SEASONS);
    let mut dice = Dice(88_172_645_463_325_252);
    let mut kept = 0;
    let mut seen = 0;
    // 2017 week 15 and 2020 week 16 are the hardest ties found so far.
    for (year, week) in [(2017, 15), (2020, 16), (2023, 17), (2024, 18)] {
        let Ok(before) = full.as_of(year, week) else {
            panic!("{year} should go back to week {week}");
        };
        let field = field(&before, year);
        let claims = claims(&field);
        let possible: Vec<(Team, Vec<usize>)> = Team::all()
            .map(|team| (team, possible_seeds(&field, team)))
            .collect();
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
            for (team, seeds) in &possible {
                let reached = |seed| {
                    let goal = Goal::seeded(seed, field.wild_cards);
                    reaches(&standings, *team, goal, field.wild_cards, true)
                };
                // The first seed or better it reaches is where it ended.
                let ended = (1..=DIVISION_SEEDS + field.wild_cards)
                    .find(|&seed| reached(seed) != Some(false));
                if let Some(seed) = ended.filter(|&seed| reached(seed) == Some(true)) {
                    assert!(
                        seeds.contains(&seed),
                        "{year} week {week}, {team} ended on {seed}, not in {seeds:?}"
                    );
                    seen += 1;
                }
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
    assert!(seen > 2_500, "only {seen} final seeds were checked");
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
    // One of the two wins is enough alone once the Vikings have lost.
    assert_eq!(
        lines(&VIKINGS_LOST, "CHI").unwrap_or_default(),
        [
            "In the playoffs.",
            "Beat the Lions to clinch the NFC North."
        ]
    );
    // Their latest game before it was a loss, so no header.
    assert_eq!(lines(&[], "CHI"), None);
}

/// Jim, 2026-12-26: "If a scenario exists for those they should be listed",
/// so two seeds that take the same have a row each.
#[test]
fn every_seed_a_team_can_end_on_has_a_row() {
    let schedule = late_2026(&[BEARS_WIN]);
    let field = field(&schedule, 2026);
    // Winning the North takes 12 wins, and nobody in the East or the South
    // can get there, so a Bears division title is never a 3 or a 4 seed.
    assert_eq!(possible_seeds(&field, team("CHI")), [1, 2, 5, 6, 7]);
    // Three teams with 10 wins or more are ahead of the Giants, so they win
    // their division or miss.
    assert_eq!(possible_seeds(&field, team("NYG")), [3, 4]);

    let bengals = clinch(&schedule, "CIN");
    let rows: Vec<&str> = bengals.goals.iter().map(|g| g.title.as_str()).collect();
    assert_eq!(
        rows,
        [
            "Playoffs",
            "Wild card (6 seed)",
            "Wild card (5 seed)",
            "Win division (4 seed)",
            "Win division (3 seed)",
            "Win division (2 seed)",
            "Win conference (1 seed)",
        ]
    );
    let same = |index: usize| bengals.goals.get(index).map(|goal| &goal.lines);
    assert_eq!(same(0), same(3), "winning out does both");
}

/// Winning the division is a playoff spot, so the spot never has the bigger
/// number, even where no one rival's losses would do it sooner.
#[test]
fn a_better_seed_never_has_a_smaller_number() {
    let number = |entry: &super::entry::GoalEntry| {
        let digits = entry.value.strip_prefix("Magic number ");
        digits.and_then(|digits| digits.parse::<u32>().ok())
    };
    let schedule = late_2026(&[BEARS_WIN]);
    let Some(season) = schedule.season(2026) else {
        panic!("no 2026 season");
    };
    let mut checked = 0;
    for team in Team::all() {
        let Some(clinch) = section(&season, team) else {
            continue;
        };
        let open = clinch.goals.iter().filter(|goal| goal.state == "open");
        let numbers: Vec<u32> = open.map(|goal| number(goal).unwrap_or(u32::MAX)).collect();
        assert!(numbers.is_sorted(), "{team}: {numbers:?}");
        checked += numbers.len();
    }
    assert!(checked > 30, "only {checked} rows were checked");
}

/// Jim, 2026-12-26: "First seed should read win conference", with the
/// division won or not.
#[test]
fn only_the_first_seed_is_named_for_the_conference() {
    let titles = |won| [1, 2, 3, 4].map(|seed| seed_title(seed, won));
    let first = "Win conference (1 seed)";
    assert_eq!(
        titles(false),
        [
            first,
            "Win division (2 seed)",
            "Win division (3 seed)",
            "Win division (4 seed)"
        ]
    );
    assert_eq!(titles(true), [first, "2 seed", "3 seed", "4 seed"]);
    assert_eq!(seed_title(5, false), "Wild card (5 seed)");
}

/// Jim, 2026-12-27: "root for commanders or vikings? Because vikings helps
/// us with #1 seed but that is pretty unlikely to happen?"
#[test]
fn a_card_names_the_tiebreaker_on_the_other_side() {
    let clinch = clinch(&late_2026(&[BEARS_WIN]), "CHI");
    let Some(game) = clinch.side("2026_16_WAS_MIN") else {
        panic!("Commanders at Vikings has a side");
    };
    assert_eq!((game.root_for.as_str(), game.counts()), ("WAS", true));
    assert_eq!(game.line, "A Vikings loss counts toward the NFC North.");
    assert_eq!(
        game.note.as_deref(),
        Some(
            "On the other side: a Vikings win raises the Bears' strength of victory against the 49ers, a tiebreaker for the NFC No. 1 seed."
        )
    );
}

/// A game that moves strength of victory only has a side and says why, and
/// isn't in `helps`, which an older page calls a magic number.
#[test]
fn a_strength_of_victory_game_says_what_it_moves() {
    let clinch = clinch(&late_2026(&[BEARS_WIN]), "CHI");
    let Some(game) = clinch.side("2026_16_ARI_NO") else {
        panic!("Cardinals at Saints has a side");
    };
    assert_eq!((game.root_for.as_str(), game.counts()), ("NO", false));
    assert_eq!(
        game.line,
        "A Saints win raises the Bears' strength of victory against the 49ers, a tiebreaker for the NFC No. 1 seed."
    );
    assert!(clinch.helps.iter().all(|help| help.id != game.id));
}

/// The team's own game says what winning does, and names both sides of a
/// split.
#[test]
fn every_card_has_words_and_a_split_names_both_sides() {
    let full = parse(SEASONS);
    let (mut own, mut split) = (0, 0);
    for (year, week) in [(2017, 16), (2020, 16), (2023, 17), (2025, 17)] {
        let Ok(before) = full.as_of(year, week) else {
            panic!("{year} should go back to week {week}");
        };
        let Some(season) = before.season(year) else {
            panic!("no {year} season");
        };
        for team in Team::all() {
            for game in section(&season, team).map_or(Vec::new(), |c| c.moves) {
                assert!(
                    game.line.ends_with('.'),
                    "{year} {}: {}",
                    game.id,
                    game.line
                );
                if game.id.contains(team.abbr()) && game.counts() {
                    assert_eq!(game.root_for, team.abbr());
                    let win = game.line.contains(" win ") || game.line.contains(" loss would");
                    assert!(win, "{}", game.line);
                    own += 1;
                }
                let numbers = game.scenarios.iter().filter(|s| s.by == "numbers");
                if numbers.clone().any(|s| s.root_for != game.root_for) {
                    let note = game.note.unwrap_or_default();
                    assert!(
                        note.starts_with("For the ") && note.contains("root for"),
                        "{note}"
                    );
                    split += 1;
                }
            }
        }
    }
    assert!(own > 20 && split > 0, "{own} own games, {split} splits");
}

/// Rewrites the web app's fixtures: `cargo test -- --ignored
/// rewrite_the_apps_fixtures`.
#[test]
#[ignore = "writes web/tests/fixtures"]
fn rewrite_the_apps_fixtures() {
    let clinch = clinch(&late_2026(&VIKINGS_LOST), "CHI");
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../web/tests/fixtures");
    let json = match serde_json::to_string_pretty(&clinch) {
        Ok(json) => json,
        Err(error) => panic!("{error}"),
    };
    let files = [
        ("clinch.json", json),
        ("clinch.html", super::html::section(&clinch)),
    ];
    for (name, text) in files {
        if let Err(error) = std::fs::write(format!("{folder}/{name}"), text + "\n") {
            panic!("{name}: {error}");
        }
    }
}

/// Week 16 of 2026 as played, all but Giants at Lions on Monday night.
const BEFORE_MONDAY: [(&str, u16, u16); 15] = [
    ("2026_16_HOU_PHI", 17, 13),
    BEARS_WIN,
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

/// The live audit of 2026-12-28: the card said "A Lions win or a tie counts
/// toward the NFC No. 1 seed.", though a tie left that number at 4 as a loss
/// did, and it left out the NFC North, which a win or a tie took to 3.
#[test]
fn a_teams_own_game_says_what_it_does_to_every_number() {
    let clinch = clinch(&late_2026(&BEFORE_MONDAY), "DET");
    let [card] = clinch.moves.as_slice() else {
        panic!("one game is left this week: {:?}", clinch.moves);
    };
    assert_eq!(card.id, "2026_16_NYG_DET");
    assert_eq!(
        card.line,
        "A Lions win or a tie counts toward the NFC North. \
         A Lions win counts toward the NFC No. 1 seed."
    );
    for scenario in &card.scenarios {
        let values = [
            &scenario.if_home_wins,
            &scenario.if_away_wins,
            &scenario.if_tied,
        ]
        .map(|ledger| ledger.as_ref().map(|ledger| ledger.value.as_str()));
        let tie_counts = card.line.contains(match scenario.goal.as_str() {
            "division" => "or a tie counts toward the NFC North.",
            _ => "or a tie counts toward the NFC No. 1 seed.",
        });
        assert_eq!(values[0], Some("Magic number 3"), "{}", scenario.goal);
        assert_eq!(values[1], Some("Magic number 4"), "{}", scenario.goal);
        assert_eq!(tie_counts, values[2] == values[0], "{}", scenario.goal);
        // Its own game moves the number against every rival, so every one left is there.
        let rivals = scenario.if_home_wins.as_ref().map(|l| l.rivals.len());
        assert!(rivals > Some(0), "{}: {rivals:?}", scenario.goal);
    }
    assert_eq!(card.scenarios.len(), 2);
}
