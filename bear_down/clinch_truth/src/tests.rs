//! The short versions, on every pull request. The long ones are the
//! `clinch-truth` command ([`crate::run`]).

use std::error::Error;

use bear_down_clinch::field::DIVISION_SEEDS;
use bear_down_clinch::week::Result as GameResult;
use bear_down_clinch::{Goal, Needs, State, needs};
use bear_down_core::{Outcome, Team};

use crate::finish::Finish;
use crate::places::{OUT, TOSSES, exactly, or_better, places};
use crate::promise::{Promise, Published, When};
use crate::run::{EVERY, EVERY_WITHOUT_TIES, SHORT_WITHOUT_TIES, last_week_of, random, run};
use crate::seasons::{
    before, field, last_week, one_game_each, real, snapshot_2026, two_games_each, years,
};
use crate::{drawn, every, forward, lemmas, numbers};

type Tested = Result<(), Box<dyn Error>>;

fn team(abbr: &str) -> Team {
    match Team::from_abbr(abbr) {
        Some(team) => team,
        None => panic!("{abbr} is no team"),
    }
}

/// The last week of every season since 2002, each of the 65,536 ways it can
/// go without a tie: nothing published about any team is ever wrong.
#[test]
fn every_finish_of_every_last_week_keeps_what_is_published() -> Tested {
    let full = real()?;
    let (mut promises, mut tight) = (0, 0);
    for year in years() {
        let report = last_week_of(&full, year, EVERY_WITHOUT_TIES)?;
        assert_eq!(report.breaks, 0, "{report}");
        assert_eq!(report.finishes, 65_536, "{report}");
        promises += report.promises;
        tight += report.tight;
    }
    assert!(promises > 9_000, "only {promises} promises were checked");
    assert!(tight > 4_000, "only {tight} were shown to be tight");
    Ok(())
}

/// With ties too, all 43,046,721 finishes. A minute or so for a season
/// on four cores, so by hand: `cargo test --release -- --ignored`.
#[test]
#[ignore = "a minute a season; the clinch-truth command runs every season"]
fn every_finish_of_2002_with_ties_keeps_what_is_published() -> Tested {
    let report = last_week_of(&real()?, 2002, EVERY)?;
    assert_eq!(report.finishes, 43_046_721, "{report}");
    assert_eq!(report.breaks, 0, "{report}");
    assert!(report.missed.is_empty(), "{report}");
    Ok(())
}

/// Everyone at 0-0 with one or two games to play, and every way they can
/// go. The command plays all five of the seasons, this one of each length.
#[test]
fn every_finish_of_a_made_up_short_season_keeps_what_is_published() {
    let (mut promises, mut tight) = (0, 0);
    for (name, field) in [
        one_game_each().swap_remove(0),
        two_games_each().swap_remove(1),
    ] {
        assert!(field.points.iter().all(|&now| now == 0));
        let published = Published::of(&field);
        let report = every::check(name, &field, &published, SHORT_WITHOUT_TIES);
        assert_eq!(report.breaks, 0, "{report}");
        promises += report.promises;
        tight += report.tight;
    }
    assert!(promises > 300, "only {promises} promises were checked");
    assert!(tight > 2_000, "only {tight} were shown to be tight");
}

/// Four weeks spread over a season, with too many finishes to list.
#[test]
fn random_finishes_keep_what_is_published() -> Tested {
    let full = real()?;
    let mut promises = 0;
    for (year, week) in [(2021, 3), (2009, 8), (2016, 14), (2020, 16)] {
        let report = random(&full, year, week, 500)?;
        assert_eq!(report.breaks, 0, "{report}");
        promises += report.promises;
    }
    assert!(promises > 300, "only {promises} promises were checked");
    Ok(())
}

/// Two weeks out a random finish seldom reaches a set of magic numbers, so
/// these are built to: each one is a finish some set of numbers is about.
#[test]
fn finishes_aimed_at_the_numbers_keep_what_is_published() -> Tested {
    let field = before(&real()?, 2018, 16)?;
    let published = Published::of(&field);
    let report = drawn::aimed("2018 week 16, aimed", &field, &published, 6, 201_816);
    assert_eq!(report.breaks, 0, "{report}");
    assert!(report.finishes > 100, "{report}");
    Ok(())
}

/// What was certain in one week is still certain in every later one, and
/// true of how the season really ended.
#[test]
fn real_seasons_played_forward_keep_what_was_published() -> Tested {
    let full = real()?;
    for year in [2010, 2021] {
        let weeks: Vec<u8> = (last_week(year) - 3..=last_week(year)).collect();
        let report = forward::check(&full, year, &weeks)?;
        assert_eq!(report.breaks, 0, "{report}");
        assert!(report.promises > 1_000, "{report}");
    }
    Ok(())
}

/// Lemmas 1 to 6 and Theorem A on every finish of last weeks from each
/// decade: with one game changed, and read off a sample of the finishes.
#[test]
fn the_lemmas_hold_in_every_finish_of_a_last_week() -> Tested {
    let full = real()?;
    for year in [2004, 2013, 2024] {
        let field = before(&full, year, last_week(year))?;
        let tested = lemmas::check(&field, EVERY_WITHOUT_TIES, 256);
        assert!(tested.failures.is_empty(), "{year}: {tested}");
        // Each of 16 games, both its teams, in half of the finishes.
        assert_eq!(tested.own, 16 * 2 * 32_768, "{year}: {tested}");
        let counts = [
            tested.records,
            tested.local,
            tested.margins,
            tested.judged,
            tested.reach,
            tested.nothing,
        ];
        assert!(counts.iter().all(|&count| count > 100), "{year}: {tested}");
    }
    Ok(())
}

/// The games of the NFC West's teams in the 2026 schedule, in its order.
/// Every other game is a home win.
const RAMS_WIN_THE_WEST: &str = "\
SEA>NE LA=SF LAC>ARI SF>MIA SEA>ARI LA>NYG SF=ARI LA>DEN SEA>WAS NYG>ARI \
SF>DEN SEA>LAC LA>PHI DET>ARI SF>SEA LA>BUF SEA>DEN ARI>LA SF>WAS DEN>ARI \
KC>SEA LA>LV SF>ATL DAL>ARI LA>LAC CHI>SEA SEA>ARI WAS>LA SF>LV ARI=LA \
LV>SEA SF>DAL KC>ARI MIN>SF GB>LA SEA>SF WAS>ARI KC>LA PHI>ARI NYG>SF \
DAL>SEA LA>SF SEA=NYG LAC>SF PHI=SEA DAL>LA NYJ>ARI LA>SEA NO>ARI KC=SF \
TB=LA LV>ARI SF>PHI CAR=SEA SEA>LA ARI>SF";

/// "A rival's loss never hurts" is false (decision 0026, point 3). The
/// Rams, Seahawks and 49ers all finish 8-6-3 and the Rams win the division
/// on head-to-head. Turn the 49ers' win over the Falcons into a loss and
/// the Rams and Seahawks are compared alone, on division record: the Rams
/// lose the division because a rival lost.
#[test]
fn a_rivals_loss_can_cost_the_rams_the_division() -> Tested {
    let field = before(&snapshot_2026()?, 2026, 1)?;
    let [rams, seahawks, niners, falcons] = ["LA", "SEA", "SF", "ATL"].map(team);
    let mut results = vec![Outcome::HomeWin; field.left.len()];
    let mut words = RAMS_WIN_THE_WEST.split_whitespace();
    for (game, result) in field.left.iter().zip(&mut results) {
        if ![game.home, game.away]
            .iter()
            .any(|t| t.division() == rams.division())
        {
            continue;
        }
        let word = words.next().ok_or("a game has no result")?;
        let (first, second) = word.split_once(['>', '=']).ok_or("not a result")?;
        let (first, second) = (team(first), team(second));
        assert!(
            game.has(first) && game.has(second),
            "{word} is out of order"
        );
        *result = if word.contains('=') {
            Outcome::Tie
        } else {
            game.win(first)
        };
    }
    assert_eq!(words.next(), None);

    let winner = or_better(DIVISION_SEEDS);
    let finish = Finish::of(&field, &results);
    for team in [rams, seahawks, niners] {
        assert_eq!(finish.standings.record(team).to_string(), "8-6-3");
    }
    let ends = places(&finish.standings, field.wild_cards, TOSSES);
    assert_eq!(ends[rams.index()] & !winner, 0, "the Rams win the West");

    let game = field
        .left
        .iter()
        .position(|g| g.has(niners) && g.has(falcons));
    let game = game.ok_or("the 49ers play the Falcons")?;
    results[game] = field.left[game].win(falcons);
    let finish = Finish::of(&field, &results);
    assert_eq!(finish.standings.record(niners).to_string(), "7-7-3");
    let ends = places(&finish.standings, field.wild_cards, TOSSES);
    assert_eq!(ends[rams.index()] & winner, 0, "the Rams don't");
    assert_eq!(ends[seahawks.index()] & !winner, 0, "the Seahawks do");
    Ok(())
}

/// The check can tell: everything published made one step stronger is
/// caught, with the finish that shows it ready to be made a test.
#[test]
fn a_wrong_answer_is_caught_with_its_finish() -> Tested {
    let field = before(&real()?, 2024, 18)?;
    let right = Published::of(&field);
    let shown = every::check("right", &field, &right, EVERY_WITHOUT_TIES).tight;
    let wrong = Published {
        promises: right
            .too_strong
            .iter()
            .map(|one| one.promise.clone())
            .collect(),
        too_strong: Vec::new(),
    };
    let report = every::check("wrong", &field, &wrong, EVERY_WITHOUT_TIES);
    assert!(shown > 100, "only {shown}");
    assert!(report.breaks > shown as u64);

    // The Lions and Vikings, both 14-2, played for the No. 1 seed. "The
    // Lions have clinched it" is wrong by the Vikings' win.
    let mut claimed = Needs::open(Goal::TOP_SEED);
    claimed.state = State::Clinched;
    let mut published = Published::default();
    published.goal(&field, team("DET"), &claimed);
    let report = every::check("made up", &field, &published, EVERY_WITHOUT_TIES);
    assert_eq!(report.breaks, 32_768);
    assert!(report.broken[0].contains("MIN>DET"), "{report}");
    assert!(
        report
            .to_string()
            .contains("BROKEN: \"DET seed_1: clinched\"")
    );
    Ok(())
}

/// The numbers mean what the page says: a win and a rival's loss count one
/// each, their own game counts twice, a tie is half of each.
#[test]
fn a_magic_number_counts_wins_and_losses() -> Tested {
    let field = before(&real()?, 2024, 18)?;
    let (lions, vikings) = (team("DET"), team("MIN"));
    let game = field
        .left
        .iter()
        .position(|g| g.has(lions) && g.has(vikings));
    let game = game.ok_or("they play each other")?;
    let after = |result: Outcome| {
        let mut results = vec![Outcome::HomeWin; field.left.len()];
        results[game] = result;
        Finish::of(&field, &results)
    };
    let number = |n: u32| When {
        together: vec![(vikings, 2 * n)],
        ..When::default()
    };
    let win = after(field.left[game].win(lions));
    assert!(number(2).holds(&field, lions, &win));
    assert!(!number(3).holds(&field, lions, &win));
    let tie = after(Outcome::Tie);
    assert!(number(1).holds(&field, lions, &tie));
    assert!(!number(2).holds(&field, lions, &tie));
    let loss = after(field.left[game].win(vikings));
    assert!(!number(1).holds(&field, lions, &loss));
    // A loss to the team itself is not the help it needs from others.
    let help = When {
        drops: vec![(vikings, 2)],
        ..When::default()
    };
    assert!(!help.holds(&field, lions, &win));
    Ok(())
}

/// On the 2026 snapshot the Bears' numbers against each rival are what the
/// finishes are held to.
#[test]
fn the_bears_numbers_are_promises() -> Tested {
    let field = field(&snapshot_2026()?, 2026)?;
    let bears = needs(&field, Team::BEARS, Goal::Division);
    let mut published = Published::default();
    published.goal(&field, Team::BEARS, &bears);
    assert!(!bears.rivals.is_empty());
    let together: Vec<(Team, u32)> = bears.rivals.iter().map(|&(t, n)| (t, 2 * n)).collect();
    let promised = |promise: &Promise| promise.when.together == together;
    assert!(published.promises.iter().any(promised));
    // One lower for each rival, and the goal called open both ways.
    assert!(published.too_strong.len() >= bears.rivals.len() + 2);
    Ok(())
}

/// A place is a set when a coin decides it.
#[test]
fn a_coin_toss_leaves_both_places_open() {
    let Some((_, field)) = one_game_each().into_iter().next() else {
        panic!("there are short seasons");
    };
    // Nobody has played, so every place is a coin toss.
    let ends = places(&field.standings, field.wild_cards, TOSSES);
    assert!(ends.iter().any(|&ends| ends.count_ones() > 1));
    // Two wins, no ties, no doubt: the only team with a win is first.
    let mut standings = field.standings.clone();
    standings.add_result(team("CHI"), team("GB"), Outcome::HomeWin);
    let ends = places(&standings, field.wild_cards, TOSSES);
    assert_eq!(ends[Team::BEARS.index()], exactly(1));
    assert_eq!(crate::places::words(exactly(2) | OUT), "seed 2 or out");
}

/// A list of results that clinches is held to its results only.
#[test]
fn a_way_to_clinch_is_a_promise_about_its_games() -> Tested {
    let field = before(&real()?, 2024, 18)?;
    let mut published = Published::default();
    published.add_scenarios(&field, &[Goal::TOP_SEED]);
    let lions: Vec<&Promise> = published
        .promises
        .iter()
        .filter(|promise| promise.team == team("DET"))
        .collect();
    // Beat or tie the Vikings.
    assert_eq!(lions.len(), 1, "{lions:?}");
    assert!(lions[0].words.contains("DET win or tie clinches"));
    let game = GameResult {
        game: lions[0].when.games[0].0,
        winner: team("DET"),
        or_tie: true,
    };
    assert!(field.left[game.game].has(team("MIN")));
    Ok(())
}

/// The command: what it runs, and what it says to a name it doesn't know.
#[test]
fn the_command_runs_a_check_by_name() -> Tested {
    let args = |words: &[&str]| words.iter().map(ToString::to_string).collect::<Vec<_>>();
    let mut lines = Vec::new();
    assert!(run(&args(&["forward", "2005"]), &mut |line| lines.push(line))?);
    assert!(lines[0].starts_with("2005 played forward"), "{lines:?}");
    for wrong in [args(&[]), args(&["guess"]), args(&["drawn", "soon"])] {
        assert!(run(&wrong, &mut |_| {}).is_err());
    }
    Ok(())
}

/// The `numbers` check: before a last week each number is settled, with no
/// finish refused.
#[test]
fn the_numbers_check_counts_why_each_isnt_lower() -> Tested {
    let count = numbers::count(&real()?, 2014, 17)?;
    assert_eq!((count.unknown, count.refused), (0, 0), "{count}");
    assert!(count.tight > 50 && count.say_the_same > 0, "{count}");
    Ok(())
}
