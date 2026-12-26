//! The checker against real seasons, early, mid and late, and against
//! certificates that were broken on purpose.

use bear_down_core::{Outcome, Schedule, Team};

use crate::certificate::{Leaf, Node};
use crate::check::{self, Refusal};
use crate::claim::{Claim, Fact, Given, Kind, claims};
use crate::field::{Field, Goal};
use crate::numbers::{Answer, State, search};
use crate::rules::{Value, value};
use crate::search::prove;
use crate::verify::verified;

/// Every 2002 to 2025 game; see `core/fixtures/README.md`.
const SEASONS: &str = include_str!("../../core/fixtures/seasons.csv");

fn team(abbr: &str) -> Team {
    match Team::from_abbr(abbr) {
        Some(team) => team,
        None => panic!("{abbr} is no team"),
    }
}

fn seasons() -> Schedule {
    match Schedule::parse(SEASONS) {
        Ok(schedule) => schedule,
        Err(error) => panic!("the fixture should parse: {error}"),
    }
}

/// `year` as it stood before `week` was played.
fn before(full: &Schedule, year: u16, week: u8) -> Field {
    let Ok(schedule) = full.as_of(year, week) else {
        panic!("{year} should go back to week {week}");
    };
    let Some(season) = schedule.season(year) else {
        panic!("no {year} season");
    };
    match Field::new(&season) {
        Ok(field) => field,
        Err(error) => panic!("{year} should be ranked by wins: {error}"),
    }
}

fn answers(field: &Field) -> Vec<(Team, Answer)> {
    Team::all()
        .flat_map(|team| Goal::ALL.map(|goal| (team, search(field, team, goal))))
        .collect()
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

/// Early, mid and late season: the checker accepts every certificate the
/// search writes, so checking changes no answer, and every fact it accepts
/// holds in random finishes played through the standings code.
#[test]
fn every_fact_verifies_and_holds_early_mid_and_late() {
    let full = seasons();
    let mut dice = Dice(88_172_645_463_325_252);
    let (mut facts, mut held) = (0, 0);
    for (year, week) in [
        (2021, 1),
        (2023, 2),
        (2019, 6),
        (2024, 9),
        (2020, 12),
        (2017, 15),
        (2023, 17),
        (2024, 18),
    ] {
        let field = before(&full, year, week);
        let answers = answers(&field);
        for (team, answer) in &answers {
            assert_eq!(
                verified(&field, *team, answer),
                answer.needs,
                "{year} week {week}, {team}: a certificate was refused"
            );
            facts += answer.facts.len();
        }
        for _ in 0..40 {
            let results: Vec<Outcome> = field.left.iter().map(|_| dice.result()).collect();
            for (team, answer) in &answers {
                let needs = &answer.needs;
                let found = value(&field, *team, needs.goal, &results);
                let context = || format!("{year} week {week}, {team}, {:?}", needs.goal);
                match needs.state {
                    State::Clinched => assert_eq!(found, Some(Value::In), "{}", context()),
                    State::Out => assert_eq!(found, Some(Value::Out), "{}", context()),
                    State::Open => continue,
                }
                held += 1;
            }
        }
    }
    assert!(facts > 300, "only {facts} facts were checked");
    assert!(held > 5_000, "only {held} facts were held against a finish");
}

/// Jim, 2026-12-26: "Week 1 would be a very interesting output since every
/// game in theory matters but everyone is 0-0". Before a game is played
/// nothing is clinched and nobody is out, and for every team and goal that
/// is proven by a finish each way, not by the search giving up.
#[test]
fn in_week_1_nothing_is_settled_and_a_finish_shows_it_each_way() {
    let full = seasons();
    for year in [2012, 2021, 2025] {
        let field = before(&full, year, 1);
        assert!(field.points.iter().all(|&now| now == 0), "everyone is 0-0");
        for (team, answer) in answers(&field) {
            let goal = answer.needs.goal;
            assert_eq!(answer.needs.state, State::Open, "{year} {team} {goal:?}");
            assert!(answer.facts.is_empty());
            let (Some(not_in), Some(not_out)) =
                (&answer.witnesses.not_in, &answer.witnesses.not_out)
            else {
                panic!("{year} {team} {goal:?} has no finish each way");
            };
            assert_eq!(check::finish(&field, team, goal, not_in, Value::In), Ok(()));
            assert_eq!(
                check::finish(&field, team, goal, not_out, Value::Out),
                Ok(())
            );
            // The same finish can't show the other thing.
            assert_eq!(
                check::finish(&field, team, goal, not_out, Value::In),
                Err(Refusal::FinishProvesNothing)
            );
            assert_eq!(
                check::finish(&field, team, goal, &not_in[1..], Value::In),
                Err(Refusal::NotAFinish)
            );
        }
    }
}

/// Every certificate of one late week, with the claim it proves.
fn late_certificates() -> (Field, Vec<(Claim, Node)>) {
    let field = before(&seasons(), 2017, 15);
    let mut proven = Vec::new();
    for (team, answer) in answers(&field) {
        for fact in &answer.facts {
            let Some(claims) = claims(&field, team, answer.needs.goal, &fact.kind) else {
                panic!("{team}: {:?} is not a claim", fact.kind);
            };
            proven.extend(claims.into_iter().zip(fact.trees.iter().cloned()));
        }
    }
    (field, proven)
}

/// The way down to every split in `node`: at each step the branch taken
/// (0 under an own-game step).
fn splits(node: &Node, path: &mut Vec<usize>, all: &mut Vec<Vec<usize>>) {
    match node {
        Node::Own { then, .. } => {
            path.push(0);
            splits(then, path, all);
            path.pop();
        }
        Node::Split { branches, .. } => {
            all.push(path.clone());
            for (place, branch) in branches.iter().enumerate() {
                if let Some(branch) = branch {
                    path.push(place);
                    splits(branch, path, all);
                    path.pop();
                }
            }
        }
        Node::Leaf(_) => {}
    }
}

/// The node at the end of `path`.
fn at<'a>(node: &'a mut Node, path: &[usize]) -> &'a mut Node {
    let Some((&place, rest)) = path.split_first() else {
        return node;
    };
    match node {
        Node::Own { then, .. } => at(then, rest),
        Node::Split { branches, .. } => match &mut branches[place] {
            Some(branch) => at(branch, rest),
            None => panic!("the path leaves the tree"),
        },
        Node::Leaf(_) => panic!("the path goes past a leaf"),
    }
}

/// Up to 25 of `tree`'s splits, spread over it.
fn some_splits(tree: &Node) -> Vec<Vec<usize>> {
    let mut all = Vec::new();
    splits(tree, &mut Vec::new(), &mut all);
    let step = all.len().div_ceil(25).max(1);
    all.into_iter().step_by(step).collect()
}

/// Theorem B rests on this: a tree that leaves a result out proves nothing.
/// Branches of the splits of every real certificate are removed in turn,
/// and each time the checker says which one is missing.
#[test]
fn a_certificate_with_any_branch_removed_is_refused() {
    let (field, proven) = late_certificates();
    let mut refused = 0;
    for (claim, tree) in proven {
        assert!(check::claim(&field, &claim, &tree).is_ok());
        let mut tree = tree;
        for path in some_splits(&tree) {
            for place in 0..3 {
                let Node::Split { branches, .. } = at(&mut tree, &path) else {
                    panic!("the path ends at a split");
                };
                let Some(kept) = branches[place].take() else {
                    continue;
                };
                let checked = check::claim(&field, &claim, &tree);
                assert!(
                    matches!(checked, Err(Refusal::MissingBranch { .. })),
                    "{checked:?}"
                );
                if let Node::Split { branches, .. } = at(&mut tree, &path) {
                    branches[place] = Some(kept);
                }
                refused += 1;
            }
        }
    }
    assert!(refused > 1_000, "only {refused} broken trees were tried");
}

/// The search splits only where records don't decide, so a split replaced
/// by "records decide it" is a lie every time, and so is a real proof with
/// the opposite claim.
#[test]
fn a_certificate_that_stops_early_or_claims_the_opposite_is_refused() {
    let (field, proven) = late_certificates();
    let mut refused = 0;
    for (claim, tree) in proven {
        let mut tree = tree;
        for path in some_splits(&tree) {
            let kept = std::mem::replace(at(&mut tree, &path), Node::Leaf(Leaf::Records));
            assert_eq!(
                check::claim(&field, &claim, &tree),
                Err(Refusal::RecordsDontDecide)
            );
            *at(&mut tree, &path) = kept;
            refused += 1;
        }
        if claim.given == Given::nothing(&field) {
            let mut opposite = claim.clone();
            opposite.value = match claim.value {
                Value::In => Value::Out,
                _ => Value::In,
            };
            assert!(check::claim(&field, &opposite, &tree).is_err());
            refused += 1;
        }
    }
    assert!(refused > 500, "only {refused} broken trees were tried");
}

/// Lemma 5 sets the team's own game to its worst result for a clinch. A
/// step to any other result, or in a game the team doesn't play, is
/// refused.
#[test]
fn an_own_game_step_must_be_the_teams_own_worst_result() {
    let full = seasons();
    // Before the last week of 2024 the Lions and Vikings were both 14-2 and
    // played each other, already in the playoffs.
    let field = before(&full, 2024, 18);
    let lions = team("DET");
    let claim = Claim {
        team: lions,
        goal: Goal::Playoffs,
        value: Value::In,
        given: Given::nothing(&field),
    };
    let Ok(proof) = prove(&field, &claim) else {
        panic!("the Lions had clinched");
    };
    let Node::Own { game, result, then } = &proof.tree else {
        panic!(
            "the proof starts with the Lions' own game: {:?}",
            proof.tree
        );
    };
    assert!(field.left[*game].has(lions));
    assert_eq!(
        *result,
        field.left[*game].win(field.left[*game].opponent(lions))
    );
    assert!(check::claim(&field, &claim, &proof.tree).is_ok());

    let win = Node::Own {
        game: *game,
        result: field.left[*game].win(lions),
        then: then.clone(),
    };
    assert_eq!(
        check::claim(&field, &claim, &win),
        Err(Refusal::NotOwnResult(*game))
    );
    let Some(other) = (0..field.left.len()).find(|&index| !field.left[index].has(lions)) else {
        panic!("other teams play too");
    };
    let not_theirs = Node::Own {
        game: other,
        result: Outcome::HomeWin,
        then: then.clone(),
    };
    assert_eq!(
        check::claim(&field, &claim, &not_theirs),
        Err(Refusal::NotOwnResult(other))
    );
}

/// A fact needs a proof for each claim it stands for, and a claim about
/// one team proves nothing about another.
#[test]
fn a_fact_needs_every_one_of_its_proofs_for_its_own_team() {
    let field = before(&seasons(), 2023, 17);
    let mut tried = 0;
    for (team, answer) in answers(&field) {
        let goal = answer.needs.goal;
        for fact in &answer.facts {
            assert!(check::fact(&field, team, goal, fact).is_ok());
            let mut short = fact.clone();
            short.trees.pop();
            assert!(matches!(
                check::fact(&field, team, goal, &short),
                Err(Refusal::WrongCount { .. })
            ));
            tried += 1;
        }
    }
    assert!(tried > 50, "only {tried} facts were tried");

    // The 49ers had the NFC West; the Cardinals, 3-12, did not.
    let (niners, cardinals) = (team("SF"), team("ARI"));
    let clinched = search(&field, niners, Goal::Division);
    assert_eq!(clinched.needs.state, State::Clinched);
    let stolen = Answer {
        needs: clinched.needs.clone(),
        facts: clinched.facts.clone(),
        witnesses: clinched.witnesses.clone(),
    };
    let published = verified(&field, cardinals, &stolen);
    assert_eq!(published.state, State::Open, "the fact is dropped");

    // Numbers are only claims once a team's own games are few enough to list.
    let early = before(&seasons(), 2023, 2);
    let made_up = Fact {
        kind: Kind::Wins(1),
        trees: vec![Node::Leaf(Leaf::Records)],
    };
    assert_eq!(
        check::fact(&early, niners, Goal::Division, &made_up),
        Err(Refusal::NotAClaim)
    );
}
