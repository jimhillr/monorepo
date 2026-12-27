//! Every way to clinch a goal, in the page's words (Jim, 2026-12-27): the
//! row has one short line ([`super::brief`]), and one tap opens all the ways.

use bear_down_core::{Step, Team};
use serde::{Deserialize, Serialize};

use super::brief::brief;
use super::entry::GoalEntry;
use super::level::{Tied, schedule, when};
use super::tie::records;
use crate::why::{list, nickname};
use bear_down_clinch::level::level;
use bear_down_clinch::margin::Strength;
use bear_down_clinch::strength_range::{Ends, ends, rival};
use bear_down_clinch::ways::{Reason, Way, Ways, clinches, every_way, one_win_takes_off};
use bear_down_clinch::week::{Result, given};
use bear_down_clinch::{Field, Goal, Needs};

/// One way, among a row's details.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WayEntry {
    /// "Win out + 49ers lose to Eagles, Chiefs".
    pub title: String,
    /// Why it is enough, when one sentence says it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
    /// Both teams' strength of victory, when it wins the tie on that.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub strength: Vec<StrengthEntry>,
}

/// How low and how high a team's strength of victory can still end, with a
/// way's results in and the two teams level.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StrengthEntry {
    /// "Bears".
    pub team: String,
    /// ".512", as standings write it.
    pub now: String,
    pub low: String,
    pub high: String,
}

/// Results after which strength of victory could still go either way.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Maybe {
    /// "2 more could come down to strength of victory".
    pub title: String,
    /// Each one's title, as [`WayEntry::title`].
    pub ways: Vec<String>,
    /// Both teams' strength of victory in each of `ways`, empty where more
    /// than two teams can be in the tie.
    #[serde(default)]
    pub strength: Vec<Vec<StrengthEntry>>,
    /// When each of `ways` ends exactly level on strength of victory, empty
    /// where no finish shows that it can. Left out when none can.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub level: Vec<String>,
    /// Both teams' strength of schedule in each of `ways`, where strength of
    /// victory is sure to end level. Left out when none is.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub strength_of_schedule: Vec<Vec<StrengthEntry>>,
    /// Who strength of schedule goes to and where it is now, when some of
    /// `ways` can end level.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schedule: Option<String>,
}

/// What a row says about its ways.
#[derive(Debug, Clone, Default)]
pub(super) struct Said {
    /// The row's line, or `None` when no way is sure.
    pub short: Option<String>,
    /// The line leaves some of the ways out.
    pub more: bool,
    /// Every way, unless the line already says it all.
    pub every: Vec<WayEntry>,
    pub maybe: Option<Maybe>,
}

/// Every way to `needs`' goal in words, or `None` when there are too many to
/// list.
pub(super) fn said(field: &Field, team: Team, needs: &Needs) -> Option<Said> {
    let ways = every_way(field, team, needs.goal)?;
    let words = Words {
        field,
        team,
        common: common(&ways.sure),
    };
    let mut said = Said {
        maybe: words.maybe(needs, &ways),
        ..Said::default()
    };
    let Some(line) = brief(&words, &ways.sure) else {
        return Some(said);
    };
    let only_own = ways.sure.len() == 1 && words.only_own(&ways.sure[0].results);
    if !line.complete && !only_own {
        let entry = |way: &Way| WayEntry {
            title: words.title(&way.results),
            why: words.why(needs, way),
            strength: match way.reason {
                Reason::Tie(rival, Step::StrengthOfVictory) => {
                    words.strength(rival, &way.results, Strength::Victory)
                }
                _ => Vec::new(),
            },
        };
        said.every = ways.sure.iter().map(entry).collect();
    }
    said.more = !line.all || said.maybe.is_some();
    said.short = Some(line.text);
    Some(said)
}

/// "counts for all 3: a win, a Lions loss and the tiebreaker." for a rival
/// whose number one game takes more than a win and a loss off (Jim,
/// 2026-12-27). Only for the number the row shows.
fn one_game_counts(field: &Field, team: Team, needs: &Needs) -> Option<(Team, String)> {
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
        let counts = format!(
            "counts for {part}: a win, {} {name} loss and the tiebreaker.",
            article(name)
        );
        Some((rival, counts))
    })
}

impl GoalEntry {
    /// Says why one game takes 3 off, on the way that is that game alone
    /// (Jim, 2026-12-27: "just be attached to the \"beat lions\" bullet"), or
    /// in a line of its own when no way is.
    pub(super) fn explain_one_game(&mut self, field: &Field, team: Team, needs: &Needs) {
        let Some((rival, counts)) = one_game_counts(field, team, needs) else {
            return;
        };
        let name = nickname(rival);
        let alone = format!("Beat {name}");
        match self.every.iter_mut().find(|way| way.title == alone) {
            Some(way) => {
                let counts = upper_first(&counts);
                way.why = Some(match way.why.take() {
                    Some(why) => format!("{counts} {why}"),
                    None => counts,
                });
            }
            None => self.lines.push(format!("Beating the {name} {counts}")),
        }
    }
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
pub(super) struct Foe {
    pub(super) team: Team,
    week: Option<u8>,
}

impl Foe {
    pub(super) fn name(self) -> String {
        let name = nickname(self.team);
        self.week
            .map_or_else(|| name.to_string(), |week| format!("{name} (week {week})"))
    }
}

/// Each team that loses, with the teams that beat it.
pub(super) type Losers = Vec<(Team, Vec<Foe>)>;

pub(super) struct Words<'a> {
    pub(super) field: &'a Field,
    pub(super) team: Team,
    common: Vec<Result>,
}

impl Words<'_> {
    pub(super) fn loser(&self, result: &Result) -> Team {
        self.field.left[result.game].opponent(result.winner)
    }

    /// `team` as the other side of `result`'s game.
    pub(super) fn foe(&self, result: &Result, team: Team) -> Foe {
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
    pub(super) fn beaten(&self, results: &[Result]) -> Vec<Foe> {
        let own = results.iter().filter(|r| r.winner == self.team);
        own.map(|result| self.foe(result, self.loser(result)))
            .collect()
    }

    /// Each other team that loses in `results`, with the teams that beat it.
    /// What every way shares comes first.
    pub(super) fn losers(&self, results: &[Result]) -> Losers {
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

    /// "Win out + 49ers lose to Eagles, Chiefs".
    fn title(&self, results: &[Result]) -> String {
        let beaten = self.beaten(results);
        let names = |teams: &[Foe]| {
            let names: Vec<String> = teams.iter().map(|foe| foe.name()).collect();
            names.join(", ")
        };
        let mut parts = Vec::new();
        if self.wins_out(&beaten) {
            parts.push("Win out".to_string());
        } else if !beaten.is_empty() {
            parts.push(format!("Beat {}", names(&beaten)));
        }
        for (loser, winners) in &self.losers(results) {
            parts.push(format!("{} lose to {}", nickname(*loser), names(winners)));
        }
        parts.join(" + ")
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
            let how = records(self.field, (self.team, rival), step, &way.results)
                .map_or_else(|| format!(" on {}", step.name()), |how| format!(", {how}"));
            format!(
                "At worst the {us} and the {} both finish {wins}-{losses}, and the {us} win the tie{how}.",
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

    fn maybe(&self, needs: &Needs, ways: &Ways) -> Option<Maybe> {
        let count = ways.maybe.len();
        let title = match (count, ways.sure.is_empty()) {
            (0, _) => return None,
            (1, true) => "1 way could come down to strength of victory".to_string(),
            (_, true) => format!("{count} ways could come down to strength of victory"),
            (_, false) => format!("{count} more could come down to strength of victory"),
        };
        let foes: Vec<Team> = needs.rivals.iter().map(|&(rival, _)| rival).collect();
        let rivals: Vec<Option<Team>> = (ways.maybe.iter())
            .map(|results| rival(self.field, self.team, needs.goal, &foes, results))
            .collect();
        let tied: Vec<Option<Tied>> = (ways.maybe.iter().zip(&rivals))
            .map(|(results, &rival)| {
                let rival = rival?;
                let level = level(self.field, self.team, needs.goal, rival, results)?;
                Some(Tied { rival, level })
            })
            .collect();
        let always = |tied: &Option<Tied>| tied.as_ref().is_some_and(|tied| tied.level.always);
        // Both teams' numbers for the ways that are sure to end level, or
        // for the others.
        let tables = |kind: Strength, sure: bool| -> Vec<Vec<StrengthEntry>> {
            (ways.maybe.iter().zip(&rivals).zip(&tied))
                .map(|((results, &rival), tied)| match rival {
                    Some(rival) if always(tied) == sure => self.strength(rival, results, kind),
                    _ => Vec::new(),
                })
                .collect()
        };
        let level = tied.iter().map(|tied| {
            let tied = tied.as_ref();
            tied.map_or_else(String::new, |tied| when(self.team, tied))
        });
        Some(Maybe {
            title,
            ways: (ways.maybe.iter())
                .map(|results| self.title(results))
                .collect(),
            strength: tables(Strength::Victory, false),
            level: if tied.iter().any(Option::is_some) {
                level.collect()
            } else {
                Vec::new()
            },
            strength_of_schedule: if tied.iter().any(always) {
                tables(Strength::Schedule, true)
            } else {
                Vec::new()
            },
            schedule: schedule(self.field, self.team, &tied),
        })
    }

    /// Both teams' strength of victory (or of schedule) with `results` in.
    fn strength(&self, rival: Team, results: &[Result], kind: Strength) -> Vec<StrengthEntry> {
        let ends = ends(self.field, self.team, rival, results, kind);
        let entry = |ends: Ends| StrengthEntry {
            team: nickname(ends.team).to_string(),
            now: thousandths(ends.now),
            low: thousandths(ends.low),
            high: thousandths(ends.high),
        };
        ends.into_iter().flatten().map(entry).collect()
    }
}

/// ".512".
pub(super) fn thousandths(share: f64) -> String {
    let text = format!("{share:.3}");
    text.strip_prefix('0').unwrap_or(&text).to_string()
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

pub(super) fn upper_first(text: &str) -> String {
    let mut letters = text.chars();
    letters.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(letters).collect()
    })
}
