//! What the published answers promise, read the way a fan reads them: "win
//! two and you're in", "any mix of 3 Bears wins and Lions losses". This is
//! written from the page's words, not from the calculator's own list of
//! claims, so a mistake in that list shows up here too.

use std::sync::Mutex;

use bear_down_clinch::field::{Allowed, DIVISION_SEEDS};
use bear_down_clinch::ways::every_way;
use bear_down_clinch::week::{Span, scenarios};
use bear_down_clinch::{Field, Goal, Needs, State, needs, possible_seeds};
use bear_down_core::Team;

use crate::every::{merge, share};
use crate::finish::Finish;
use crate::places::{Places, exactly, or_better};

/// Which finishes a promise is about.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct When {
    /// The team takes at least this many half wins from its games left.
    pub gains: u32,
    /// For each rival: the team's half wins and the half wins the rival
    /// drops add up to at least this many.
    pub together: Vec<(Team, u32)>,
    /// For each rival: it drops at least this many half wins in games
    /// against other teams.
    pub drops: Vec<(Team, u32)>,
    /// Games by their place in [`Field::left`], and the results they may
    /// have.
    pub games: Vec<(usize, Allowed)>,
}

impl When {
    /// Whether `finish` is one of them.
    pub fn holds(&self, field: &Field, team: Team, finish: &Finish) -> bool {
        let ours = finish.gained[team.index()];
        ours >= self.gains
            && self
                .games
                .iter()
                .all(|&(game, allowed)| allowed.allows(finish.results[game]))
            && self
                .together
                .iter()
                .all(|&(rival, enough)| ours + dropped(field, finish, rival, None) >= enough)
            && self
                .drops
                .iter()
                .all(|&(rival, enough)| dropped(field, finish, rival, Some(team)) >= enough)
    }
}

/// The half wins `rival` drops in its games left, less those against
/// `not_to`.
fn dropped(field: &Field, finish: &Finish, rival: Team, not_to: Option<Team>) -> u32 {
    let games = field.left.iter().enumerate();
    games
        .filter(|(_, game)| game.has(rival) && not_to.is_none_or(|team| !game.has(team)))
        .map(|(index, game)| {
            let (home, away) = bear_down_clinch::field::points(finish.results[index]);
            if game.home == rival { away } else { home }
        })
        .sum()
}

/// "In each of these finishes the team ends on one of these places."
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Promise {
    pub team: Team,
    pub when: When,
    pub ends: Places,
    pub words: String,
}

impl Promise {
    /// Whether `finish` breaks it.
    pub fn broken(&self, field: &Field, finish: &Finish, places: &[Places; 32]) -> bool {
        places[self.team.index()] & !self.ends != 0 && self.when.holds(field, self.team, finish)
    }
}

/// A promise one step stronger than a published one.
#[derive(Debug, Clone)]
pub struct Stronger {
    pub promise: Promise,
    /// The finishes the published promise is about, or `None` where what is
    /// published is that something is not certain.
    pub published: Option<When>,
}

/// Everything the calculator publishes about one season as it stands.
#[derive(Debug, Clone, Default)]
pub struct Published {
    /// What it says is certain. Each has to hold in every finish.
    pub promises: Vec<Promise>,
    /// What it says is not certain: each is a promise one step stronger
    /// than one it makes (one win fewer, a number one lower, a goal it
    /// calls open), which some finish has to break.
    pub too_strong: Vec<Stronger>,
}

impl Published {
    /// What is published for all 32 teams.
    pub fn of(field: &Field) -> Published {
        let teams: Vec<Team> = Team::all().collect();
        let found = Mutex::new(Vec::new());
        share(&teams, |&team| {
            let mut one = Published::default();
            for goal in field.goals() {
                one.goal(field, team, &needs(field, team, goal));
            }
            one.seeds(field, team);
            merge(&found, |all| all.push((team, one)));
        });
        let mut found = found
            .into_inner()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        found.sort_by_key(|&(team, _)| team);
        let mut all = Published::default();
        for (_, one) in found {
            all.promises.extend(one.promises);
            all.too_strong.extend(one.too_strong);
        }
        all
    }

    fn stronger(&mut self, promise: Promise, published: Option<When>) {
        self.too_strong.push(Stronger { promise, published });
    }

    /// What `needs` says, and nothing the calculator adds from it.
    pub fn goal(&mut self, field: &Field, team: Team, needs: &Needs) {
        let goal = needs.goal;
        let ends = or_better(goal.seed(field.wild_cards));
        let promise = |when: When, ends: Places, words: String| Promise {
            team,
            when,
            ends,
            words: format!("{team} {}: {words}", goal.key()),
        };
        let always = When::default;
        match needs.state {
            State::Clinched => {
                self.promises
                    .push(promise(always(), ends, "clinched".into()));
                return;
            }
            State::Out => {
                self.promises
                    .push(promise(always(), !ends, "out of reach".into()));
                return;
            }
            State::Open => {
                self.stronger(promise(always(), ends, "not clinched".into()), None);
                self.stronger(promise(always(), !ends, "not out of reach".into()), None);
            }
        }
        let gains = |wins: u32| When {
            gains: 2 * wins,
            ..When::default()
        };
        let left = field.games_left(team);
        if let Some(wins) = needs.wins {
            let words = format!("{wins} wins clinch");
            self.promises.push(promise(gains(wins), ends, words));
            let words = format!("{wins} wins, not fewer");
            self.stronger(promise(gains(wins - 1), ends, words), Some(gains(wins)));
        }
        // A home game in the playoffs takes every rival's number, a wild
        // card any one of them.
        let every = goal.seed(field.wild_cards) <= DIVISION_SEEDS;
        let together = |numbers: &[(Team, u32)]| When {
            together: numbers.iter().map(|&(rival, n)| (rival, 2 * n)).collect(),
            ..When::default()
        };
        let sets: Vec<Vec<(Team, u32)>> = if every {
            vec![needs.rivals.clone()]
        } else {
            needs.rivals.iter().map(|&one| vec![one]).collect()
        };
        for set in sets.iter().filter(|set| !set.is_empty()) {
            let words = format!("magic numbers {}", list(set));
            self.promises.push(promise(together(set), ends, words));
            for one_fewer in one_lower(set) {
                let words = format!("magic numbers {}, not {}", list(set), list(&one_fewer));
                let lower = promise(together(&one_fewer), ends, words);
                self.stronger(lower, Some(together(set)));
            }
        }
        let help = |numbers: &[(Team, u32)]| When {
            gains: 2 * left,
            drops: numbers.iter().map(|&(rival, n)| (rival, 2 * n)).collect(),
            ..When::default()
        };
        if !needs.help.is_empty() {
            let words = format!("win out and losses {}", list(&needs.help));
            self.promises.push(promise(help(&needs.help), ends, words));
            for one_fewer in one_lower(&needs.help) {
                let words = format!("losses {}, not {}", list(&needs.help), list(&one_fewer));
                let lower = promise(help(&one_fewer), ends, words);
                self.stronger(lower, Some(help(&needs.help)));
            }
        }
    }

    /// Which seeds `team` can still end on.
    fn seeds(&mut self, field: &Field, team: Team) {
        let possible = possible_seeds(field, team);
        for seed in 1..=DIVISION_SEEDS + field.wild_cards {
            let is = possible.contains(&seed);
            let promise = Promise {
                team,
                when: When::default(),
                ends: !exactly(seed),
                words: format!(
                    "{team}: seed {seed} is{} possible",
                    if is { "" } else { " not" }
                ),
            };
            if is {
                self.stronger(promise, None);
            } else {
                self.promises.push(promise);
            }
        }
    }

    /// The lists of results that clinch this week, for `goals`, and every way
    /// to clinch over the games left.
    pub fn add_scenarios(&mut self, field: &Field, goals: &[Goal]) {
        for team in Team::all() {
            for &goal in goals {
                let ends = or_better(goal.seed(field.wild_cards));
                // A clinched goal has nothing left to list.
                if bear_down_clinch::state(field, team, goal) != State::Open {
                    continue;
                }
                let mut lists = scenarios(field, team, goal, Span::ThisWeek);
                for way in every_way(field, team, goal).unwrap_or_default().sure {
                    // "Lions win" says nothing more once "Lions win or tie" is
                    // on the list.
                    let said = lists.iter().any(|list| {
                        let mut list = list.iter();
                        list.all(|a| {
                            let mut way = way.results.iter();
                            way.any(|b| (a.game, a.winner) == (b.game, b.winner))
                        })
                    });
                    if !said {
                        lists.push(way.results);
                    }
                }
                for results in lists {
                    let games: Vec<(usize, Allowed)> = results
                        .iter()
                        .map(|one| {
                            let mut allowed = Allowed::only(field.left[one.game].win(one.winner));
                            allowed.tie = one.or_tie;
                            (one.game, allowed)
                        })
                        .collect();
                    let named: Vec<String> = results
                        .iter()
                        .map(|one| {
                            let or_tie = if one.or_tie { " win or tie" } else { " win" };
                            format!("{}{or_tie}", one.winner)
                        })
                        .collect();
                    let words = format!("{team} {}: {} clinches", goal.key(), named.join(" + "));
                    let promise = |games: Vec<(usize, Allowed)>, words: String| Promise {
                        team,
                        when: When {
                            games,
                            ..When::default()
                        },
                        ends,
                        words,
                    };
                    for (skip, name) in named.iter().enumerate() {
                        let mut fewer = games.clone();
                        fewer.remove(skip);
                        let words = format!("{words}, not without {name}");
                        let whole = When {
                            games: games.clone(),
                            ..When::default()
                        };
                        self.stronger(promise(fewer, words), Some(whole));
                    }
                    self.promises.push(promise(games, words));
                }
            }
        }
    }
}

/// `numbers` with each one in turn lowered by one.
fn one_lower(numbers: &[(Team, u32)]) -> Vec<Vec<(Team, u32)>> {
    (0..numbers.len())
        .map(|index| {
            let mut lower = numbers.to_vec();
            lower[index].1 = lower[index].1.saturating_sub(1);
            lower
        })
        .collect()
}

fn list(numbers: &[(Team, u32)]) -> String {
    let words: Vec<String> = numbers
        .iter()
        .map(|(rival, n)| format!("{rival} {n}"))
        .collect();
    words.join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::places::OUT;

    #[test]
    fn missing_a_goal_includes_missing_the_playoffs() {
        assert_ne!(!or_better(4) & OUT, 0);
        assert_eq!(or_better(7) & OUT, 0);
    }
}
