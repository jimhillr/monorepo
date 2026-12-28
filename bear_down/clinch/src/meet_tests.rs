//! The bracket against the NFL's, and the finishes against a real last
//! week played out in full.

use bear_down_core::Outcome;

use crate::meet::{
    Meeting, Round, Scenario, Table, Verdict, Why, Work, check, expected, meetings, tidied,
};
use crate::tests::{before, seasons, team};

fn rounds(seeds: usize, a: usize, b: usize) -> Vec<Round> {
    let found = meetings(seeds, a, b);
    found.iter().map(|meeting| meeting.round).collect()
}

#[test]
fn seven_seeds_meet_as_the_bracket_has_it() {
    for (a, b) in [(2, 7), (3, 6), (4, 5)] {
        assert_eq!(rounds(7, a, b), [Round::WildCard], "{a} and {b}");
        assert_eq!(meetings(7, a, b), meetings(7, b, a));
    }
    // The No. 1 seed plays the worst seed left, so the No. 7 seed only by
    // beating the No. 2 seed, and never the No. 2 or 3 seed that early.
    let last = Meeting {
        round: Round::Divisional,
        wins: vec![(7, 2)],
        enough: true,
    };
    assert_eq!(meetings(7, 1, 7), [last]);
    assert_eq!(rounds(7, 1, 2), [Round::Championship]);
    let third = Meeting {
        round: Round::Championship,
        wins: vec![(3, 6)],
        enough: true,
    };
    assert_eq!(meetings(7, 3, 1), [third]);
    // The No. 2 and 4 seeds meet early when the No. 6 seed wins, late when
    // it loses.
    let found = meetings(7, 2, 4);
    assert_eq!(found[0].round, Round::Divisional);
    assert_eq!(found[0].wins, [(2, 7), (6, 3), (4, 5)]);
    assert_eq!(found[1].round, Round::Championship);
    assert_eq!(found[1].wins, [(2, 7), (3, 6), (4, 5)]);
    assert!(found[0].enough && found[1].enough);
    // The No. 5 seed plays the No. 1 seed early only as the worst seed left;
    // one upset elsewhere moves it to the other game.
    let found = meetings(7, 1, 5);
    assert_eq!(found[0].wins, [(2, 7), (3, 6), (5, 4)]);
    assert!(found[0].enough);
    assert_eq!(found[1].wins, [(5, 4)]);
    assert!(!found[1].enough);
}

#[test]
fn any_two_seeds_can_meet_and_a_wild_card_pair_only_then() {
    for seeds in [6, 7] {
        for a in 1..=seeds {
            assert!(meetings(seeds, a, a).is_empty());
            for b in (1..=seeds).filter(|&b| b != a) {
                let found = rounds(seeds, a, b);
                assert!(!found.is_empty(), "{a} and {b} of {seeds}");
                assert!(found.is_sorted(), "{found:?}");
                if found.contains(&Round::WildCard) {
                    assert_eq!(found.len(), 1);
                }
            }
        }
    }
    assert_eq!(rounds(6, 3, 6), [Round::WildCard]);
    assert_eq!(rounds(6, 1, 2), [Round::Championship]);
    assert!(meetings(7, 1, 8).is_empty());
    assert!(meetings(8, 1, 2).is_empty());
}

/// The wild card round the 2024 season ended on.
const PLAYED: [(&str, &str, usize, usize); 6] = [
    ("BUF", "DEN", 2, 7),
    ("BAL", "PIT", 3, 6),
    ("HOU", "LAC", 4, 5),
    ("PHI", "GB", 2, 7),
    ("TB", "WAS", 3, 6),
    ("LA", "MIN", 4, 5),
];

#[test]
fn a_last_week_played_out_holds_the_wild_card_round_that_came() {
    let field = before(&seasons(), 2024, 18);
    let table = Table::search(&field, Work::BUILD);
    assert!(table.every_finish);
    assert_eq!(table.played, 1 << field.left.len());
    for (ours, theirs, a, b) in PLAYED {
        let answer = table.answer(&field, team(ours), team(theirs));
        assert_eq!(answer.rounds[0], (Round::WildCard, Verdict::Can), "{ours}");
        let seeds = |s: &Scenario| (s.ours, s.theirs) == (a, b);
        assert!(answer.scenarios.iter().any(seeds), "{ours} {theirs}");
        // Asked from the other side, the same seeds the other way around.
        let back = table.answer(&field, team(theirs), team(ours));
        let seeds = |s: &Scenario| (s.ours, s.theirs) == (b, a);
        assert!(back.scenarios.iter().any(seeds), "{theirs} {ours}");
        assert_eq!(back.rounds, answer.rounds);
    }
    // The Chiefs had the bye, and the Bears were long out.
    let chiefs = table.answer(&field, team("KC"), team("BUF"));
    assert_eq!(
        chiefs.rounds[0],
        (Round::WildCard, Verdict::Cannot(Why::EveryFinish))
    );
    assert!(chiefs.can() && chiefs.both_in);
    let bears = table.answer(&field, team("CHI"), team("DET"));
    assert!(bears.cannot() && bears.scenarios.is_empty());
    assert_eq!(bears.rounds[0].1, Verdict::Cannot(Why::Out(team("CHI"))));
    // Another conference: the Super Bowl alone, and no finish is needed
    // once both are in.
    let far = table.answer(&field, team("KC"), team("DET"));
    assert_eq!(far.rounds, [(Round::SuperBowl, Verdict::Can)]);
    assert!(far.scenarios.is_empty() && far.both_in);
    let open = table.answer(&field, team("DEN"), team("DET"));
    assert_eq!(open.rounds, [(Round::SuperBowl, Verdict::Can)]);
    assert_eq!(open.scenarios.len(), 1);
}

/// Looking at some finishes never says more than looking at all of them: a
/// round it shows is there, and a round it rules out, by a proof, is in no
/// finish.
#[test]
fn a_search_agrees_with_every_finish() {
    let field = before(&seasons(), 2024, 18);
    let all = Table::search(&field, Work::BUILD);
    let work = Work {
        every: 0,
        tries: 3_000,
        aimed: 20_000,
    };
    let some = Table::search(&field, work);
    assert!(!some.every_finish);
    let (mut shown, mut ruled_out, mut not_known) = (0, 0, 0);
    for ours in bear_down_core::Team::all() {
        for theirs in bear_down_core::Team::all().filter(|&theirs| theirs != ours) {
            let truth = all.answer(&field, ours, theirs);
            let found = some.answer(&field, ours, theirs);
            for scenario in &found.scenarios {
                assert!(check(&field, ours, theirs, scenario));
            }
            for (&(round, said), &(_, is)) in found.rounds.iter().zip(&truth.rounds) {
                match said {
                    Verdict::Can => {
                        assert_eq!(is, Verdict::Can, "{ours} {theirs} {round:?}");
                        shown += 1;
                    }
                    Verdict::Cannot(why) => {
                        assert_ne!(why, Why::EveryFinish);
                        assert!(
                            matches!(is, Verdict::Cannot(_)),
                            "{ours} {theirs} {round:?}"
                        );
                        ruled_out += 1;
                    }
                    Verdict::NotKnown => not_known += 1,
                }
            }
        }
    }
    assert!(shown > 100 && ruled_out > 1_000, "{shown} {ruled_out}");
    assert!(not_known < shown / 4, "{not_known} of {shown}");
}

#[test]
fn a_scenario_that_is_not_what_it_says_is_refused() {
    let field = before(&seasons(), 2024, 18);
    let table = Table::search(&field, Work::BUILD);
    let (bills, broncos) = (team("BUF"), team("DEN"));
    let answer = table.answer(&field, bills, broncos);
    let Some(scenario) = answer.scenarios.first() else {
        panic!("the Bills and the Broncos met");
    };
    assert!(check(&field, bills, broncos, scenario));
    // The seeds the other way around, another seed, another team.
    let mut wrong = scenario.clone();
    (wrong.ours, wrong.theirs) = (scenario.theirs, scenario.ours);
    assert!(!check(&field, bills, broncos, &wrong));
    let mut wrong = scenario.clone();
    wrong.theirs = 8;
    assert!(!check(&field, bills, broncos, &wrong));
    assert!(!check(&field, bills, team("CHI"), scenario));
    assert!(!check(&field, bills, bills, scenario));
    // Not a whole finish, and a finish with a tie game.
    let mut wrong = scenario.clone();
    wrong.finish.pop();
    assert!(!check(&field, bills, broncos, &wrong));
    let mut wrong = scenario.clone();
    wrong.finish[0] = Outcome::Tie;
    assert!(!check(&field, bills, broncos, &wrong));
}

/// A tidied finish still ends on its seeds, and each result left that isn't
/// the expected one is needed: the finish without it ends elsewhere.
#[test]
fn a_tidied_finish_keeps_only_the_upsets_it_needs() {
    let field = before(&seasons(), 2024, 17);
    let work = Work {
        every: 0,
        tries: 2_000,
        aimed: 0,
    };
    let table = Table::search(&field, work);
    let (bills, broncos) = (team("BUF"), team("DEN"));
    let answer = table.answer(&field, bills, broncos);
    assert!(!answer.scenarios.is_empty());
    for scenario in &answer.scenarios {
        assert!(check(&field, bills, broncos, scenario));
        assert_eq!(&tidied(&field, bills, broncos, scenario), scenario);
        for (index, game) in field.left.iter().enumerate() {
            let usual = expected(&field, index);
            if game.has(bills) || game.has(broncos) || Some(scenario.finish[index]) == usual {
                continue;
            }
            let mut without = scenario.clone();
            without.finish[index] = usual.unwrap_or(Outcome::Tie);
            assert!(!check(&field, bills, broncos, &without), "game {index}");
        }
    }
    // The better record so far is expected to win, the home team when level.
    for (index, game) in field.left.iter().enumerate() {
        let record = |team| field.standings.record(team);
        let better = record(game.away).cmp_pct(record(game.home)).is_gt();
        let winner = if better { game.away } else { game.home };
        assert_eq!(expected(&field, index), Some(game.win(winner)));
    }
    assert_eq!(expected(&field, field.left.len()), None);
}
