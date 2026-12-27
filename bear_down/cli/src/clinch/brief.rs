//! The one line a row shows (Jim, 2026-12-27: "one line then an accordion
//! for ALL the details"): the shortest ways to a goal in a few words, such
//! as "Win 1 or Vikings lose 1". Everything it says is enough on its own.

use bear_down_core::Team;

use super::ways::{Foe, Words};
use bear_down_clinch::ways::Way;
use bear_down_clinch::week::Result;

/// The most letters another way may bring the line to, so it stays one line
/// on a phone.
const FITS: usize = 44;

/// The most teams whose losses the line names.
const MOST_LOSERS: usize = 2;

/// The most combinations of games looked at to shorten one way.
const MOST_COMBINATIONS: usize = 200;

/// A row's line.
pub(super) struct Brief {
    pub text: String,
    /// The line is the whole story: single results, and none left out.
    pub complete: bool,
    /// None of the ways is left out.
    pub all: bool,
}

/// One part of a way, such as "Lions lose 2".
#[derive(Clone)]
struct Part {
    text: String,
    /// The lists of results it stands for, any of which will do.
    any: Vec<Vec<Result>>,
}

/// A way in short: all its parts together.
struct Short(Vec<Part>);

impl Short {
    /// Its words. Losses by more than two teams are only counted, and the
    /// details name them.
    fn text(&self, team: Team) -> String {
        let mut parts: Vec<&str> = self.0.iter().map(|part| part.text.as_str()).collect();
        let own = |part: &Part| {
            part.any
                .iter()
                .flatten()
                .any(|result| result.winner == team)
        };
        let wins = usize::from(self.0.first().is_some_and(own));
        let count = format!("losses by {} teams", parts.len() - wins);
        if parts.len() - wins > MOST_LOSERS {
            parts.truncate(wins);
            parts.push(&count);
        }
        parts.join(" + ")
    }

    /// Every list of results it stands for, or `None` when there are too many.
    /// A list in which both teams win a game isn't one.
    fn lists(&self) -> Option<Vec<Vec<Result>>> {
        let count: usize = self.0.iter().map(|part| part.any.len()).product();
        if count > MOST_COMBINATIONS {
            return None;
        }
        let mut lists: Vec<Vec<Result>> = vec![Vec::new()];
        for part in &self.0 {
            let mut longer = Vec::new();
            for list in &lists {
                for more in &part.any {
                    let clash = |r: &Result| {
                        let same = list.iter().find(|other| other.game == r.game);
                        same.is_some_and(|other| other.winner != r.winner)
                    };
                    if !more.iter().any(clash) {
                        longer.push([list.as_slice(), more].concat());
                    }
                }
            }
            lists = longer;
        }
        Some(lists)
    }

    /// Whether each list it stands for holds one of `ways`, all proven.
    fn enough(&self, ways: &[Way]) -> bool {
        self.lists().is_some_and(|lists| {
            !lists.is_empty()
                && lists
                    .iter()
                    .all(|list| ways.iter().any(|way| holds(list, &way.results)))
        })
    }

    /// Whether `way` is one of those it stands for.
    fn covers(&self, way: &Way) -> bool {
        let lists = self.lists().unwrap_or_default();
        lists.iter().any(|list| holds(&way.results, list))
    }
}

/// Whether `list` has every result of `part`.
fn holds(list: &[Result], part: &[Result]) -> bool {
    part.iter().all(|result| list.contains(result))
}

/// The line over `ways` (shortest first), or `None` without any.
pub(super) fn brief(words: &Words<'_>, ways: &[Way]) -> Option<Brief> {
    let single = ways.iter().all(|way| way.results.len() == 1);
    let mut shorts: Vec<Short> = Vec::new();
    for way in ways {
        if !shorts.iter().any(|short| short.covers(way)) {
            shorts.push(words.short(way, ways));
        }
    }
    let texts: Vec<String> = shorts.iter().map(|short| short.text(words.team)).collect();
    let (first, rest) = texts.split_first()?;
    let all = either(&texts);
    let (text, said) = if rest.is_empty() || (texts.len() <= 3 && all.chars().count() <= FITS) {
        (all, true)
    } else if single {
        let left = ways.iter().filter(|way| !shorts[0].covers(way)).count();
        let text = format!("{first}, or any of {left} other results");
        return Some(Brief {
            text: super::ways::upper_first(&text),
            complete: false,
            all: true,
        });
    } else {
        let two = either(&texts[..2]);
        let fits = two.chars().count() <= FITS;
        (if fits { two } else { first.clone() }, false)
    };
    Some(Brief {
        text: super::ways::upper_first(&text),
        complete: single && said,
        all: said,
    })
}

/// "win 1 or Vikings lose 1". A way of several parts is set off by a comma.
fn either(texts: &[String]) -> String {
    let parts = texts
        .iter()
        .any(|t| t.contains(" + ") || t.contains(" and "));
    match texts {
        [rest @ .., last] if !rest.is_empty() => {
            let comma = if parts || rest.len() > 1 { "," } else { "" };
            format!("{}{comma} or {last}", rest.join(", "))
        }
        texts => texts.concat(),
    }
}

impl Words<'_> {
    /// `way` in the fewest words that are still enough by `ways`.
    fn short(&self, way: &Way, ways: &[Way]) -> Short {
        let own: Vec<Result> = way
            .results
            .iter()
            .filter(|r| r.winner == self.team)
            .cloned()
            .collect();
        let mut choices: Vec<Vec<Part>> = Vec::new();
        if !own.is_empty() {
            choices.push(self.wins(&own));
        }
        for (loser, _) in self.losers(&way.results) {
            let lost = way
                .results
                .iter()
                .filter(|r| r.winner != self.team && self.loser(r) == loser);
            choices.push(self.losses_of(loser, &lost.cloned().collect::<Vec<_>>()));
        }
        // The last choice of each part names its games, so it always holds.
        let exact = choices.iter().filter_map(|parts| parts.last().cloned());
        let mut short = Short(exact.collect());
        for (index, parts) in choices.into_iter().enumerate() {
            for part in parts {
                let before = std::mem::replace(&mut short.0[index], part);
                if short.enough(ways) {
                    break;
                }
                short.0[index] = before;
            }
        }
        short
    }

    /// The team's own wins, in the fewest words first.
    fn wins(&self, own: &[Result]) -> Vec<Part> {
        let games = self.games(self.team, |_| self.team);
        let named = Part {
            text: format!("beat {}", names(&self.beaten(own))),
            any: vec![own.to_vec()],
        };
        let text = match (own.len(), games.len()) {
            (_, 1) => return vec![named],
            (wins, left) if wins == left => "win out".to_string(),
            (wins, _) => format!("win {wins}"),
        };
        let any = picks(&games, own.len());
        vec![Part { text, any }, named]
    }

    /// `loser`'s losses, in the fewest words first: any so many, one team and
    /// any others, or each by name.
    fn losses_of(&self, loser: Team, lost: &[Result]) -> Vec<Part> {
        let name = crate::why::nickname(loser);
        let field = self.field;
        let games = self.games(loser, |game| field.left[game].opponent(loser));
        let count = lost.len();
        let mut parts = vec![Part {
            text: format!("{name} lose {count}"),
            any: picks(&games, count),
        }];
        if count > 1 {
            parts.extend(lost.iter().map(|one| {
                let others: Vec<Result> = games.iter().filter(|r| *r != one).cloned().collect();
                let mut any = picks(&others, count - 1);
                any.iter_mut().for_each(|list| list.push(one.clone()));
                let to = self.foe(one, one.winner).name();
                Part {
                    text: format!("{name} lose to {to} and {} more", count - 1),
                    any,
                }
            }));
        }
        let winners: Vec<Foe> = lost.iter().map(|r| self.foe(r, r.winner)).collect();
        parts.push(Part {
            text: format!("{name} lose to {}", names(&winners)),
            any: vec![lost.to_vec()],
        });
        parts
    }

    /// `team`'s games left, each won by `winner`.
    fn games(&self, team: Team, winner: impl Fn(usize) -> Team) -> Vec<Result> {
        let games = self.field.left.iter().enumerate();
        games
            .filter(|(_, game)| game.has(team))
            .map(|(game, _)| Result {
                game,
                winner: winner(game),
                or_tie: false,
            })
            .collect()
    }
}

/// "Giants and Packers", or "Seahawks twice".
fn names(foes: &[Foe]) -> String {
    match foes {
        [one, two] if one.team == two.team => format!("{} twice", crate::why::nickname(one.team)),
        foes => crate::why::list(&foes.iter().map(|foe| foe.name()).collect::<Vec<_>>()),
    }
}

/// Every way to pick `count` of `from`.
fn picks(from: &[Result], count: usize) -> Vec<Vec<Result>> {
    if count == 0 {
        return vec![Vec::new()];
    }
    let mut found = Vec::new();
    for (index, first) in from.iter().enumerate() {
        for mut rest in picks(&from[index + 1..], count - 1) {
            rest.insert(0, first.clone());
            found.push(rest);
        }
    }
    found
}
