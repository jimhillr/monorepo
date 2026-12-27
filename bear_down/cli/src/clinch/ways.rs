//! Every way to clinch a goal, in the page's words (Jim, 2026-12-27): one or
//! two ways are written out on the row, and with more than two the row has a
//! summary and each way opens with its own tap.

use bear_down_core::{Season, Step, Team};
use serde::{Deserialize, Serialize};

use crate::why::{list, nickname};
use bear_down_clinch::ways::{Reason, Way, Ways, clinches, every_way, one_win_takes_off};
use bear_down_clinch::week::{Result, given};
use bear_down_clinch::{Field, Goal, Needs};
use bear_down_core::kickoff;

/// The most ways written out on the row itself.
const WRITTEN_OUT: usize = 2;

/// One way, behind its own tap.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Path {
    /// "Win out + 49ers lose to Eagles, Chiefs".
    pub title: String,
    /// The results it takes, in schedule order.
    pub results: Vec<PathResult>,
    /// Why they are enough, when one sentence says it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
}

/// One result a way takes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PathResult {
    /// "Chiefs beat the 49ers".
    pub text: String,
    /// "Sun, Dec 27", or "Week 18" before the league sets the day.
    pub when: String,
}

/// Results after which strength of victory could still go either way.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Maybe {
    /// "2 more could come down to strength of victory".
    pub title: String,
    /// Each one's title, as [`Path::title`].
    pub ways: Vec<String>,
}

/// What a row says about its ways.
#[derive(Debug, Clone, Default)]
pub(super) struct Said {
    /// The line over the ways, in place of the short way.
    pub line: Option<String>,
    pub choices: Vec<String>,
    pub paths: Vec<Path>,
    pub maybe: Option<Maybe>,
}

/// Every way to `needs`' goal in words, or `None` when there are too many to
/// list.
pub(super) fn said(field: &Field, season: &Season<'_>, team: Team, needs: &Needs) -> Option<Said> {
    let ways = every_way(field, team, needs.goal)?;
    let words = Words {
        field,
        team,
        common: common(&ways.sure),
    };
    let mut said = Said {
        maybe: words.maybe(&ways),
        ..Said::default()
    };
    match ways.sure.as_slice() {
        [] => {}
        // The short way already says it.
        [only] if words.only_own(&only.results) => {}
        [only] => {
            let way = words.sentence(&only.results);
            said.line = Some(format!("To clinch: {}", lower_first(&way)));
        }
        some if some.len() <= WRITTEN_OUT => {
            said.line = Some("Either way clinches:".to_string());
            said.choices = some.iter().map(|w| words.sentence(&w.results)).collect();
        }
        many => {
            said.line = Some(words.summary(many));
            let lists: Vec<&[Result]> = many.iter().map(|w| w.results.as_slice()).collect();
            let titles = words.titles(&lists);
            let paths = many.iter().zip(titles);
            said.paths = paths
                .map(|(way, title)| words.path(season, needs, way, title))
                .collect();
        }
    }
    Some(said)
}

/// "Beating the Lions counts for all 3: a win, a Lions loss and the
/// tiebreaker." for a rival whose number one game takes more than a win and
/// a loss off (Jim, 2026-12-27). Only for the number the row shows.
pub(super) fn one_game_counts(field: &Field, team: Team, needs: &Needs) -> Option<String> {
    // A wild card's rivals are choices: one win can end the race with
    // another of them, which says nothing about a tie.
    if needs.goal.seed(field.wild_cards) > bear_down_clinch::field::DIVISION_SEEDS {
        return None;
    }
    let shown = needs.number()?;
    needs.rivals.iter().find_map(|&(rival, number)| {
        let off = one_win_takes_off(field, team, needs.goal, (rival, number))?;
        if number != shown || off != 3 {
            return None;
        }
        let name = nickname(rival);
        let part = if off == number {
            format!("all {number}")
        } else {
            format!("{off} of the {number}")
        };
        Some(format!(
            "Beating the {name} counts for {part}: a win, {} {name} loss and the tiebreaker.",
            article(name)
        ))
    })
}

/// The results every way shares.
fn common(ways: &[Way]) -> Vec<Result> {
    let Some((first, rest)) = ways.split_first() else {
        return Vec::new();
    };
    let shared = |result: &&Result| rest.iter().all(|way| way.results.contains(result));
    first.results.iter().filter(shared).cloned().collect()
}

/// The other team in a game, with the week when the two still meet twice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Foe {
    team: Team,
    week: Option<u8>,
}

impl Foe {
    fn name(self) -> String {
        let name = nickname(self.team);
        self.week
            .map_or_else(|| name.to_string(), |week| format!("{name} (week {week})"))
    }
}

/// Each team that loses, with the teams that beat it.
type Losers = Vec<(Team, Vec<Foe>)>;

struct Words<'a> {
    field: &'a Field,
    team: Team,
    common: Vec<Result>,
}

impl Words<'_> {
    fn loser(&self, result: &Result) -> Team {
        self.field.left[result.game].opponent(result.winner)
    }

    /// `team` as the other side of `result`'s game.
    fn foe(&self, result: &Result, team: Team) -> Foe {
        let game = &self.field.left[result.game];
        let other = game.opponent(team);
        let meetings = self.field.left.iter();
        let twice = meetings.filter(|g| g.has(team) && g.has(other)).count() > 1;
        Foe {
            team,
            week: twice.then_some(game.week),
        }
    }

    /// The teams `team` beats in `results`.
    fn beaten(&self, results: &[Result]) -> Vec<Foe> {
        let own = results.iter().filter(|r| r.winner == self.team);
        own.map(|result| self.foe(result, self.loser(result)))
            .collect()
    }

    /// Each other team that loses in `results`, with the teams that beat it.
    /// What every way shares comes first.
    fn losers(&self, results: &[Result]) -> Losers {
        let (shared, rest): (Vec<&Result>, Vec<&Result>) = results
            .iter()
            .filter(|result| result.winner != self.team)
            .partition(|result| self.common.contains(result));
        let mut losers = Losers::new();
        for result in shared.into_iter().chain(rest) {
            let loser = self.loser(result);
            let winner = self.foe(result, result.winner);
            match losers.iter_mut().find(|(team, _)| *team == loser) {
                Some((_, winners)) => winners.push(winner),
                None => losers.push((loser, vec![winner])),
            }
        }
        losers
    }

    /// Whether `beaten` is every team left to play, and more than one game.
    fn wins_out(&self, beaten: &[Foe]) -> bool {
        beaten.len() > 1 && beaten.len() == self.left(self.team)
    }

    fn left(&self, team: Team) -> usize {
        self.field.left.iter().filter(|game| game.has(team)).count()
    }

    fn only_own(&self, results: &[Result]) -> bool {
        results.iter().all(|result| result.winner == self.team)
            && results.len() == self.left(self.team)
    }

    /// "Beat the Vikings, and the Lions lose to the Giants and the Packers."
    fn sentence(&self, results: &[Result]) -> String {
        let beaten = self.beaten(results);
        let mut parts = Vec::new();
        if self.wins_out(&beaten) {
            parts.push("win out".to_string());
        } else if !beaten.is_empty() {
            parts.push(format!("beat {}", the(&beaten)));
        }
        for (loser, winners) in self.losers(results) {
            parts.push(format!("the {} lose to {}", nickname(loser), the(&winners)));
        }
        let said = match parts.as_slice() {
            [rest @ .., last] if !rest.is_empty() => {
                format!("{}, and {last}", rest.join(", "))
            }
            parts => parts.concat(),
        };
        format!("{}.", upper_first(&said))
    }

    /// A title for each of `lists`, short unless that makes two the same.
    fn titles(&self, lists: &[&[Result]]) -> Vec<String> {
        let short: Vec<String> = lists.iter().map(|list| self.title(list, true)).collect();
        let once = |title: &String| short.iter().filter(|other| *other == title).count() == 1;
        let titles = short.iter().zip(lists);
        titles
            .map(|(title, list)| {
                if once(title) {
                    title.clone()
                } else {
                    self.title(list, false)
                }
            })
            .collect()
    }

    /// "Win out + 49ers lose to Eagles, Chiefs". A `short` one counts the
    /// losses in a way of many parts ("Lions lose 2").
    fn title(&self, results: &[Result], short: bool) -> String {
        let beaten = self.beaten(results);
        let losers = self.losers(results);
        let groups = losers.len() + usize::from(!beaten.is_empty());
        // A way of one part has room for "the".
        let names = |teams: &[Foe]| {
            if groups == 1 {
                the(teams)
            } else {
                let names: Vec<String> = teams.iter().map(|foe| foe.name()).collect();
                names.join(", ")
            }
        };
        let mut parts = Vec::new();
        if self.wins_out(&beaten) {
            parts.push("Win out".to_string());
        } else if !beaten.is_empty() {
            parts.push(format!("Beat {}", names(&beaten)));
        }
        for (loser, winners) in &losers {
            let name = nickname(*loser);
            parts.push(match winners.len() {
                lost if lost > 1 && lost == self.left(*loser) => format!("{name} lose out"),
                lost if short && lost > 1 && groups > 2 => format!("{name} lose {lost}"),
                _ => format!("{name} lose to {}", names(winners)),
            });
        }
        parts.join(" + ")
    }

    /// The line over more than two ways: what they are, or what they share.
    fn summary(&self, ways: &[Way]) -> String {
        let count = ways.len();
        if ways.iter().all(|way| way.results.len() == 1) {
            let single: Vec<Result> = ways.iter().flat_map(|w| w.results.clone()).collect();
            let beaten = self.beaten(&single);
            let mut parts = Vec::new();
            if beaten.len() == self.left(self.team) && !beaten.is_empty() {
                parts.push("win 1 more".to_string());
            } else {
                parts.extend(beaten.iter().map(|&t| format!("beat {}", the(&[t]))));
            }
            for (loser, winners) in self.losers(&single) {
                let name = nickname(loser);
                // Its loss to this team is a way too when that win is.
                let lost = winners.len() + usize::from(beaten.iter().any(|foe| foe.team == loser));
                parts.push(if lost == self.left(loser) {
                    format!("the {name} lose 1 more")
                } else {
                    let winners: Vec<String> = winners.iter().map(|&t| the(&[t])).collect();
                    format!("the {name} lose to {}", winners.join(" or "))
                });
            }
            if parts.len() > 3 {
                parts.truncate(1);
                parts.push(format!(
                    "any one of {} other results",
                    count - beaten.len().max(1)
                ));
            }
            let said = match parts.as_slice() {
                [rest @ .., last] if !rest.is_empty() => {
                    format!("{}, or {last}", rest.join(", "))
                }
                parts => parts.concat(),
            };
            return format!("{}. {count} ways:", upper_first(&said));
        }
        let beaten = self.beaten(&self.common);
        let mut shared = Vec::new();
        if self.wins_out(&beaten) {
            shared.push("winning out".to_string());
        } else if !beaten.is_empty() {
            let wins = if beaten.len() == 1 { "a win" } else { "wins" };
            shared.push(format!("{wins} over {}", the(&beaten)));
        }
        for (loser, winners) in self.losers(&self.common) {
            let name = nickname(loser);
            shared.push(if winners.len() == 1 {
                format!("{} {name} loss to {}", article(name), the(&winners))
            } else {
                format!("{name} losses to {}", the(&winners))
            });
        }
        // More than two things in common are no shorter than the ways.
        if shared.is_empty() || shared.len() > 2 {
            return format!("Any one of {count} ways clinches:");
        }
        format!(
            "Every way needs {}, plus more. {count} ways:",
            list(&shared)
        )
    }

    fn path(&self, season: &Season<'_>, needs: &Needs, way: &Way, title: String) -> Path {
        let results = way.results.iter().map(|result| {
            let game = &self.field.left[result.game];
            let loser = nickname(self.loser(result));
            PathResult {
                text: format!("{} beat the {loser}", nickname(result.winner)),
                when: when(season, &game.id, game.week),
            }
        });
        Path {
            title,
            results: results.collect(),
            why: self.why(needs, way),
        }
    }

    /// Why a way is enough: the records it leaves, or the one tie it wins.
    fn why(&self, needs: &Needs, way: &Way) -> Option<String> {
        let us = nickname(self.team);
        let own = 2 * u32::try_from(self.beaten(&way.results).len()).ok()?;
        let floor = self.field.points[self.team.index()] + own;
        // A half win needs more than a sentence.
        if !floor.is_multiple_of(2) {
            return None;
        }
        let wins = floor / 2;
        let given = given(self.field, &way.results)?;
        let bounds = bear_down_clinch::rules::Bounds::of(self.field, &given.allowed)?;
        let most = |rival: Team| bounds.high[rival.index()];
        let rivals: Vec<Team> = needs.rivals.iter().map(|&(rival, _)| rival).collect();
        let apart = !rivals.is_empty()
            && rivals.len() <= 2
            && rivals.iter().all(|&rival| most(rival) < floor);
        let mut why = if apart {
            // Rounding a tie up keeps "can't pass" true.
            let top = rivals.iter().map(|&rival| most(rival)).max()?.div_ceil(2);
            let foes = rivals.iter().map(|&team| Foe { team, week: None });
            let rivals = upper_first(&the(&foes.collect::<Vec<_>>()));
            if own > 0 {
                format!("The {us} reach {wins} wins. {rivals} can't pass {top}.")
            } else {
                format!("{rivals} can't pass {top} wins. The {us} have {wins}.")
            }
        } else if let Reason::Tie(rival, step) = way.reason {
            let losses = self.losses(&way.results)?;
            let on = match step {
                Step::CommonGames => "common games",
                step => step.name(),
            };
            format!(
                "At worst the {us} and the {} both finish {wins}-{losses}, and the {us} win the tie on {on}.",
                nickname(rival),
            )
        } else {
            return None;
        };
        let wild_card = needs.goal.seed(self.field.wild_cards) > 4;
        if wild_card && clinches(self.field, self.team, Goal::Division, &way.results) {
            why += " This wins the division too.";
        }
        Some(why)
    }

    /// The team's losses at worst, when it has no tie game.
    fn losses(&self, results: &[Result]) -> Option<u32> {
        let record = self.field.standings.record(self.team);
        let open = self.left(self.team) - self.beaten(results).len();
        (record.ties == 0).then_some(record.losses + u32::try_from(open).ok()?)
    }

    fn maybe(&self, ways: &Ways) -> Option<Maybe> {
        let count = ways.maybe.len();
        let title = match (count, ways.sure.is_empty()) {
            (0, _) => return None,
            (1, true) => "1 way could come down to strength of victory".to_string(),
            (_, true) => format!("{count} ways could come down to strength of victory"),
            (_, false) => format!("{count} more could come down to strength of victory"),
        };
        Some(Maybe {
            title,
            ways: self.titles(&ways.maybe.iter().map(Vec::as_slice).collect::<Vec<_>>()),
        })
    }
}

/// "Sun, Dec 27", or "Week 18" while the league hasn't set the time.
fn when(season: &Season<'_>, id: &str, week: u8) -> String {
    let game = season.games().iter().find(|game| game.id == id);
    match game.and_then(|game| Some((game, game.gametime?))) {
        Some((game, _)) => kickoff::label(&game.gameday.to_string(), None),
        None => format!("Week {week}"),
    }
}

/// "the Giants and the Packers".
fn the(teams: &[Foe]) -> String {
    let names: Vec<String> = teams
        .iter()
        .map(|foe| format!("the {}", foe.name()))
        .collect();
    list(&names)
}

fn article(name: &str) -> &'static str {
    if name.starts_with('E') { "an" } else { "a" }
}

fn upper_first(text: &str) -> String {
    let mut letters = text.chars();
    letters.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(letters).collect()
    })
}

fn lower_first(text: &str) -> String {
    let mut letters = text.chars();
    letters.next().map_or_else(String::new, |first| {
        first.to_lowercase().chain(letters).collect()
    })
}
