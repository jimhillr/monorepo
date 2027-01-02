//! A rival its own number keeps below the team is apart (decision 0026,
//! "A number keeps its rival apart"): the leaf that reads the tiebreakers
//! may leave that rival's games open, the finish it plays has the rival
//! below, and a number proven that way holds in every finish it is about.

use bear_down_core::{Outcome, Team};

use crate::certificate::{Leaf, Node};
use crate::check::{self, Refusal, covers};
use crate::claim::{Claim, Fact, Kind, claims};
use crate::field::{Allowed, Field, Goal, points};
use crate::numbers::search;
use crate::rules::{Bounds, Value, kept_under, value};
use crate::tests::{Dice, before, seasons, team};

/// A fact with numbers, whose it is, and its claims.
type Numbered = (Team, Goal, Fact, Vec<Claim>);

/// The Bills' and the Patriots' numbers for the top seeds three weeks
/// before the end of 2021, each with its claims and proofs.
fn numbered() -> (Field, Vec<Numbered>) {
    let field = before(&seasons(), 2021, 16);
    let mut all = Vec::new();
    for team in [team("BUF"), team("NE")] {
        for seed in 1..=3 {
            let goal = Goal::seeded(seed, field.wild_cards);
            for fact in search(&field, team, goal).facts {
                if !matches!(fact.kind, Kind::AllOf(_) | Kind::WinningOut(_)) {
                    continue;
                }
                let Some(claims) = claims(&field, team, goal, &fact.kind) else {
                    panic!("{team} {goal:?}: {:?} is no claim", fact.kind);
                };
                all.push((team, goal, fact, claims));
            }
        }
    }
    (field, all)
}

/// The Chiefs, 10-4, could end level with the Bills, 8-6, who beat them.
/// The search used to play out every other rival's games to say so, ran out
/// of time and left the Chiefs' number at 6.
#[test]
fn a_number_no_longer_waits_for_rivals_that_are_already_behind() {
    let field = before(&seasons(), 2021, 16);
    let goal = Goal::seeded(1, field.wild_cards);
    let needs = search(&field, team("BUF"), goal).needs;
    assert_eq!(needs.rivals.first(), Some(&(team("KC"), 5)));
}

/// One finish that keeps every cap of `claim`, or `None` when the dice
/// don't find one: a capped team loses four times in five, and a result
/// that breaks a cap gives way to one that doesn't.
fn covered(field: &Field, claim: &Claim, dice: &mut Dice) -> Option<Vec<Outcome>> {
    let caps = &claim.given.caps;
    let capped = |team: Team| caps[team.index()] != u32::MAX;
    let mut ends = field.points;
    let mut results = Vec::with_capacity(field.left.len());
    for (game, allowed) in field.left.iter().zip(&claim.given.allowed) {
        let (home, away) = (game.home.index(), game.away.index());
        let fits = |outcome: Outcome| {
            let (h, a) = points(outcome);
            allowed.allows(outcome) && ends[home] + h <= caps[home] && ends[away] + a <= caps[away]
        };
        let home_loses = capped(game.home) && dice.roll(5) > 0;
        let away_loses = capped(game.away) && dice.roll(5) > 0;
        let thrown = match (home_loses, away_loses) {
            (true, false) => Outcome::AwayWin,
            (false, true) => Outcome::HomeWin,
            _ => dice.result(),
        };
        let result = [thrown, Outcome::AwayWin, Outcome::HomeWin, Outcome::Tie]
            .into_iter()
            .find(|&outcome| fits(outcome))?;
        let (h, a) = points(result);
        ends[home] += h;
        ends[away] += a;
        results.push(result);
    }
    Some(results)
}

/// Every such number verifies, its proofs end on leaves that leave capped
/// rivals open, and it holds in finishes built to keep its caps.
#[test]
fn numbers_proven_with_rivals_left_open_hold_in_the_finishes_they_cover() {
    let (field, all) = numbered();
    let mut dice = Dice(0x51ed_270b_c0ff_ee01);
    let (mut open_leaves, mut held) = (0, 0);
    for (team, goal, fact, claims) in &all {
        assert!(check::fact(&field, *team, *goal, fact).is_ok());
        for (claim, tree) in claims.iter().zip(&fact.trees) {
            open_leaves += leaves_with_a_capped_rival_open(&field, claim, tree);
            for _ in 0..12 {
                let Some(results) = covered(&field, claim, &mut dice) else {
                    continue;
                };
                assert!(covers(&field, claim, &results));
                assert_eq!(
                    value(&field, *team, *goal, &results),
                    Some(Value::In),
                    "{team} {goal:?} {:?}: {results:?}",
                    fact.kind
                );
                held += 1;
            }
        }
    }
    assert!(
        open_leaves > 100,
        "only {open_leaves} leaves left a rival open"
    );
    assert!(held > 1_000, "only {held} finishes were covered");
}

/// How many leaves of `tree` read the tiebreakers while a team that could
/// still reach ours, but for its cap, has a game open.
fn leaves_with_a_capped_rival_open(field: &Field, claim: &Claim, tree: &Node) -> usize {
    fn walk(field: &Field, claim: &Claim, node: &Node, allowed: &mut [Allowed], count: &mut usize) {
        match node {
            Node::Own { game, result, then } => {
                let was = allowed[*game];
                allowed[*game] = Allowed::only(*result);
                walk(field, claim, then, allowed, count);
                allowed[*game] = was;
            }
            Node::Split { game, branches } => {
                let was = allowed[*game];
                for (outcome, branch) in crate::rules::OUTCOMES.into_iter().zip(branches) {
                    if let Some(branch) = branch {
                        allowed[*game] = Allowed::only(outcome);
                        walk(field, claim, branch, allowed, count);
                    }
                }
                allowed[*game] = was;
            }
            Node::Leaf(Leaf::Settled | Leaf::Margin) => {
                let Some(bounds) = Bounds::of(field, allowed) else {
                    return;
                };
                let mark = bounds.low[claim.team.index()];
                let pool = field.pool(claim.team, claim.goal);
                let open = pool.into_iter().any(|team| {
                    let (low, high) = (bounds.low[team.index()], bounds.high[team.index()]);
                    low <= mark && high >= mark && low < high
                });
                *count += usize::from(open);
            }
            Node::Leaf(_) => {}
        }
    }
    let mut allowed = claim.given.allowed.clone();
    let mut count = 0;
    walk(field, claim, tree, &mut allowed, &mut count);
    count
}

/// The leaf rests on the cap. Take a rival's cap away and the same proof is
/// refused, because that rival can now finish level with a game open.
#[test]
fn without_the_cap_the_same_proof_is_refused() {
    let (field, all) = numbered();
    let (mut still_open, mut tried) = (0, 0);
    for (_, _, fact, claims) in &all {
        for (claim, tree) in claims.iter().zip(&fact.trees) {
            if leaves_with_a_capped_rival_open(&field, claim, tree) == 0 {
                continue;
            }
            assert!(check::claim(&field, claim, tree).is_ok());
            let mut bare = claim.clone();
            bare.given.caps = [u32::MAX; 32];
            tried += 1;
            match check::claim(&field, &bare, tree) {
                Err(Refusal::StillOpen(_)) => still_open += 1,
                // An earlier leaf of the same proof can rest on a cap too.
                Err(Refusal::RecordsDontDecide | Refusal::InsideCap(_)) => {}
                other => panic!("{:?} without its caps: {other:?}", fact.kind),
            }
        }
    }
    assert!(tried > 20, "only {tried} proofs rest on a cap");
    assert!(still_open > 0, "no proof was refused for a rival left open");
}

/// The finish the leaf plays keeps the named teams below the mark, gives
/// every other game its first result, and is `None` when two such teams
/// play each other with no room for either.
#[test]
fn the_finish_played_keeps_capped_rivals_below() {
    let field = before(&seasons(), 2021, 16);
    let any = vec![Allowed::ANY; field.left.len()];
    let chiefs = team("KC");
    let mark = field.points[chiefs.index()] + 1;
    let Some(results) = kept_under(&field, &any, |team| team == chiefs, mark) else {
        panic!("the Chiefs can lose out");
    };
    for (game, &result) in field.left.iter().zip(&results) {
        if game.has(chiefs) {
            assert_eq!(result, game.win(game.opponent(chiefs)));
        } else {
            assert_eq!(result, Outcome::HomeWin);
        }
    }
    // With nobody to keep under it is the first result of every game.
    let plain = kept_under(&field, &any, |_| false, 0);
    assert_eq!(plain, Some(vec![Outcome::HomeWin; field.left.len()]));
    // Both teams of a game at one under the mark: one of them gets there.
    let game = &field.left[0];
    let (home, away) = (game.home, game.away);
    let mut level = field.clone();
    level.points[home.index()] = 9;
    level.points[away.index()] = 9;
    let both = |team: Team| team == home || team == away;
    assert_eq!(kept_under(&level, &any, both, 10), None);
    assert!(kept_under(&level, &any, both, 11).is_some());
}
