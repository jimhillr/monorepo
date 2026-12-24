//! Flex risk (phase 5 of `docs/plans/2026-12-cheapest-way-to-watch.md`):
//! the chance the league moves a Sunday afternoon game into a night
//! window, or a night game out of its window to a Sunday afternoon to make
//! room, and so to another outlet, learned from past flexes.
//!
//! The model is the plan's first step: a base rate for each window and
//! band of weeks, each way, times a stakes factor for how much the game matters,
//! measured as the smaller of the two teams' playoff odds two weeks ahead
//! (about when a flex is announced). It learns only from seasons that
//! `data/flex/seasons.toml` marks complete, and is scored on held-out
//! seasons against the base rate alone ([`held_out`]).

use std::collections::{HashMap, HashSet};
use std::fmt;
use std::str::FromStr;

use serde::Deserialize;

use super::cross_flex::CrossModel;
use super::outlet::{Outlet, Weekday, weekday};
use crate::elo::EloParams;
use crate::error::Error;
use crate::games::{Date, Game, GameType, Schedule};
use crate::market::market_ratings;
use crate::sim::{SimConfig, simulate};
use crate::standings::{Conference, Team};

/// The fewest complete seasons the guide needs before it shows a flex
/// estimate: fewer, and the base rates are mostly noise.
pub const MIN_COMPLETE_SEASONS: usize = 3;

/// The most a model says any one game will flex: a flex is never certain
/// until it is announced.
pub const MAX_CHANCE: f64 = 0.9;

/// The first season with 18 weeks. Before it week 17 was the last, and its
/// Sunday night game was picked from the week's games rather than flexed
/// in (as week 18's is now), so [`candidates`] leaves it out.
pub const FIRST_18_WEEK_SEASON: u16 = 2021;

/// The lower edges of the stakes bins after the first (stakes from 0 to
/// 0.25, 0.25 to 0.5, 0.5 to 0.75 and 0.75 up).
pub const STAKES_EDGES: [f64; 3] = [0.25, 0.5, 0.75];

/// How many weeks before a game the stakes are measured: flexes are
/// announced 6 to 21 days ahead.
pub const STAKES_WEEKS_AHEAD: u8 = 2;

/// A night window a Sunday afternoon game can be flexed into.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Deserialize)]
#[serde(try_from = "String")]
pub enum Window {
    /// Sunday night on NBC.
    SundayNight,
    /// Monday night on ESPN.
    MondayNight,
    /// Thursday night on Prime Video.
    ThursdayNight,
}

impl Window {
    /// Every window, in the order above.
    pub const ALL: [Window; 3] = [
        Window::SundayNight,
        Window::MondayNight,
        Window::ThursdayNight,
    ];

    /// The name used in the data file.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Window::SundayNight => "SNF",
            Window::MondayNight => "MNF",
            Window::ThursdayNight => "TNF",
        }
    }

    /// The outlet a game flexed into the window goes to.
    #[must_use]
    pub fn outlet(self) -> Outlet {
        match self {
            Window::SundayNight => Outlet::Nbc,
            Window::MondayNight => Outlet::Espn,
            Window::ThursdayNight => Outlet::Prime,
        }
    }

    /// The night window `game` is scheduled in, the one it could be flexed
    /// out of: Sunday night, Monday night, or Thursday night other than
    /// Thanksgiving (NBC's, never flexed). `None` for any other slot or a
    /// game with no kickoff time.
    #[must_use]
    pub fn of(game: &Game) -> Option<Window> {
        let hour = game.gametime?.hour;
        let day = game.gameday;
        let thanksgiving = day.month == 11 && (22..=28).contains(&day.day);
        match weekday(day) {
            Weekday::Sunday if hour >= 18 => Some(Window::SundayNight),
            Weekday::Monday => Some(Window::MondayNight),
            Weekday::Thursday if hour >= 18 && !thanksgiving => Some(Window::ThursdayNight),
            _ => None,
        }
    }

    /// The first season the league could flex into the window.
    #[must_use]
    pub fn since(self) -> u16 {
        match self {
            Window::SundayNight => 2006,
            Window::MondayNight | Window::ThursdayNight => 2023,
        }
    }

    /// The weeks the window can be flexed into, by the 2026 rules
    /// (rechecked 2026-12-21, see the plan): Sunday night weeks 5 to 17,
    /// Monday night 12 to 17, Thursday night 13 to 17. Week 18 is set
    /// after week 17 and isn't a flex.
    #[must_use]
    pub fn weeks(self) -> (u8, u8) {
        match self {
            Window::SundayNight => (5, 17),
            Window::MondayNight => (12, 17),
            Window::ThursdayNight => (13, 17),
        }
    }

    /// How many days before the game a flex into the window is announced
    /// at the latest, so after that a game that hasn't moved won't.
    #[must_use]
    pub fn notice_days(self, week: u8) -> i64 {
        match self {
            Window::SundayNight if week >= 14 => 6,
            Window::SundayNight | Window::MondayNight => 12,
            Window::ThursdayNight => 21,
        }
    }

    /// The band of weeks `week` falls in, for the base rate, or `None`
    /// when the window can't take a flex that week. Sunday night has three
    /// bands (5 to 10, where at most two flexes are allowed; 11 to 13; 14
    /// to 17, on short notice); the others one.
    #[must_use]
    pub fn band(self, week: u8) -> Option<u8> {
        let (first, last) = self.weeks();
        if !(first..=last).contains(&week) {
            return None;
        }
        Some(match self {
            Window::SundayNight if week <= 10 => 0,
            Window::SundayNight if week <= 13 => 1,
            Window::SundayNight => 2,
            Window::MondayNight | Window::ThursdayNight => 0,
        })
    }
}

impl FromStr for Window {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Window::ALL
            .into_iter()
            .find(|window| window.code() == text)
            .ok_or_else(|| format!("unknown window {text:?}"))
    }
}

impl TryFrom<String> for Window {
    type Error = String;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        text.parse()
    }
}

impl fmt::Display for Window {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

/// One flexed game, a row of `data/flex/history.csv`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Flex {
    /// The season.
    pub season: u16,
    /// The week.
    pub week: u8,
    /// The nflverse game id.
    pub game_id: String,
    /// The network of the Sunday afternoon slot it left, `CBS` or `FOX`.
    pub from: Outlet,
    /// The night window it went to.
    pub to: Window,
    /// When the league announced it, `YYYY-MM-DD`, when the source says.
    pub announced: Option<String>,
    /// Where it was found.
    pub source: String,
    /// When the row was last checked, `YYYY-MM-DD`.
    pub checked: String,
    /// The game the flex took the place of, the one moved out of the
    /// window, when the source names it (every complete season does).
    pub replaced: Option<String>,
    /// The network the replaced game moved to, a Sunday afternoon on `CBS`
    /// or `FOX`.
    pub replaced_to: Option<Outlet>,
}

/// Parses and checks `history.csv`: a known window the game could be
/// flexed into that season and week, an id for that season and week, a
/// dated source, and each game once.
///
/// # Errors
///
/// The first problem found, naming the game.
pub fn parse_history(text: &str) -> Result<Vec<Flex>, String> {
    let mut reader = csv::Reader::from_reader(text.as_bytes());
    let mut rows = Vec::new();
    let mut seen = HashSet::new();
    for row in reader.deserialize::<Flex>() {
        let row = row.map_err(|error| error.to_string())?;
        let id = &row.game_id;
        if !id.starts_with(&format!("{}_{:02}_", row.season, row.week)) {
            return Err(format!("{id}: not season {} week {}", row.season, row.week));
        }
        if row.season < row.to.since() || row.to.band(row.week).is_none() {
            return Err(format!("{id}: {} can't take a flex then", row.to));
        }
        if !matches!(row.from, Outlet::Cbs | Outlet::Fox) {
            return Err(format!("{id}: from must be CBS or FOX"));
        }
        match (&row.replaced, row.replaced_to) {
            (None, None) => {}
            (Some(replaced), Some(Outlet::Cbs | Outlet::Fox))
                if replaced.starts_with(&format!("{}_{:02}_", row.season, row.week)) => {}
            _ => {
                return Err(format!(
                    "{id}: replaced needs a game that week and CBS or FOX"
                ));
            }
        }
        if !row.source.starts_with("http") {
            return Err(format!("{id}: no source"));
        }
        for date in [Some(&row.checked), row.announced.as_ref()]
            .into_iter()
            .flatten()
        {
            date.parse::<Date>()
                .map_err(|error| format!("{id}: {error}"))?;
        }
        if !seen.insert(id.clone()) {
            return Err(format!("{id}: listed twice"));
        }
        rows.push(row);
    }
    Ok(rows)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SeasonsFile {
    complete: Vec<u16>,
}

/// The seasons `data/flex/seasons.toml` marks complete, oldest first.
///
/// # Errors
///
/// When the file doesn't parse.
pub fn parse_complete_seasons(text: &str) -> Result<Vec<u16>, String> {
    let file: SeasonsFile = toml::from_str(text).map_err(|error| error.to_string())?;
    let mut seasons = file.complete;
    seasons.sort_unstable();
    seasons.dedup();
    Ok(seasons)
}

/// A Sunday game that could have been flexed, with how much it mattered.
#[derive(Debug, Clone, PartialEq)]
pub struct Candidate {
    /// The season.
    pub season: u16,
    /// The week.
    pub week: u8,
    /// The nflverse game id.
    pub game_id: String,
    /// The smaller of the two teams' playoff odds [`STAKES_WEEKS_AHEAD`]
    /// weeks before.
    pub stakes: f64,
    /// `None` for a Sunday afternoon game, which could be flexed into a
    /// night window; the window for a game scheduled in one, which could be
    /// flexed out of it.
    pub scheduled: Option<Window>,
}

/// The bin `stakes` falls in.
#[must_use]
pub fn stakes_bin(stakes: f64) -> usize {
    STAKES_EDGES.iter().filter(|&&edge| stakes >= edge).count()
}

/// The fitted model.
#[derive(Debug, Clone, PartialEq)]
pub struct FlexModel {
    /// The share of candidate games flexed into each window, by band of
    /// weeks.
    pub base: HashMap<(Window, u8), f64>,
    /// How much likelier than the base rate a game in each stakes bin is.
    pub factor: [f64; 4],
    /// The share of games scheduled in each window, by band of weeks, that
    /// were flexed out of it to a Sunday afternoon.
    pub out_base: HashMap<(Window, u8), f64>,
    /// How much likelier than `out_base` a scheduled game in each stakes
    /// bin is to be flexed out (low stakes, likelier).
    pub out_factor: [f64; 4],
    /// The share of games flexed out that went to the other network than
    /// the Sunday afternoon rule says ([`rule_network`]).
    pub out_cross: f64,
    /// The chance a Sunday afternoon game is switched between CBS and FOX
    /// ([`super::cross_flex::fit_cross`]; [`fit`] leaves it at zero).
    pub cross: CrossModel,
    /// The windows a flex has already filled, by season and week
    /// ([`settled_slots`]), so no other game can move into one, and the
    /// game in one stays.
    pub settled: HashSet<(u16, u8, Window)>,
    /// The seasons it learned from.
    pub seasons: Vec<u16>,
}

impl FlexModel {
    /// Whether a flex has already filled `window` in the week `game` is
    /// played.
    #[must_use]
    pub fn is_settled(&self, window: Window, game: &Game) -> bool {
        self.settled.contains(&(game.season, game.week, window))
    }

    /// The chance a Sunday afternoon game in `week` with `stakes` is
    /// flexed into `window`.
    #[must_use]
    pub fn chance(&self, window: Window, week: u8, stakes: f64) -> f64 {
        let Some(band) = window.band(week) else {
            return 0.0;
        };
        let base = self.base.get(&(window, band)).copied().unwrap_or(0.0);
        (base * self.factor[stakes_bin(stakes)]).min(MAX_CHANCE)
    }

    /// The chance with the stakes factor left out: the base rate.
    #[must_use]
    pub fn base_rate(&self, window: Window, week: u8) -> f64 {
        window
            .band(week)
            .and_then(|band| self.base.get(&(window, band)).copied())
            .unwrap_or(0.0)
    }

    /// The chance a game scheduled in `window` in `week` with `stakes` is
    /// flexed out of it to a Sunday afternoon.
    #[must_use]
    pub fn chance_out(&self, window: Window, week: u8, stakes: f64) -> f64 {
        (self.out_base_rate(window, week) * self.out_factor[stakes_bin(stakes)]).min(MAX_CHANCE)
    }

    /// [`FlexModel::chance_out`] with the stakes factor left out.
    #[must_use]
    pub fn out_base_rate(&self, window: Window, week: u8) -> f64 {
        window
            .band(week)
            .and_then(|band| self.out_base.get(&(window, band)).copied())
            .unwrap_or(0.0)
    }
}

/// The windows `history` says a flex has filled, by season and week. The
/// league has never flexed one window twice in a week (a test checks), so
/// once a flex into it is announced the slot is settled.
#[must_use]
pub fn settled_slots(history: &[Flex]) -> HashSet<(u16, u8, Window)> {
    history
        .iter()
        .map(|flex| (flex.season, flex.week, flex.to))
        .collect()
}

/// Base rates by window and band, then a stakes factor for each bin: the
/// hits seen over those the base rate expects, each with one hit of prior
/// weight so a thin bin stays near 1. `windows` lists the windows each
/// candidate could go to, `hit` whether it went to that one.
fn rates_and_factor(
    used: &[&Candidate],
    windows: impl Fn(&Candidate) -> Vec<Window>,
    hit: impl Fn(&Candidate, Window) -> bool,
) -> (HashMap<(Window, u8), f64>, [f64; 4]) {
    let mut counts: HashMap<(Window, u8), (f64, f64)> = HashMap::new();
    for candidate in used {
        for window in windows(candidate) {
            let Some(band) = window.band(candidate.week) else {
                continue;
            };
            let entry = counts.entry((window, band)).or_default();
            entry.1 += 1.0;
            if hit(candidate, window) {
                entry.0 += 1.0;
            }
        }
    }
    let base: HashMap<(Window, u8), f64> = counts
        .into_iter()
        .map(|(key, (hits, games))| (key, hits / games))
        .collect();
    let mut seen = [0.0; 4];
    let mut expected = [0.0; 4];
    for candidate in used {
        let bin = stakes_bin(candidate.stakes);
        for window in windows(candidate) {
            if let Some(band) = window.band(candidate.week) {
                expected[bin] += base.get(&(window, band)).copied().unwrap_or(0.0);
                if hit(candidate, window) {
                    seen[bin] += 1.0;
                }
            }
        }
    }
    let factor = std::array::from_fn(|bin| (seen[bin] + 1.0) / (expected[bin] + 1.0));
    (base, factor)
}

/// The windows a Sunday afternoon candidate could be flexed into that
/// season, or the one a scheduled night game could be flexed out of.
fn could_go(candidate: &Candidate, out: bool) -> Vec<Window> {
    match (candidate.scheduled, out) {
        (None, false) => Window::ALL
            .into_iter()
            .filter(|window| candidate.season >= window.since())
            .collect(),
        (Some(window), true) if candidate.season >= window.since() => vec![window],
        _ => Vec::new(),
    }
}

/// The network a Sunday afternoon game goes to by the league's rule: CBS
/// when the road team `away` is in the AFC, FOX when it is in the NFC.
#[must_use]
pub fn rule_network(away: &str) -> Option<Outlet> {
    Some(match Team::from_abbr(away)?.conference() {
        Conference::Afc => Outlet::Cbs,
        Conference::Nfc => Outlet::Fox,
    })
}

/// The share of the replaced games of `seasons` that went to the other
/// network than [`rule_network`] says, 0 when none are known.
fn cross_share(history: &[Flex], seasons: &[u16]) -> f64 {
    let (mut cross, mut known) = (0_u32, 0_u32);
    for flex in history.iter().filter(|flex| seasons.contains(&flex.season)) {
        let (Some(id), Some(to)) = (&flex.replaced, flex.replaced_to) else {
            continue;
        };
        let Some(rule) = id.split('_').nth(2).and_then(rule_network) else {
            continue;
        };
        known += 1;
        cross += u32::from(rule != to);
    }
    if known == 0 {
        0.0
    } else {
        f64::from(cross) / f64::from(known)
    }
}

/// Fits the model on `seasons`. Into a window: base rates from the flexes
/// in `history` over the Sunday afternoon `candidates` of those seasons,
/// then a stakes factor for each bin. Out of a window: the same over the
/// candidates scheduled in a night window, from the games each flex
/// replaced. The settled slots come from all of `history`, so a flex
/// announced this season counts before the season is one to learn from.
#[must_use]
pub fn fit(history: &[Flex], candidates: &[Candidate], seasons: &[u16]) -> FlexModel {
    let in_seasons = history.iter().filter(|flex| seasons.contains(&flex.season));
    let flexed: HashMap<&str, Window> = in_seasons
        .clone()
        .map(|flex| (flex.game_id.as_str(), flex.to))
        .collect();
    let replaced: HashSet<&str> = in_seasons
        .filter_map(|flex| flex.replaced.as_deref())
        .collect();
    let used: Vec<&Candidate> = candidates
        .iter()
        .filter(|candidate| seasons.contains(&candidate.season))
        .collect();
    let (base, factor) = rates_and_factor(
        &used,
        |candidate| could_go(candidate, false),
        |candidate, window| flexed.get(candidate.game_id.as_str()) == Some(&window),
    );
    let (out_base, out_factor) = rates_and_factor(
        &used,
        |candidate| could_go(candidate, true),
        |candidate, _| replaced.contains(candidate.game_id.as_str()),
    );
    FlexModel {
        base,
        factor,
        out_base,
        out_factor,
        out_cross: cross_share(history, seasons),
        cross: CrossModel::default(),
        settled: settled_slots(history),
        seasons: seasons.to_vec(),
    }
}

/// Brier scores on held-out seasons.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HeldOut {
    /// How many (game, window) chances were scored.
    pub scored: usize,
    /// The model's Brier score.
    pub model: f64,
    /// The Brier score of the base rate alone, from the same fit.
    pub base_rate: f64,
}

/// Brier scores on held-out seasons, into night windows and out of them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HeldOutScores {
    /// Sunday afternoon games and the windows they could go to.
    pub into: HeldOut,
    /// Night games and the window they could leave.
    pub out: HeldOut,
}

#[derive(Default)]
struct Sums {
    scored: usize,
    model: f64,
    base: f64,
}

impl Sums {
    fn add(&mut self, said: f64, base: f64, happened: bool) {
        let happened = if happened { 1.0 } else { 0.0 };
        self.model += (said - happened) * (said - happened);
        self.base += (base - happened) * (base - happened);
        self.scored += 1;
    }

    fn scores(&self) -> HeldOut {
        let count = f64::from(u32::try_from(self.scored).unwrap_or(u32::MAX)).max(1.0);
        HeldOut {
            scored: self.scored,
            model: self.model / count,
            base_rate: self.base / count,
        }
    }
}

/// Scores each of `seasons` after the first two with a model fitted on the
/// seasons before it, as `docs/elo-tuning.md` checks Elo: every candidate
/// and window it could go to (or leave), against whether it did.
#[must_use]
pub fn held_out(history: &[Flex], candidates: &[Candidate], seasons: &[u16]) -> HeldOutScores {
    let flexed: HashMap<&str, Window> = history
        .iter()
        .map(|flex| (flex.game_id.as_str(), flex.to))
        .collect();
    let replaced: HashSet<&str> = history
        .iter()
        .filter_map(|flex| flex.replaced.as_deref())
        .collect();
    let (mut into, mut out) = (Sums::default(), Sums::default());
    for (index, &season) in seasons.iter().enumerate().skip(2) {
        let model = fit(history, candidates, &seasons[..index]);
        for candidate in candidates.iter().filter(|c| c.season == season) {
            let (week, stakes) = (candidate.week, candidate.stakes);
            for window in could_go(candidate, false) {
                if window.band(week).is_some() {
                    into.add(
                        model.chance(window, week, stakes),
                        model.base_rate(window, week),
                        flexed.get(candidate.game_id.as_str()) == Some(&window),
                    );
                }
            }
            for window in could_go(candidate, true) {
                if window.band(week).is_some() {
                    out.add(
                        model.chance_out(window, week, stakes),
                        model.out_base_rate(window, week),
                        replaced.contains(candidate.game_id.as_str()),
                    );
                }
            }
        }
    }
    HeldOutScores {
        into: into.scores(),
        out: out.scores(),
    }
}

/// Every regular-season game of `seasons` in a week some window can be
/// flexed into or out of, with its stakes from `playoff_odds(season,
/// week)`: each team's playoff odds as they stood before that week (the
/// caller runs the simulator). Games are as the schedule ended up, so each
/// flex in `history` is put back where it was scheduled: the flexed game
/// as a Sunday afternoon game, the game it replaced in the night window.
/// Every other game is a Sunday afternoon one, or scheduled in the night
/// window its slot is in ([`Window::of`]).
///
/// # Errors
///
/// What `playoff_odds` returns.
pub fn candidates<E>(
    schedule: &Schedule,
    seasons: &[u16],
    history: &[Flex],
    mut playoff_odds: impl FnMut(u16, u8) -> Result<HashMap<String, f64>, E>,
) -> Result<Vec<Candidate>, E> {
    let first = Window::ALL.iter().map(|w| w.weeks().0).min().unwrap_or(1);
    let last = Window::ALL.iter().map(|w| w.weeks().1).max().unwrap_or(17);
    let flexed: HashSet<&str> = history.iter().map(|flex| flex.game_id.as_str()).collect();
    let replaced: HashMap<&str, Window> = history
        .iter()
        .filter_map(|flex| Some((flex.replaced.as_deref()?, flex.to)))
        .collect();
    let scheduled = |game: &Game| {
        if flexed.contains(game.id.as_str()) {
            None
        } else if let Some(&window) = replaced.get(game.id.as_str()) {
            Some(window)
        } else {
            Window::of(game)
        }
    };
    let mut all = Vec::new();
    for &year in seasons {
        let Some(season) = schedule.season(year) else {
            continue;
        };
        for week in first..=last {
            if year < FIRST_18_WEEK_SEASON && week == 17 {
                continue;
            }
            let games: Vec<_> = season
                .regular_season()
                .filter(|game| game.week == week && game.game_type == GameType::Regular)
                .filter(|game| {
                    weekday(game.gameday) == Weekday::Sunday
                        || flexed.contains(game.id.as_str())
                        || scheduled(game).is_some()
                })
                .collect();
            if games.is_empty() {
                continue;
            }
            let odds = playoff_odds(year, week.saturating_sub(STAKES_WEEKS_AHEAD).max(1))?;
            let of = |team: &str| odds.get(team).copied().unwrap_or(0.0);
            all.extend(games.into_iter().map(|game| Candidate {
                season: year,
                week,
                game_id: game.id.clone(),
                stakes: of(&game.away_team).min(of(&game.home_team)),
                scheduled: scheduled(game),
            }));
        }
    }
    Ok(all)
}

/// Every team's playoff odds before `week` of `year`, from `simulations`
/// simulated seasons with what was known then ([`Schedule::as_of`]), keyed
/// by nflverse abbreviation. What [`candidates`] needs for past seasons.
///
/// # Errors
///
/// When the schedule has no such week or the simulator fails.
pub fn simulated_playoff_odds(
    schedule: &Schedule,
    year: u16,
    week: u8,
    simulations: u32,
) -> Result<HashMap<String, f64>, Error> {
    let before = schedule.as_of(year, week)?;
    let season = before.latest_season().ok_or(Error::NoSeason { year })?;
    let ratings = market_ratings(&before, EloParams::default());
    let config = SimConfig {
        simulations,
        swings: false,
        ..SimConfig::weekly(year, week)
    };
    let simulation = simulate(&season, &ratings, &config)?;
    Ok(Team::all()
        .map(|team| (team.abbr().to_owned(), simulation.odds(team).playoffs))
        .collect())
}

#[cfg(test)]
#[path = "flex_tests.rs"]
mod tests;
