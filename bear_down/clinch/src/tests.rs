//! The checker against real seasons, early, mid and late, and against
//! certificates that were broken on purpose.

use bear_down_core::{Outcome, Schedule, Score, Step, Team};

use crate::certificate::{Leaf, Node};
use crate::check::{self, Refusal};
use crate::claim::{Claim, Fact, Given, Kind, Says, claims};
use crate::field::{Field, Goal};
use crate::numbers::{Answer, State, search, seed_search};
use crate::rules::{Value, may_end_on, played, value};
use crate::search::prove;
use crate::verify::verified;
use crate::ways::{Reason, Ways, enough_alone, every_way, one_win_takes_off};
use crate::week;

/// Every 2002 to 2025 game; see `core/fixtures/README.md`.
const SEASONS: &str = include_str!("../../core/fixtures/seasons.csv");

pub(crate) fn team(abbr: &str) -> Team {
    match Team::from_abbr(abbr) {
        Some(team) => team,
        None => panic!("{abbr} is no team"),
    }
}

pub(crate) fn seasons() -> Schedule {
    match Schedule::parse(SEASONS) {
        Ok(schedule) => schedule,
        Err(error) => panic!("the fixture should parse: {error}"),
    }
}

/// `year` as it stood before `week` was played.
pub(crate) fn before(full: &Schedule, year: u16, week: u8) -> Field {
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

/// The goals the pages ask about: the playoffs and each division winner's
/// seed.
pub(crate) fn goals(field: &Field) -> [Goal; 5] {
    [5, 4, 3, 2, 1].map(|seed| match seed {
        5 => Goal::Playoffs,
        seed => Goal::seeded(seed, field.wild_cards),
    })
}

pub(crate) fn answers(field: &Field) -> Vec<(Team, Answer)> {
    Team::all()
        .flat_map(|team| goals(field).map(|goal| (team, search(field, team, goal))))
        .collect()
}

/// A small xorshift, so every run checks the same finishes.
pub(crate) struct Dice(pub(crate) u64);

impl Dice {
    pub(crate) fn roll(&mut self, sides: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % sides
    }

    /// One game's result: a tie now and then, else either side.
    pub(crate) fn result(&mut self) -> Outcome {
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
pub(crate) fn at<'a>(node: &'a mut Node, path: &[usize]) -> &'a mut Node {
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
pub(crate) fn some_splits(tree: &Node) -> Vec<Vec<usize>> {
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
            opposite.says = match claim.says {
                Says::In => Says::Out,
                _ => Says::In,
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
        says: Says::In,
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
        asked: clinched.asked.clone(),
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

/// Which seed a division winner ends on. A seed is ruled out only with a
/// certificate the checker accepts, the team never ends on such a seed in
/// random finishes, and a seed that stays has a finish to show for it. A
/// certificate short of a proof, or of a branch, is refused, and so is one
/// that sets the team's own game without a branch: another win can take
/// the team past the seed.
#[test]
fn a_seed_is_ruled_out_only_by_a_certificate_that_holds() {
    let full = seasons();
    let mut dice = Dice(2_685_821_657_736_338_717);
    let (mut never, mut shown, mut held, mut broken) = (0, 0, 0, 0);
    for (year, week) in [(2017, 15), (2020, 16), (2023, 17), (2024, 18)] {
        let field = before(&full, year, week);
        let all: Vec<_> = Team::all()
            .map(|team| (team, seed_search(&field, team)))
            .collect();
        for (team, seeds) in &all {
            for answer in seeds {
                let goal = Goal::seeded(answer.seed, field.wild_cards);
                let context = || format!("{year} week {week}, {team}, seed {}", answer.seed);
                match (&answer.never, &answer.witness) {
                    (Some(fact), _) => {
                        let checked = check::fact(&field, *team, goal, fact);
                        assert!(checked.is_ok(), "{}: {checked:?}", context());
                        never += 1;
                        let mut short = fact.clone();
                        short.trees.pop();
                        assert!(check::fact(&field, *team, goal, &short).is_err());
                        let Some(claims) = claims(&field, *team, goal, &fact.kind) else {
                            panic!("{} is no claim", context());
                        };
                        for (claim, tree) in claims.iter().zip(&fact.trees).take(3) {
                            let mut tree = tree.clone();
                            for path in some_splits(&tree).into_iter().take(3) {
                                let Node::Split { branches, .. } = at(&mut tree, &path) else {
                                    panic!("the path ends on a split");
                                };
                                let place = branches.iter().position(Option::is_some);
                                let kept = place.and_then(|place| branches[place].take());
                                assert!(matches!(
                                    check::claim(&field, claim, &tree),
                                    Err(Refusal::MissingBranch { .. })
                                ));
                                if let (Some(place), Node::Split { branches, .. }) =
                                    (place, at(&mut tree, &path))
                                {
                                    branches[place] = kept;
                                }
                                broken += 1;
                            }
                            let own = field.left.iter().position(|game| game.has(*team));
                            if let Some(game) = own {
                                let stepped = Node::Own {
                                    game,
                                    result: field.left[game].win(*team),
                                    then: Box::new(tree),
                                };
                                assert_eq!(
                                    check::claim(&field, claim, &stepped),
                                    Err(Refusal::NotOwnResult(game))
                                );
                                broken += 1;
                            }
                        }
                    }
                    (None, Some(results)) => {
                        assert_eq!(
                            check::seed_finish(&field, *team, goal, results),
                            Ok(()),
                            "{}",
                            context()
                        );
                        shown += 1;
                    }
                    (None, None) => {}
                }
            }
        }
        for _ in 0..40 {
            let results: Vec<Outcome> = field.left.iter().map(|_| dice.result()).collect();
            for (team, seeds) in &all {
                for answer in seeds.iter().filter(|answer| answer.never.is_some()) {
                    let goal = Goal::seeded(answer.seed, field.wild_cards);
                    let reached = value(&field, *team, goal, &results) == Some(Value::In);
                    let past = Says::better(goal, field.wild_cards).is_some_and(|better| {
                        value(&field, *team, better, &results) != Some(Value::Out)
                    });
                    assert!(
                        !reached || past,
                        "{year} week {week}: {team} ended on seed {}",
                        answer.seed
                    );
                    held += 1;
                }
            }
        }
    }
    assert!(never > 200, "only {never} seeds were ruled out");
    assert!(shown > 20, "only {shown} seeds had a finish to show");
    assert!(held > 5_000, "only {held} were held against a finish");
    assert!(broken > 100, "only {broken} broken certificates were tried");
}

/// The rule that counts the seeds ahead of a team in one go never rules
/// out the seed a team really ends on: in whole seasons played out at
/// random, with the teams ahead and level read off the final records.
#[test]
fn the_seed_a_team_ends_on_is_never_ruled_out_on_records() {
    let full = seasons();
    let mut dice = Dice(1_442_695_040_888_963_407);
    let mut held = 0;
    for (year, week) in [(2021, 1), (2019, 6), (2020, 12), (2023, 17)] {
        let field = before(&full, year, week);
        for _ in 0..60 {
            let results: Vec<Outcome> = field.left.iter().map(|_| dice.result()).collect();
            let standings = played(&field, |index| results[index]);
            for team in Team::all() {
                let order = |other: Team| standings.record(other).cmp_pct(standings.record(team));
                for seed in 1..=4 + field.wild_cards {
                    let goal = Goal::seeded(seed, field.wild_cards);
                    let on = value(&field, team, goal, &results) == Some(Value::In)
                        && Says::better(goal, field.wild_cards).is_none_or(|better| {
                            value(&field, team, better, &results) == Some(Value::Out)
                        });
                    if !on {
                        continue;
                    }
                    assert!(
                        may_end_on(
                            team,
                            seed,
                            |other| order(other) == std::cmp::Ordering::Greater,
                            |other| order(other) != std::cmp::Ordering::Less,
                        ),
                        "{year} week {week}: {team} ended on seed {seed}"
                    );
                    held += 1;
                }
            }
        }
    }
    assert!(held > 2_000, "only {held} seeds were held against the rule");
}

/// The 2026 season through week 15, with the Bears 11-3.
const WEEK_15: &str = include_str!("../../core/fixtures/season-2026-week-15.csv");

/// December 26, 2026: the Bears have beaten the Packers and the Vikings have
/// lost to the Commanders.
fn bears_after_the_vikings_lost() -> Field {
    let mut games = match Schedule::parse(WEEK_15) {
        Ok(schedule) => schedule.games().to_vec(),
        Err(error) => panic!("the fixture should parse: {error}"),
    };
    for (id, away, home) in [
        ("2026_16_GB_CHI", 19, 21),
        ("2026_16_HOU_PHI", 17, 13),
        ("2026_16_BUF_DEN", 24, 20),
        ("2026_16_LA_SEA", 13, 20),
        ("2026_16_CIN_IND", 41, 23),
        ("2026_16_WAS_MIN", 24, 17),
    ] {
        let Some(game) = games.iter_mut().find(|game| game.id == id) else {
            panic!("{id} is not in the fixture");
        };
        game.score = Some(Score { away, home });
    }
    let schedule = Schedule::from_games(games);
    let Some(season) = schedule.season(2026) else {
        panic!("no 2026 season");
    };
    match Field::new(&season) {
        Ok(field) => field,
        Err(error) => panic!("2026 should be ranked by wins: {error}"),
    }
}

/// "CHI>DET" for the Bears beating the Lions.
fn named(field: &Field, results: &[week::Result]) -> Vec<String> {
    let name = |result: &week::Result| {
        let game = &field.left[result.game];
        let loser = game.opponent(result.winner);
        format!("{}>{}", result.winner.abbr(), loser.abbr())
    };
    results.iter().map(name).collect()
}

fn all_ways(field: &Field, abbr: &str, goal: Goal) -> Ways {
    match every_way(field, team(abbr), goal) {
        Some(ways) => ways,
        None => panic!("{abbr} {goal:?} should have a list"),
    }
}

/// Jim, 2026-12-27: "two losses from certain teams can also do it, so we
/// really should express the full possibility set."
#[test]
fn the_bears_have_every_way_to_the_north_and_the_top_seed() {
    let field = bears_after_the_vikings_lost();
    let sure = |goal| -> Vec<Vec<String>> {
        let ways = all_ways(&field, "CHI", goal).sure;
        ways.iter().map(|w| named(&field, &w.results)).collect()
    };
    let north = vec![
        vec!["CHI>DET".to_string()],
        ["NYG>DET", "CHI>MIN", "GB>DET"].map(String::from).to_vec(),
    ];
    assert_eq!(sure(Goal::Division), north);
    assert_eq!(sure(Goal::seeded(2, 3)), north, "nobody else can be second");
    assert_eq!(
        sure(Goal::seeded(5, 3)),
        [["CHI>DET"], ["CHI>MIN"], ["NYJ>MIN"]]
    );

    let top = all_ways(&field, "CHI", Goal::TOP_SEED);
    let reasons: Vec<(String, Reason)> = top
        .sure
        .iter()
        .map(|way| (named(&field, &way.results).join(" "), way.reason))
        .collect();
    let tie = |step| Reason::Tie(team("SF"), step);
    assert_eq!(
        reasons,
        [
            (
                "KC>SF CHI>DET PHI>SF CHI>MIN".to_string(),
                tie(Step::CommonGames)
            ),
            (
                "CHI>DET PHI>SF CHI>MIN ARI>SF".to_string(),
                tie(Step::ConferenceRecord)
            ),
            (
                "KC>SF NYG>DET PHI>SF CHI>MIN GB>DET ARI>SF".to_string(),
                tie(Step::CommonGames)
            ),
        ]
    );
    let maybe: Vec<String> = top
        .maybe
        .iter()
        .map(|results| named(&field, results).join(" "))
        .collect();
    assert_eq!(
        maybe,
        [
            "KC>SF CHI>DET CHI>MIN ARI>SF",
            "KC>SF CHI>DET PHI>SF ARI>SF"
        ]
    );
}

/// Jim, 2026-12-27: "it says magic number 3 and just beating the lions
/// clinches": that one game is a win, a Lions loss and the tiebreaker.
#[test]
fn beating_the_lions_takes_three_off() {
    let field = bears_after_the_vikings_lost();
    let (bears, lions) = (team("CHI"), team("DET"));
    assert_eq!(enough_alone(&field, bears, Goal::Division), [lions]);
    let off = one_win_takes_off(&field, bears, Goal::Division, (lions, 3));
    assert_eq!(off, Some(3));
    let elsewhere = one_win_takes_off(&field, bears, Goal::Division, (team("SF"), 3));
    assert_eq!(elsewhere, None, "they don't meet");
}

/// The lists hold and none is missing: a team reaches its goal in a finish
/// without ties exactly when one of its ways happened, but for the finishes
/// that came down to strength of victory, which have a way in `maybe`.
#[test]
fn a_finish_reaches_the_goal_just_when_a_way_happened() {
    let full = seasons();
    let fields = [
        bears_after_the_vikings_lost(),
        before(&full, 2024, 17),
        before(&full, 2025, 17),
        before(&full, 2025, 18),
    ];
    let mut dice = Dice(88_172_645_463_325_252);
    let (mut made, mut lists) = (0, 0);
    for field in &fields {
        let finishes: Vec<Vec<Outcome>> = (0..60)
            .map(|_| {
                let toss = |_| match dice.roll(2) {
                    0 => Outcome::HomeWin,
                    _ => Outcome::AwayWin,
                };
                field.left.iter().map(toss).collect()
            })
            .collect();
        for team in Team::all() {
            for goal in goals(field) {
                let Some(ways) = every_way(field, team, goal) else {
                    continue;
                };
                lists += ways.sure.len();
                for results in &finishes {
                    let happened = |way: &[week::Result]| {
                        way.iter()
                            .all(|r| results[r.game] == field.left[r.game].win(r.winner))
                    };
                    let sure = ways.sure.iter().any(|way| happened(&way.results));
                    let maybe = ways.maybe.iter().any(|way| happened(way));
                    let found = value(field, team, goal, results);
                    let context = format!("{team} {goal:?}: {ways:?}");
                    if sure {
                        assert_eq!(found, Some(Value::In), "{context}");
                        made += 1;
                    } else if !maybe {
                        assert_ne!(found, Some(Value::In), "{context}");
                    }
                }
            }
        }
    }
    assert!(lists > 300, "only {lists} ways were found");
    assert!(made > 3_000, "only {made} finishes were reached by a way");
}
