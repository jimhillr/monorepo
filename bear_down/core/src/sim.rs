//! The Monte Carlo season and playoff simulator, and each game's swing on the
//! Bears' odds.
//!
//! [`simulate`] starts from a season's actual results, plays every remaining
//! regular-season game with the Elo win probability, seeds both conferences
//! with [`Standings::seeds`] and plays the bracket game by game, many times
//! over. Simulated games never tie, and ratings don't move inside a simulated
//! season. Playoff games that were already played keep their real winner,
//! and scheduled ones use their betting line when they have one.
//!
//! For every game left in the current week, regular-season or playoff (the
//! playoff guide in decision 0008), each simulated
//! season is played twice from the same seed, once with each result (common
//! random numbers). Every draw belongs to its game, not to its turn, so a
//! final or a moved line changes only what it touches from one build to the
//! next (decision 0022). That gives the swing on the focus team's playoff and
//! Super Bowl odds and on the NFC North divisional-round goal with little
//! noise, so even a small swing from a far-off game shows. See `docs/decisions/0003-own-monte-carlo-simulator.md`
//! and `docs/decisions/0007-nfc-north-divisional-mode.md`.
//!
//! Each pair is also sorted into a [`Channel`] (how the result reached the
//! focus team) and, when its seeding changed, a [`Cause`], so the playoff
//! and Super Bowl swings split into shares that add up to the whole. A game
//! too close to call (neither clearly a pick nor clearly under
//! [`NEGLIGIBLE_SWING`]) gets more pairs, and a game the relevance pass shows
//! can't reach the focus team isn't simulated at all; [`GameImpact::tier`]
//! sorts the result.
//!
//! [`simulate_each`] measures many focus teams from the same seasons: a pair
//! of seasons doesn't depend on the team, only what is read from it does, so
//! all 32 teams' guides cost about one simulation (`docs/retros/2026-12-22-fast-guide-refresh.md`).

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::elo::{Ratings, win_probability};
use crate::games::Outcome;
use crate::games::{Date, Game, GameType, Kickoff, Season};
use crate::relevance::{Relevance, relevance};
use crate::standings::{Conference, Procedure, Record, Standings, Step, Team, wild_cards};
use crate::{Error, NFC_NORTH};

/// How many seasons a weekly build simulates (decision 0003).
pub const DEFAULT_SIMULATIONS: u32 = 100_000;

/// The "doesn't matter" line on a game's Super Bowl swing: 0.05 percentage
/// points (BEAR-005). A game is negligible only when its swing is below this
/// with confidence.
pub const NEGLIGIBLE_SWING: f64 = 0.0005;

/// The most pairs a game gets, as a multiple of the simulations, while its
/// swing is too close to call (decision 0022).
pub const MAX_PAIR_FACTOR: u32 = 10;

/// How many standard errors a swing must be clear of zero, or of
/// [`NEGLIGIBLE_SWING`], before a game stops getting pairs. More than the two
/// a pick needs, so a pick that just made it isn't lost to the next build's
/// noise.
const SETTLED: f64 = 3.0;

/// Whether `swing` is too close to call and needs more pairs: it isn't
/// clearly a direction yet, nor clearly under [`NEGLIGIBLE_SWING`].
fn too_close_to_call(swing: &Swing) -> bool {
    let (size, margin) = (swing.swing().abs(), SETTLED * swing.std_error);
    size <= margin && size + margin >= NEGLIGIBLE_SWING
}

/// How much a game matters for one goal, from its swing and whether it can
/// reach the focus team at all.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tier {
    /// The swing is at least [`NEGLIGIBLE_SWING`], with confidence.
    Matters,
    /// Neither clearly above nor clearly below the line: a small effect.
    Small,
    /// Below [`NEGLIGIBLE_SWING`] with confidence: doesn't matter.
    Negligible,
    /// The game can't reach the focus team in any season.
    None,
}

impl Tier {
    /// The tier's name in `rooting.json`: `matters`, `small`, `negligible`
    /// or `none`.
    pub fn name(self) -> &'static str {
        match self {
            Tier::Matters => "matters",
            Tier::Small => "small",
            Tier::Negligible => "negligible",
            Tier::None => "none",
        }
    }

    /// The tier with this `rooting.json` name, if any.
    pub fn from_name(name: &str) -> Option<Tier> {
        [Tier::Matters, Tier::Small, Tier::Negligible, Tier::None]
            .into_iter()
            .find(|tier| tier.name() == name)
    }
}

/// The tier of a `swing` with standard error `std_error` against a
/// "doesn't matter" `line`, for a game that can reach the focus team. The
/// CLI uses it with [`NEGLIGIBLE_SWING`]; the page uses it with its A/B
/// arm's line (`docs/plans/2026-11-fan-feedback.md`), so both sort games the
/// same way.
pub fn tier_against(swing: f64, std_error: f64, line: f64) -> Tier {
    let (size, margin) = (swing.abs(), 2.0 * std_error);
    if size + margin < line {
        Tier::Negligible
    } else if size - margin >= line {
        Tier::Matters
    } else {
        Tier::Small
    }
}

/// How a simulation run is set up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SimConfig {
    /// How many seasons to simulate.
    pub simulations: u32,
    /// The random seed. The same seed and input give the same result.
    pub seed: u64,
    /// The team whose odds each game's swing is measured on.
    pub focus: Team,
    /// Whether to measure this week.s games. Off, only every team.s odds
    /// are simulated, which is far quicker: the backtest uses it.
    pub swings: bool,
}

impl SimConfig {
    /// The weekly build's setup for `season`'s week `week`:
    /// [`DEFAULT_SIMULATIONS`] runs, a seed fixed by season and week, and the
    /// Bears as the focus team.
    pub fn weekly(season: u16, week: u8) -> Self {
        SimConfig {
            simulations: DEFAULT_SIMULATIONS,
            seed: (u64::from(season) << 8) | u64::from(week),
            focus: Team::BEARS,
            swings: true,
        }
    }
}

/// The share of simulations in which a team got at least this far.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct TeamOdds {
    /// Made the playoffs.
    pub playoffs: f64,
    /// Reached the divisional round, by a bye or a wild-card win.
    pub divisional_round: f64,
    /// Reached the conference championship game.
    pub conference_game: f64,
    /// Played in the Super Bowl.
    pub super_bowl: f64,
    /// Won the Super Bowl.
    pub champion: f64,
}

/// The odds of one goal if each team wins a game, with the Monte Carlo
/// standard error of their difference.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Swing {
    /// The goal's probability when the home team wins.
    pub if_home_wins: f64,
    /// The goal's probability when the away team wins.
    pub if_away_wins: f64,
    /// The standard error of [`Swing::swing`]. Infinite with no
    /// simulations.
    pub std_error: f64,
}

impl Swing {
    /// How much a home win raises the goal's probability over an away win.
    /// Negative when the away team is the one to root for.
    pub fn swing(&self) -> f64 {
        self.if_home_wins - self.if_away_wins
    }

    /// Whether the swing is bigger than the simulation's noise: more than
    /// two standard errors. Decision 0002 shows the rest as "doesn't matter".
    pub fn matters(&self) -> bool {
        self.swing().abs() > 2.0 * self.std_error
    }

    /// No swing at all, known exactly (no noise).
    fn none() -> Self {
        Swing {
            if_home_wins: 0.0,
            if_away_wins: 0.0,
            std_error: 0.0,
        }
    }

    /// The swing's tier against [`NEGLIGIBLE_SWING`], for a game that can
    /// reach the focus team.
    pub fn tier(&self) -> Tier {
        tier_against(self.swing(), self.std_error, NEGLIGIBLE_SWING)
    }

    /// Builds a swing from `runs` paired seasons: how often the goal
    /// happened with a home win and with an away win, and how many pairs
    /// reached it only with a home win or only with an away win. The
    /// standard error is that of the mean paired difference.
    fn from_pairs(home: u32, away: u32, home_only: u32, away_only: u32, runs: u32) -> Self {
        if runs == 0 {
            return Swing {
                if_home_wins: 0.0,
                if_away_wins: 0.0,
                std_error: f64::INFINITY,
            };
        }
        let n = f64::from(runs);
        let mean = (f64::from(home_only) - f64::from(away_only)) / n;
        // Each pair's difference is 1, -1 or 0, so its square is 1 exactly
        // when the two results disagree.
        let mean_square = f64::from(home_only + away_only) / n;
        let variance = (mean_square - mean * mean).max(0.0) / n;
        Swing {
            if_home_wins: f64::from(home) / n,
            if_away_wins: f64::from(away) / n,
            std_error: variance.sqrt(),
        }
    }
}

/// One remaining game this week and how its result moves the goals.
#[derive(Debug, Clone, PartialEq)]
pub struct GameImpact {
    /// The nflverse game id.
    pub game_id: String,
    /// The day the game is played.
    pub gameday: Date,
    /// The kickoff time, US Eastern, if nflverse lists one.
    pub gametime: Option<Kickoff>,
    /// The home team.
    pub home: Team,
    /// The away team.
    pub away: Team,
    /// The model's chance that the home team wins.
    pub home_win_probability: f64,
    /// Whether that chance comes from the betting line (`true`) or from Elo
    /// ratings, for games without a line (BEAR-007).
    pub from_betting_line: bool,
    /// The swing on the focus team's playoff odds.
    pub playoffs: Swing,
    /// The swing on the focus team's odds of winning the Super Bowl.
    pub champion: Swing,
    /// The swing on the odds that all four NFC North teams reach the
    /// divisional round (decision 0007).
    pub nfc_north: Swing,
    /// The swing on the focus team's odds of winning its division.
    pub division: Swing,
    /// The swing on the focus team's odds of the conference's top seed.
    pub top_seed: Swing,
    /// How the playoff and Super Bowl swings split by channel and cause,
    /// biggest Super Bowl share first. Only pairs whose seasons differ in
    /// some way are counted, so a game that changes nothing has none.
    pub channels: Vec<ChannelImpact>,
    /// How many paired seasons measured this game: the simulations, more
    /// for a game near the "doesn't matter" line, or none for a game that
    /// can't reach the focus team.
    pub pairs: u32,
    /// Which links the game has to the focus team, from the schedule alone.
    pub relevance: Relevance,
}

impl GameImpact {
    /// How much the game matters for `swing`'s goal: [`Tier::None`] when no
    /// link can reach the focus team, otherwise [`Swing::tier`].
    pub fn tier(&self, swing: &Swing) -> Tier {
        if self.relevance.can_matter() {
            swing.tier()
        } else {
            Tier::None
        }
    }

    /// The team to root for to help `swing`'s goal, or `None` when the swing
    /// is within the noise.
    pub fn root_for(&self, swing: &Swing) -> Option<Team> {
        if !swing.matters() {
            None
        } else if swing.swing() > 0.0 {
            Some(self.home)
        } else {
            Some(self.away)
        }
    }
}

/// How one game's result reaches the focus team, read from a pair of
/// seasons that differ only in that game. Each pair is put in the first
/// channel, in this order, where its two seasons differ.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Channel {
    /// The focus team wins its division in one season and not the other.
    DivisionTitle,
    /// The focus team makes the playoffs in one season and not the other,
    /// as a wild card.
    WildCard,
    /// The focus team makes the playoffs in both, with different seeds.
    Seed,
    /// Same seed, but a different field in its conference: who else made
    /// the playoffs, or their seeds.
    PlayoffPath,
    /// Same conference field, but a different champion of the other
    /// conference: the likely Super Bowl opponent.
    SuperBowlOpponent,
    /// The same field and the same other champion, but different winners
    /// in the focus team's bracket: who advances, and so who it could meet,
    /// or whether it advances itself. Only a playoff game is measured this
    /// way; with the same seeds and draws, nothing else changes a bracket.
    Bracket,
    /// Both conferences were seeded the same, but the playoffs went another
    /// way. The draws are the same in both seasons, so this happens only in
    /// the hot simulator, where the result also moved the teams' strengths.
    Chance,
}

impl Channel {
    /// Every channel, in attribution order.
    pub const ALL: [Channel; 7] = [
        Channel::DivisionTitle,
        Channel::WildCard,
        Channel::Seed,
        Channel::PlayoffPath,
        Channel::SuperBowlOpponent,
        Channel::Bracket,
        Channel::Chance,
    ];

    /// Whether the focus team's own seeding differs in this channel, so a
    /// [`Cause`] applies.
    pub fn is_seeding(self) -> bool {
        matches!(
            self,
            Channel::DivisionTitle | Channel::WildCard | Channel::Seed
        )
    }
}

/// Why the focus team's seeding differs between a pair of seasons.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Cause {
    /// A record changed: the focus team's own (its game), or another team
    /// passing it or falling behind it outright.
    Record,
    /// A tiebreaker step: the first tiebreak the focus team was in that went
    /// differently in the two seasons (lost in one and won in the other, or
    /// only needed in one).
    Tiebreaker(Step),
    /// A coin flip decided the tie.
    CoinFlip,
}

/// One goal's share of a game's swing: the paired difference counted only
/// over the pairs in one channel. The shares of all channels add up to the
/// whole swing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Contribution {
    /// The share of the swing, home win minus away win.
    pub swing: f64,
    /// Its standard error.
    pub std_error: f64,
}

impl Contribution {
    fn from_pairs(home_only: u32, away_only: u32, runs: u32) -> Self {
        let swing = Swing::from_pairs(home_only, away_only, home_only, away_only, runs);
        Contribution {
            swing: swing.swing(),
            std_error: swing.std_error,
        }
    }

    /// Whether the share is bigger than its noise: more than two standard
    /// errors.
    pub fn matters(&self) -> bool {
        self.swing.abs() > 2.0 * self.std_error
    }
}

/// One channel's part in a game's swing (plan step 2 in
/// `docs/plans/2026-11-robust-recommendations.md`).
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelImpact {
    /// How the result reaches the focus team.
    pub channel: Channel,
    /// For seeding channels, what decided the seeding; `None` otherwise.
    pub cause: Option<Cause>,
    /// Pairs of seasons in this channel and cause.
    pub pairs: u32,
    /// For seeding channels, the pairs where a home win gave the focus team
    /// the better seeding.
    pub home_better: u32,
    /// For seeding channels, the pairs where an away win did.
    pub away_better: u32,
    /// The share of the playoff-odds swing.
    pub playoffs: Contribution,
    /// The share of the Super Bowl-odds swing.
    pub champion: Contribution,
}

/// The result of a simulation run.
#[derive(Debug, Clone, PartialEq)]
pub struct Simulation {
    /// The season simulated.
    pub season: u16,
    /// The current week: the first with a game left, if any.
    pub week: Option<u8>,
    /// The playoff round the current week is, or `None` in the regular
    /// season and once the season is over.
    pub round: Option<GameType>,
    /// How many seasons were simulated.
    pub simulations: u32,
    /// The team the swings are measured for.
    pub focus: Team,
    /// Every team's odds, indexed by [`Team::index`].
    odds: [TeamOdds; 32],
    /// The share of simulations in which all four NFC North teams reached
    /// the divisional round.
    pub nfc_north: f64,
    /// The current week's remaining games, in schedule order: regular-season
    /// games, or a playoff round's games.
    pub games: Vec<GameImpact>,
}

impl Simulation {
    /// `team`'s odds.
    pub fn odds(&self, team: Team) -> TeamOdds {
        self.odds[team.index()]
    }

    /// The focus team's odds.
    pub fn focus_odds(&self) -> TeamOdds {
        self.odds(self.focus)
    }
}

/// A remaining regular-season game, ready to play.
struct Remaining {
    home: Team,
    away: Team,
    home_win_probability: f64,
    /// For a game without a betting line, the home-field Elo points, so
    /// each simulated season can play it with that season.s drawn ratings.
    /// `None` for a game with a line, whose chance is fixed.
    elo_home_field: Option<f64>,
}

/// A game whose result is turned around to measure it: a regular-season
/// game, by its index in the remaining games, or a playoff game.
#[derive(Clone, Copy, PartialEq)]
enum Fixed {
    Regular(usize),
    Playoff,
}

/// One game left this week that is measured.
struct Tracked<'g> {
    game: &'g Game,
    fixed: Fixed,
    home: Team,
    away: Team,
    home_win_probability: f64,
}

/// One goal's counts over paired seasons that differ only in one game.
#[derive(Default, Clone, Copy)]
struct PairedCounts {
    /// Seasons the goal happened when the home team won the game.
    home: u32,
    /// Seasons the goal happened when the away team won the game.
    away: u32,
    /// Pairs where only the home win reached the goal.
    home_only: u32,
    /// Pairs where only the away win reached the goal.
    away_only: u32,
}

impl PairedCounts {
    fn add(&mut self, home: bool, away: bool) {
        self.home += u32::from(home);
        self.away += u32::from(away);
        self.home_only += u32::from(home && !away);
        self.away_only += u32::from(away && !home);
    }

    fn merge(&mut self, other: PairedCounts) {
        self.home += other.home;
        self.away += other.away;
        self.home_only += other.home_only;
        self.away_only += other.away_only;
    }

    fn swing(self, runs: u32) -> Swing {
        Swing::from_pairs(self.home, self.away, self.home_only, self.away_only, runs)
    }
}

/// How far each team got in one simulated postseason.
#[derive(Default)]
struct Postseason {
    /// The furthest round reached: 0 missed the playoffs, 1 made them,
    /// 2 divisional round, 3 conference game, 4 Super Bowl, 5 champion.
    reached: [u8; 32],
}

/// One simulated season, as far as the measured teams' channels need it.
/// One season serves every measured team: only what is read from it
/// depends on the team.
struct Played {
    postseason: Postseason,
    /// Both conferences' seeds, AFC first.
    seeds: [Vec<Team>; 2],
    /// The final regular-season standings.
    standings: Standings,
    /// The first tiebreaks each measured team was in, in order, indexed by
    /// [`Team::index`]; empty for the teams not measured.
    ties: [FocusTies; 32],
}

/// The tiebreaks one team was in during seeding, in order: each step (`None`
/// for a coin flip) and whether the team survived it. Fixed-size, so the
/// simulator's hot path doesn't allocate; ties past the first few are
/// dropped.
#[derive(Default, Clone, Copy, PartialEq, Eq)]
struct FocusTies {
    events: [(Option<Step>, bool); FocusTies::CAPACITY],
    len: usize,
}

impl FocusTies {
    const CAPACITY: usize = 8;

    fn push(&mut self, step: Option<Step>, survived: bool) {
        if self.len < Self::CAPACITY {
            self.events[self.len] = (step, survived);
            self.len += 1;
        }
    }

    fn events(&self) -> &[(Option<Step>, bool)] {
        &self.events[..self.len]
    }

    /// The step of the first tiebreak that went differently in `self` than
    /// in `other`: one the team lost here and won there, or one that only
    /// happened in one of them. `self`'s event wins when both have one.
    fn first_difference(&self, other: &FocusTies) -> Option<Option<Step>> {
        let (mine, theirs) = (self.events(), other.events());
        let index = (0..mine.len().max(theirs.len()))
            .find(|&index| mine.get(index) != theirs.get(index))?;
        mine.get(index).or(theirs.get(index)).map(|&(step, _)| step)
    }
}

impl Played {
    /// `team`'s seed index, if it made the playoffs.
    fn seed(&self, team: Team) -> Option<usize> {
        self.seeds[team.conference() as usize]
            .iter()
            .position(|&seeded| seeded == team)
    }

    /// `team`'s final regular-season record.
    fn record(&self, team: Team) -> Record {
        self.standings.record(team)
    }

    /// The first tiebreaks `team` was in, in order.
    fn ties(&self, team: Team) -> &FocusTies {
        &self.ties[team.index()]
    }

    /// The champion of `conference`, if the bracket got that far.
    fn conference_champion(&self, conference: Conference) -> Option<Team> {
        self.seeds[conference as usize]
            .iter()
            .copied()
            .find(|team| self.postseason.reached[team.index()] >= SUPER_BOWL)
    }
}

/// The remaining regular-season games of one simulated season, played.
struct Regular {
    /// Whether the home team won, for each remaining game.
    home_won: Vec<bool>,
    standings: Standings,
    /// The teams' strengths at the end, for the playoffs.
    rating: [f64; 32],
}

/// Both conferences' seeds and each measured team's tiebreaks.
struct Seeding {
    seeds: [Vec<Team>; 2],
    ties: [FocusTies; 32],
}

/// One simulated season as its draws fell, with what it takes to play it
/// again with one result turned around.
struct DrawnSeason {
    played: Played,
    /// The teams' drawn strengths before the first game.
    drawn: [f64; 32],
    /// Whether the home team won, for each remaining regular-season game.
    home_won: Vec<bool>,
    /// The teams' strengths in the playoffs.
    rating: [f64; 32],
}

/// Sorts a pair of seasons into a [`Channel`], with a [`Cause`] for the
/// seeding channels and whether the home-win season gave the better seeding.
/// `None` when the two seasons don't differ in any way the focus team sees.
fn classify(home: &Played, away: &Played, focus: Team) -> Option<(Channel, Option<Cause>, bool)> {
    let conference = focus.conference() as usize;
    let (home_seed, away_seed) = (home.seed(focus), away.seed(focus));
    if home_seed != away_seed {
        // A lower seed index is better; missing the playoffs is worst.
        let rank = |seed: Option<usize>| seed.unwrap_or(usize::MAX);
        let home_better = rank(home_seed) < rank(away_seed);
        let (better, worse) = if home_better {
            (home, away)
        } else {
            (away, home)
        };
        let division = |seed: Option<usize>| seed.is_some_and(|seed| seed < 4);
        let channel = if division(home_seed) != division(away_seed) {
            Channel::DivisionTitle
        } else if home_seed.is_none() || away_seed.is_none() {
            Channel::WildCard
        } else {
            Channel::Seed
        };
        let cause = if home.record(focus) != away.record(focus) {
            Cause::Record
        } else {
            match worse.ties(focus).first_difference(better.ties(focus)) {
                Some(Some(step)) => Cause::Tiebreaker(step),
                Some(None) => Cause::CoinFlip,
                None => Cause::Record,
            }
        };
        return Some((channel, Some(cause), home_better));
    }
    if home.seeds[conference] != away.seeds[conference] {
        return Some((Channel::PlayoffPath, None, false));
    }
    let other = Conference::ALL[1 - conference];
    if home.conference_champion(other) != away.conference_champion(other) {
        return Some((Channel::SuperBowlOpponent, None, false));
    }
    // With the same seeds, the same draws and the same other champion, the
    // focus team's bracket only plays out differently when the measured
    // game is one of its playoff games.
    let bracket = |played: &Played| {
        played.seeds[conference]
            .iter()
            .map(|team| played.postseason.reached[team.index()])
            .collect::<Vec<_>>()
    };
    if bracket(home) != bracket(away) {
        return Some((Channel::Bracket, None, false));
    }
    let focus_reached = |played: &Played| played.postseason.reached[focus.index()];
    if focus_reached(home) != focus_reached(away) {
        return Some((Channel::Chance, None, false));
    }
    None
}

/// One channel and cause's counts over a game's pairs.
struct ChannelCounts {
    channel: Channel,
    cause: Option<Cause>,
    pairs: u32,
    home_better: u32,
    away_better: u32,
    playoffs: PairedCounts,
    champion: PairedCounts,
}

const PLAYOFFS: u8 = 1;
const DIVISIONAL: u8 = 2;
const CONFERENCE: u8 = 3;
const SUPER_BOWL: u8 = 4;
const CHAMPION: u8 = 5;

/// Simulates the rest of `season` with `ratings` as set up by `config`.
///
/// Fails for seasons before today's divisions and for unknown teams.
pub fn simulate(
    season: &Season<'_>,
    ratings: &Ratings,
    config: &SimConfig,
) -> Result<Simulation, Error> {
    simulate_each(season, ratings, config, &[config.focus])?
        .pop()
        .ok_or(Error::NoTeams)
}

/// Simulates the rest of `season` once and measures this week's games on
/// each of `teams`: one [`Simulation`] per team, in order, each the same as
/// [`simulate`] gives with that team as `config.focus` (`config.focus`
/// itself is ignored). The seasons are shared, so this costs about as much
/// as one team's run instead of one run per team.
///
/// Fails for seasons before today's divisions, for unknown teams and for an
/// empty `teams`.
pub fn simulate_each(
    season: &Season<'_>,
    ratings: &Ratings,
    config: &SimConfig,
    teams: &[Team],
) -> Result<Vec<Simulation>, Error> {
    if teams.is_empty() {
        return Err(Error::NoTeams);
    }
    let mut measured = [false; 32];
    for team in teams {
        measured[team.index()] = true;
    }
    let base = Standings::from_season(season)?;
    let team = |game: &Game, abbr: &str| {
        Team::from_abbr(abbr).ok_or_else(|| Error::unknown_team(&game.id, abbr))
    };
    let mut remaining = Vec::new();
    for game in season.regular_season().filter(|game| !game.is_played()) {
        remaining.push(Remaining {
            home: team(game, &game.home_team)?,
            away: team(game, &game.away_team)?,
            home_win_probability: game
                .spread_line
                .map(spread_win_probability)
                .unwrap_or_else(|| ratings.home_win_probability(game)),
            elo_home_field: game.spread_line.is_none().then(|| {
                if game.neutral_site {
                    0.0
                } else {
                    ratings.params().home_field
                }
            }),
        });
    }
    let mut played_playoffs = HashMap::new();
    // Scheduled playoff games: the home team and its chance to win, from
    // the betting line when there is one, as for regular-season games.
    let mut scheduled_playoffs = HashMap::new();
    for game in season.playoffs() {
        if let Some(winner) = game.winner() {
            let (home, away) = (team(game, &game.home_team)?, team(game, &game.away_team)?);
            played_playoffs.insert(pair(home, away), team(game, winner)?);
        } else if let (Some(home), Some(away)) = (
            Team::from_abbr(&game.home_team),
            Team::from_abbr(&game.away_team),
        ) {
            let probability = game
                .spread_line
                .map(spread_win_probability)
                .unwrap_or_else(|| ratings.home_win_probability(game));
            scheduled_playoffs.insert(pair(home, away), (home, probability));
        }
    }

    // The current week's games to measure.
    let week = season.current_week();
    let week_number = week.map(|week| week.number);
    let mut tracked = Vec::new();
    for (index, game) in season
        .regular_season()
        .filter(|game| !game.is_played())
        .enumerate()
    {
        if config.swings && Some(game.week) == week_number {
            tracked.push(Tracked {
                game,
                fixed: Fixed::Regular(index),
                home: remaining[index].home,
                away: remaining[index].away,
                home_win_probability: remaining[index].home_win_probability,
            });
        }
    }
    for game in season
        .playoffs()
        .filter(|game| config.swings && !game.is_played() && Some(game.week) == week_number)
    {
        let (home, away) = (team(game, &game.home_team)?, team(game, &game.away_team)?);
        if let Some(&(_, home_win_probability)) = scheduled_playoffs.get(&pair(home, away)) {
            tracked.push(Tracked {
                game,
                fixed: Fixed::Playoff,
                home,
                away,
                home_win_probability,
            });
        }
    }

    let mut rating = [0.0; 32];
    for team in Team::all() {
        rating[team.index()] = ratings.rating(team.abbr());
    }
    let home_field = ratings.params().home_field;
    let bye_rest = ratings.params().bye_rest;
    let rating_sd = ratings.params().rating_sd;
    let hot_k = ratings.params().hot_k;
    let playoff_seeds = wild_cards(season.year) + 4;
    let north: Vec<usize> = NFC_NORTH
        .iter()
        .filter_map(|abbr| Team::from_abbr(abbr))
        .map(Team::index)
        .collect();

    // Plays the remaining regular-season games from `seed`, with teams as
    // strong as `drawn` says, and `forced`'s game given to the other team
    // than the draw did if it names one.
    let play_regular = |seed: u64, drawn: &[f64; 32], flipped: Option<usize>| -> Regular {
        let mut rating = *drawn;
        let mut standings = base.clone();
        let mut home_won = Vec::with_capacity(remaining.len());
        for (index, game) in remaining.iter().enumerate() {
            let probability = match game.elo_home_field {
                Some(home_field) if rating_sd > 0.0 || hot_k > 0.0 => win_probability(
                    rating[game.home.index()] - rating[game.away.index()] + home_field,
                ),
                _ => game.home_win_probability,
            };
            let home_wins =
                (draw(seed, game.home, game.away) < probability) != (flipped == Some(index));
            home_won.push(home_wins);
            let outcome = if home_wins {
                Outcome::HomeWin
            } else {
                Outcome::AwayWin
            };
            standings.add_result(game.home, game.away, outcome);
            if hot_k > 0.0 {
                // The hot simulator: the result says something about how
                // good the teams are, so it moves their drawn strengths for
                // the rest of this season, by K times the surprise.
                let shift = hot_k * (f64::from(u8::from(home_wins)) - probability);
                rating[game.home.index()] += shift;
                rating[game.away.index()] -= shift;
            }
        }
        Regular {
            home_won,
            standings,
            rating,
        }
    };
    // Seeds both conferences after a regular season, with coin flips of
    // their own from `seed`.
    let seed_conferences = |seed: u64, standings: &Standings| -> Seeding {
        let mut rng = Rng::new(seed ^ COIN_STREAM);
        let mut coin = |tied: usize| rng.below(tied);
        let mut ties = [FocusTies::default(); 32];
        let mut trace = |_: Procedure, step: Option<Step>, group: &[Team], kept: &[Team]| {
            for &team in group {
                if measured[team.index()] {
                    ties[team.index()].push(step, kept.contains(&team));
                }
            }
        };
        let seeds = Conference::ALL.map(|conference| {
            standings.seeds_inner(conference, playoff_seeds - 4, &mut coin, &mut trace)
        });
        Seeding { seeds, ties }
    };
    // Plays the playoffs of the season from `seed`, with `forced`'s game
    // given to its home team if `true`, its away team if `false`.
    let play_playoffs = |seed: u64,
                         seeds: &[Vec<Team>; 2],
                         rating: &[f64; 32],
                         forced: Option<(Team, Team, bool)>|
     -> Postseason {
        // Teams with a bye that haven't played yet: their first game, the
        // divisional round, gets `bye_rest` on top of home field.
        let mut rng = Rng::new(seed ^ PLAYOFF_STREAM);
        let mut rested = [false; 32];
        for conference in seeds {
            for team in &conference[..byes(conference).min(conference.len())] {
                rested[team.index()] = true;
            }
        }
        let mut play = |home: Team, away: Team, neutral: bool| {
            // Every game takes one draw, played or not, so each place in the
            // bracket has the same draw in both seasons of a pair, and before
            // and after an earlier round's final.
            let drawn = rng.next_f64();
            let key = pair(home, away);
            let rest = |team: Team| if rested[team.index()] { bye_rest } else { 0.0 };
            let rest_edge = rest(home) - rest(away);
            rested[home.index()] = false;
            rested[away.index()] = false;
            if let Some(&winner) = played_playoffs.get(&key) {
                return winner;
            }
            let (host, probability) = match scheduled_playoffs.get(&key) {
                Some(&(host, probability)) => (host, probability),
                None => {
                    let edge = rating[home.index()] - rating[away.index()]
                        + if neutral { 0.0 } else { home_field }
                        + rest_edge;
                    (home, win_probability(edge))
                }
            };
            if let Some((forced_home, forced_away, home_wins)) = forced
                && pair(forced_home, forced_away) == key
            {
                return if home_wins { forced_home } else { forced_away };
            }
            let guest = if host == home { away } else { home };
            if drawn < probability { host } else { guest }
        };
        play_postseason(seeds, &mut play)
    };
    // Plays one season from `seed` as the draws fall.
    let play_season = |seed: u64| -> DrawnSeason {
        let drawn = drawn_ratings(&rating, rating_sd, seed);
        let regular = play_regular(seed, &drawn, None);
        let Seeding { seeds, ties } = seed_conferences(seed, &regular.standings);
        let postseason = play_playoffs(seed, &seeds, &regular.rating, None);
        DrawnSeason {
            drawn,
            home_won: regular.home_won,
            rating: regular.rating,
            played: Played {
                postseason,
                seeds,
                standings: regular.standings,
                ties,
            },
        }
    };
    // Plays `season` (from `seed`) again with only `tracked`'s result turned
    // around: the same draws everywhere else (common random numbers). Gives
    // who won the game in `season` with it, or `None` when the other result
    // leaves both conferences' seeds as they were, so the two seasons can't differ in anything a team sees.
    let turn_around = |seed: u64, season: &DrawnSeason, tracked: &Tracked<'_>| {
        let (home, away) = (tracked.home, tracked.away);
        let index = match tracked.fixed {
            Fixed::Regular(index) => index,
            Fixed::Playoff => {
                // The winner of a round got further than its loser.
                let reached = &season.played.postseason.reached;
                let home_won = reached[home.index()] > reached[away.index()];
                let postseason = play_playoffs(
                    seed,
                    &season.played.seeds,
                    &season.rating,
                    Some((home, away, !home_won)),
                );
                let played = Played {
                    postseason,
                    seeds: season.played.seeds.clone(),
                    standings: season.played.standings.clone(),
                    ties: season.played.ties,
                };
                return Some((home_won, played));
            }
        };
        let home_won = season.home_won[index];
        let hot = (hot_k > 0.0).then(|| play_regular(seed, &season.drawn, Some(index)));
        let (standings, rating) = match hot {
            Some(regular) => (regular.standings, regular.rating),
            None => {
                let mut standings = season.played.standings.clone();
                standings.turn_around(home, away, home_won);
                (standings, season.rating)
            }
        };
        let Seeding { seeds, ties } = seed_conferences(seed, &standings);
        if hot_k <= 0.0 && seeds == season.played.seeds {
            return None;
        }
        let postseason = play_playoffs(seed, &seeds, &rating, None);
        let played = Played {
            postseason,
            seeds,
            standings,
            ties,
        };
        Some((home_won, played))
    };
    let run_seed =
        |run: u32| Rng::new(config.seed ^ (u64::from(run) << 32 | u64::from(run))).next_u64();

    let runs = config.simulations;
    let pair_cap = runs.saturating_mul(MAX_PAIR_FACTOR);
    let links = teams
        .iter()
        .map(|&focus| relevance(season, &base, focus))
        .collect::<Result<Vec<_>, Error>>()?;
    let mut counts = tracked
        .iter()
        .map(|tracked| {
            teams
                .iter()
                .zip(&links)
                .map(|(&focus, links)| TeamCounts::new(focus, links, tracked))
                .collect::<Result<Vec<_>, Error>>()
        })
        .collect::<Result<Vec<_>, Error>>()?;

    // Each game's swing: every season is played as drawn and once more per
    // game with that game's result turned around, from the same seed (common
    // random numbers). The difference then comes from this game alone, which
    // makes even small swings clear. The season as drawn is one half of
    // every game's pair, and one pair serves every measured team. The seasons
    // run a round of `runs` at a time: the first round also gives every
    // team's odds, and only the games still too close to call for some team
    // go on to the next, up to a cap. Each round is split into batches that
    // run in parallel and are added up in order.
    let play_batch = |counts: &[Vec<TeamCounts>], (from, to): (u32, u32)| -> Batch {
        let mut batch = Batch::new(teams.len(), counts);
        for run in from..to {
            let seed = run_seed(run);
            let season = play_season(seed);
            batch.add_season(&season.played, teams, &north);
            for ((tracked, counts), changes) in tracked.iter().zip(counts).zip(&mut batch.changes) {
                if changes.is_empty() {
                    continue;
                }
                let Some((home_won, other)) = turn_around(seed, &season, tracked) else {
                    continue;
                };
                let (home, away) = if home_won {
                    (&season.played, &other)
                } else {
                    (&other, &season.played)
                };
                for ((counts, changes), drawn) in counts.iter().zip(changes).zip(&batch.drawn) {
                    if counts.open {
                        changes.add(home, away, home_won, drawn, counts.focus, &north);
                    }
                }
            }
        }
        batch
    };
    let mut reached_counts = [[0u32; 6]; 32];
    let mut nfc_north_count = 0u32;
    let mut start = 0;
    while start < pair_cap && (start == 0 || counts.iter().flatten().any(|counts| counts.open)) {
        let end = start.saturating_add(runs).min(pair_cap);
        let batches: Vec<(u32, u32)> = (start..end)
            .step_by(BATCH as usize)
            .map(|from| (from, from.saturating_add(BATCH).min(end)))
            .collect();
        for batch in map_in_parallel(&batches, |&range| play_batch(&counts, range)) {
            if start == 0 {
                for (total, counts) in reached_counts.iter_mut().zip(&batch.reached) {
                    for (total, count) in total.iter_mut().zip(counts) {
                        *total += count;
                    }
                }
                nfc_north_count += batch.nfc_north;
            }
            for (counts, changes) in counts.iter_mut().zip(batch.changes) {
                for ((counts, changes), goals) in counts.iter_mut().zip(changes).zip(&batch.goals) {
                    if counts.open {
                        counts.merge(changes, goals);
                    }
                }
            }
        }
        for counts in counts.iter_mut().flatten().filter(|counts| counts.open) {
            counts.done = end;
            counts.open = too_close_to_call(&counts.pairs[1].swing(end));
        }
        start = end;
    }
    let mut games: Vec<Vec<GameImpact>> = vec![Vec::new(); teams.len()];
    for (tracked, counts) in tracked.iter().zip(counts) {
        for (games, counts) in games.iter_mut().zip(counts) {
            games.push(counts.impact(tracked));
        }
    }

    let share = |count: u32| {
        if runs == 0 {
            0.0
        } else {
            f64::from(count) / f64::from(runs)
        }
    };
    let odds = reached_counts.map(|counts| TeamOdds {
        playoffs: share(counts[usize::from(PLAYOFFS)]),
        divisional_round: share(counts[usize::from(DIVISIONAL)]),
        conference_game: share(counts[usize::from(CONFERENCE)]),
        super_bowl: share(counts[usize::from(SUPER_BOWL)]),
        champion: share(counts[usize::from(CHAMPION)]),
    });
    let round = week.and_then(|week| {
        week.games()
            .iter()
            .map(|game| game.game_type)
            .find(|game_type| game_type.is_playoff())
    });
    let nfc_north = share(nfc_north_count);
    Ok(teams
        .iter()
        .zip(games)
        .map(|(&focus, games)| Simulation {
            season: season.year,
            week: week_number,
            round,
            simulations: runs,
            focus,
            odds,
            nfc_north,
            games,
        })
        .collect())
}

/// The goals a game's swing on `focus` is measured on: its playoffs, title,
/// division title and top seed, and all four NFC North teams (`north`, by
/// [`Team::index`]) in the divisional round.
fn goals(played: &Played, focus: Team, north: &[usize]) -> [bool; 5] {
    let postseason = &played.postseason;
    let seed = played.seed(focus);
    let reached = postseason.reached[focus.index()];
    let all_north = north
        .iter()
        .all(|&team| postseason.reached[team] >= DIVISIONAL);
    [
        reached >= PLAYOFFS,
        reached >= CHAMPION,
        all_north,
        seed.is_some_and(|seed| seed < 4),
        seed == Some(0),
    ]
}

/// How many seasons one thread plays before it takes the next batch.
const BATCH: u32 = 1_000;

/// What a batch of seasons counted.
struct Batch {
    /// How often each team got at least as far as each round.
    reached: [[u32; 6]; 32],
    /// The seasons in which all four NFC North teams reached the divisional
    /// round.
    nfc_north: u32,
    /// The last season's [`goals`] for each measured team, as drawn.
    drawn: Vec<[bool; 5]>,
    /// How many seasons reached each measured team's goals, as drawn.
    goals: Vec<[u32; 5]>,
    /// For each measured game, what turning it around changed for each
    /// measured team. Empty for a game no team needs more seasons of.
    changes: Vec<Vec<Changes>>,
}

impl Batch {
    /// An empty batch for `teams` teams, measuring the games that are still
    /// open for some team in `counts`.
    fn new(teams: usize, counts: &[Vec<TeamCounts>]) -> Self {
        Batch {
            reached: [[0; 6]; 32],
            nfc_north: 0,
            drawn: vec![[false; 5]; teams],
            goals: vec![[0; 5]; teams],
            changes: counts
                .iter()
                .map(|counts| {
                    if counts.iter().any(|counts| counts.open) {
                        counts.iter().map(|_| Changes::default()).collect()
                    } else {
                        Vec::new()
                    }
                })
                .collect(),
        }
    }

    /// Counts one season as drawn.
    fn add_season(&mut self, played: &Played, teams: &[Team], north: &[usize]) {
        let reached = &played.postseason.reached;
        for (counts, &reached) in self.reached.iter_mut().zip(reached) {
            for round in counts.iter_mut().take(usize::from(reached) + 1) {
                *round += 1;
            }
        }
        self.nfc_north += u32::from(north.iter().all(|&team| reached[team] >= DIVISIONAL));
        for ((drawn, counts), &focus) in self.drawn.iter_mut().zip(&mut self.goals).zip(teams) {
            *drawn = goals(played, focus, north);
            for (count, reached) in counts.iter_mut().zip(*drawn) {
                *count += u32::from(reached);
            }
        }
    }
}

/// What turning one game around changed for one measured team, over the
/// pairs of seasons whose playoffs it changed at all.
#[derive(Default)]
struct Changes {
    /// The goals' counts over those pairs, in [`goals`]' order.
    pairs: [PairedCounts; 5],
    /// How many of those pairs reached each goal in the season as drawn.
    drawn: [u32; 5],
    channels: Vec<ChannelCounts>,
}

impl Changes {
    /// Counts one pair of seasons that differ only in the game. `drawn` is
    /// `focus`'s goals in the season as drawn, which the home team won if
    /// `home_won`.
    fn add(
        &mut self,
        home: &Played,
        away: &Played,
        home_won: bool,
        drawn: &[bool; 5],
        focus: Team,
        north: &[usize],
    ) {
        let other = goals(if home_won { away } else { home }, focus, north);
        let (home_goals, away_goals) = if home_won {
            (*drawn, other)
        } else {
            (other, *drawn)
        };
        for ((counts, home), away) in self.pairs.iter_mut().zip(home_goals).zip(away_goals) {
            counts.add(home, away);
        }
        for (count, &reached) in self.drawn.iter_mut().zip(drawn) {
            *count += u32::from(reached);
        }
        let Some((channel, cause, home_better)) = classify(home, away, focus) else {
            return;
        };
        let counts = channel_counts(&mut self.channels, channel, cause);
        counts.pairs += 1;
        if channel.is_seeding() {
            counts.home_better += u32::from(home_better);
            counts.away_better += u32::from(!home_better);
        }
        counts.playoffs.add(home_goals[0], away_goals[0]);
        counts.champion.add(home_goals[1], away_goals[1]);
    }
}

/// The counts for `channel` and `cause` in `channels`, added when missing.
fn channel_counts(
    channels: &mut Vec<ChannelCounts>,
    channel: Channel,
    cause: Option<Cause>,
) -> &mut ChannelCounts {
    let position = channels
        .iter()
        .position(|counts| counts.channel == channel && counts.cause == cause)
        .unwrap_or_else(|| {
            channels.push(ChannelCounts {
                channel,
                cause,
                pairs: 0,
                home_better: 0,
                away_better: 0,
                playoffs: PairedCounts::default(),
                champion: PairedCounts::default(),
            });
            channels.len() - 1
        });
    &mut channels[position]
}

/// One measured team's counts over one game's pairs of seasons.
struct TeamCounts {
    focus: Team,
    relevance: Relevance,
    /// The goals' counts, in [`goals`]' order.
    pairs: [PairedCounts; 5],
    channels: Vec<ChannelCounts>,
    /// Whether the team needs more pairs: never for a game that can't reach
    /// it, and past the first round only for a close call.
    open: bool,
    /// How many pairs have been counted.
    done: u32,
}

impl TeamCounts {
    /// `focus`'s empty counts for `tracked`, with its link from `links`
    /// (the relevance pass for `focus`).
    fn new(focus: Team, links: &[Relevance], tracked: &Tracked<'_>) -> Result<Self, Error> {
        let relevance = links
            .iter()
            .find(|relevance| relevance.home == tracked.home && relevance.away == tracked.away)
            .cloned()
            .ok_or_else(|| Error::MissingRelevance {
                game: tracked.game.id.clone(),
            })?;
        // A game that can't reach the team in any season can't move its
        // seeding, so its swings are exactly zero.
        let open = relevance.can_matter();
        Ok(TeamCounts {
            focus,
            relevance,
            pairs: [PairedCounts::default(); 5],
            channels: Vec::new(),
            open,
            done: 0,
        })
    }

    /// Adds a batch: the pairs the game changed, and how many of the
    /// batch's seasons reached each goal as drawn (`goals`). A pair it
    /// didn't change reached the same goals both ways.
    fn merge(&mut self, changes: Changes, goals: &[u32; 5]) {
        for (((counts, changed), drawn), goal) in self
            .pairs
            .iter_mut()
            .zip(changes.pairs)
            .zip(changes.drawn)
            .zip(goals)
        {
            let unchanged = goal - drawn;
            counts.merge(changed);
            counts.home += unchanged;
            counts.away += unchanged;
        }
        for changed in changes.channels {
            let counts = channel_counts(&mut self.channels, changed.channel, changed.cause);
            counts.pairs += changed.pairs;
            counts.home_better += changed.home_better;
            counts.away_better += changed.away_better;
            counts.playoffs.merge(changed.playoffs);
            counts.champion.merge(changed.champion);
        }
    }

    /// The game's impact on the team, from the pairs counted.
    fn impact(self, tracked: &Tracked<'_>) -> GameImpact {
        let runs = self.done;
        let exact = |counts: PairedCounts| {
            if runs == 0 {
                Swing::none()
            } else {
                counts.swing(runs)
            }
        };
        let [playoffs, champion, nfc_north, division, top_seed] = self.pairs.map(exact);
        let mut channels: Vec<ChannelImpact> = self
            .channels
            .into_iter()
            .map(|counts| ChannelImpact {
                channel: counts.channel,
                cause: counts.cause,
                pairs: counts.pairs,
                home_better: counts.home_better,
                away_better: counts.away_better,
                playoffs: Contribution::from_pairs(
                    counts.playoffs.home_only,
                    counts.playoffs.away_only,
                    runs,
                ),
                champion: Contribution::from_pairs(
                    counts.champion.home_only,
                    counts.champion.away_only,
                    runs,
                ),
            })
            .collect();
        channels.sort_by(|a, b| {
            b.champion
                .swing
                .abs()
                .total_cmp(&a.champion.swing.abs())
                .then(b.playoffs.swing.abs().total_cmp(&a.playoffs.swing.abs()))
                .then(a.channel.cmp(&b.channel))
                .then(b.pairs.cmp(&a.pairs))
        });
        let game = tracked.game;
        GameImpact {
            game_id: game.id.clone(),
            gameday: game.gameday,
            gametime: game.gametime,
            home: tracked.home,
            away: tracked.away,
            home_win_probability: tracked.home_win_probability,
            from_betting_line: game.spread_line.is_some(),
            playoffs,
            champion,
            nfc_north,
            division,
            top_seed,
            channels,
            pairs: runs,
            relevance: self.relevance,
        }
    }
}

/// `job` applied to every item, in order, on as many threads as the machine
/// has cores (one, without spawning, where it has no threads).
fn map_in_parallel<T: Sync, R: Send>(items: &[T], job: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let threads = std::thread::available_parallelism()
        .map_or(1, usize::from)
        .min(items.len());
    if threads <= 1 {
        return items.iter().map(job).collect();
    }
    let next = AtomicUsize::new(0);
    let mut results: Vec<(usize, R)> = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..threads)
            .map(|_| {
                scope.spawn(|| {
                    let mut mine = Vec::new();
                    loop {
                        let index = next.fetch_add(1, Ordering::Relaxed);
                        let Some(item) = items.get(index) else {
                            break;
                        };
                        mine.push((index, job(item)));
                    }
                    mine
                })
            })
            .collect();
        workers
            .into_iter()
            .flat_map(|worker| {
                worker
                    .join()
                    .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
            })
            .collect()
    });
    results.sort_by_key(|&(index, _)| index);
    results.into_iter().map(|(_, result)| result).collect()
}

/// The divisor that turns a betting line into a win probability, in points.
/// Final margins spread about 13.45 points around the line, but they bunch
/// at 3 and 7 instead of following a bell curve, so that value read
/// favorites too cautiously. 11.5 scored best on 2005 to 2014 and is
/// calibrated on 2015 to 2025 (docs/elo-tuning.md, "Against betting lines").
pub const SPREAD_SIGMA: f64 = 11.5;

/// The home team's chance of winning from the betting line (nflverse
/// `spread_line`: the home team's expected margin, positive when it is
/// favored). Games with a line use it instead of Elo, since the market knows
/// about injuries, rest and form that Elo can't see.
pub fn spread_win_probability(spread: f64) -> f64 {
    spread_win_probability_with(spread, SPREAD_SIGMA)
}

/// [`spread_win_probability`] with another spread of margins around the
/// line than [`SPREAD_SIGMA`], for the backtest to compare values.
pub fn spread_win_probability_with(spread: f64, sigma: f64) -> f64 {
    normal_cdf(spread / sigma)
}

/// The standard normal CDF, from Abramowitz and Stegun 7.1.26 (error under
/// 1.5e-7).
pub(crate) fn normal_cdf(x: f64) -> f64 {
    let z = x.abs() / std::f64::consts::SQRT_2;
    let t = 1.0 / (1.0 + 0.327_591_1 * z);
    let poly = t
        * (0.254_829_592
            + t * (-0.284_496_736
                + t * (1.421_413_741 + t * (-1.453_152_027 + t * 1.061_405_429))));
    let erf = 1.0 - poly * (-z * z).exp();
    if x >= 0.0 {
        0.5 * (1.0 + erf)
    } else {
        0.5 * (1.0 - erf)
    }
}

/// Plays both conferences' brackets and the Super Bowl. `seeds` holds the
/// AFC and NFC seeds, best first. `play(home, away, neutral)` returns the
/// winner of one game.
fn play_postseason(
    seeds: &[Vec<Team>; 2],
    play: &mut impl FnMut(Team, Team, bool) -> Team,
) -> Postseason {
    let mut postseason = Postseason::default();
    let mut champions = Vec::with_capacity(2);
    for conference in seeds {
        for &team in conference {
            postseason.reached[team.index()] = PLAYOFFS;
        }
        let byes = byes(conference);
        let mut alive: Vec<Team> = conference[..byes.min(conference.len())].to_vec();
        alive.extend(play_round(&conference[byes.min(conference.len())..], play));
        // Survivors are re-seeded: keep them in seed order.
        alive.sort_by_key(|team| conference.iter().position(|seeded| seeded == team));
        for &team in &alive {
            postseason.reached[team.index()] = DIVISIONAL;
        }
        for _ in 0..2 {
            let mut winners = play_round(&alive, play);
            winners.sort_by_key(|team| conference.iter().position(|seeded| seeded == team));
            alive = winners;
            for &team in &alive {
                postseason.reached[team.index()] += 1;
            }
        }
        champions.extend(alive);
    }
    if let [afc, nfc] = champions[..] {
        let winner = play(afc, nfc, true);
        postseason.reached[winner.index()] = CHAMPION;
    }
    postseason
}

/// How many of a conference's seeds get a bye: the top seed alone with
/// seven teams; with six, the top two.
fn byes(conference: &[Team]) -> usize {
    if conference.len() >= 7 { 1 } else { 2 }
}

/// Plays one round: the best seed hosts the worst, the second best hosts
/// the second worst, and so on. `teams` is in seed order. Returns the
/// winners in the same order as their games.
fn play_round(teams: &[Team], play: &mut impl FnMut(Team, Team, bool) -> Team) -> Vec<Team> {
    let games = teams.len() / 2;
    (0..games)
        .map(|index| play(teams[index], teams[teams.len() - 1 - index], false))
        .collect()
}

/// One simulated season.s team strengths: each rating plus a draw of how
/// wrong it is, `sd` Elo points wide (decision 0013). The draws come from
/// their own stream of `seed`, so a pair of seasons that differ in one forced
/// game share the same strengths and the same draws for every other game.
fn drawn_ratings(rating: &[f64; 32], sd: f64, seed: u64) -> [f64; 32] {
    let mut drawn = *rating;
    if sd > 0.0 {
        let mut rng = Rng::new(seed ^ RATING_STREAM);
        for rating in &mut drawn {
            *rating += sd * rng.normal();
        }
    }
    drawn
}

/// Mixed into a season.s seed for its rating draws.
const RATING_STREAM: u64 = 0x5DEE_CE66_D1CE_4E5B;

/// Mixed into a season's seed for its coin flips.
const COIN_STREAM: u64 = 0x2545_F491_4F6C_DD1D;

/// Mixed into a season's seed for its playoff games.
const PLAYOFF_STREAM: u64 = 0x6A09_E667_F3BC_C909;

/// The draw in `[0, 1)` that decides `home`'s game against `away` in the
/// season from `seed`. It depends on nothing but those three, never on which
/// games came before it. So a final, a moved line or a changed bracket leaves
/// every other game's draw as it was, and one build's odds differ from the
/// last one's only by what the news changed.
fn draw(seed: u64, home: Team, away: Team) -> f64 {
    let game = 1 + home.index() as u64 * 32 + away.index() as u64;
    Rng::new(seed ^ game.wrapping_mul(0xD6E8_FEB8_6659_FD93)).next_f64()
}

/// An order-free key for two teams' game.
fn pair(a: Team, b: Team) -> (Team, Team) {
    if a < b { (a, b) } else { (b, a) }
}

/// A small, fast, deterministic random number generator (SplitMix64). Its
/// output never changes between builds or dependency versions, so a fixed
/// seed always gives the same page.
#[derive(Debug, Clone)]
pub(crate) struct Rng(u64);

impl Rng {
    pub(crate) fn new(seed: u64) -> Self {
        Rng(seed)
    }

    pub(crate) fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A number in `[0, 1)`.
    pub(crate) fn next_f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }

    /// A draw from the standard normal distribution (Box-Muller).
    pub(crate) fn normal(&mut self) -> f64 {
        let radius = (-2.0 * (1.0 - self.next_f64()).ln()).sqrt();
        radius * (std::f64::consts::TAU * self.next_f64()).cos()
    }

    /// A number in `0..n`. `n` must be at least 1.
    pub(crate) fn below(&mut self, n: usize) -> usize {
        ((u128::from(self.next_u64()) * n as u128) >> 64) as usize
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elo::EloParams;
    use crate::games::{GameType, Schedule, Score};

    /// Every 2002 to 2025 game; see `fixtures/README.md`.
    const SEASONS: &str = include_str!("../fixtures/seasons.csv");

    fn team(abbr: &str) -> Team {
        match Team::from_abbr(abbr) {
            Some(team) => team,
            None => panic!("{abbr} should be a team"),
        }
    }

    fn teams(abbrs: &[&str]) -> Vec<Team> {
        abbrs.iter().map(|abbr| team(abbr)).collect()
    }

    /// The fixture's seasons up to `year`, with `year`'s games changed by
    /// `edit`: return `None` to drop a game, or the game, possibly unplayed.
    fn schedule(year: u16, edit: impl Fn(Game) -> Option<Game>) -> Schedule {
        let full = match Schedule::parse(SEASONS) {
            Ok(schedule) => schedule,
            Err(error) => panic!("seasons fixture should parse: {error}"),
        };
        let games = full
            .games()
            .iter()
            .filter(|game| game.season <= year)
            .cloned()
            .filter_map(|game| {
                if game.season == year {
                    edit(game)
                } else {
                    Some(game)
                }
            })
            .collect();
        Schedule::from_games(games)
    }

    fn run(schedule: &Schedule, year: u16, config: &SimConfig) -> Simulation {
        let Some(season) = schedule.season(year) else {
            panic!("schedule should have {year}");
        };
        let ratings = Ratings::from_schedule(schedule, EloParams::default());
        match simulate(&season, &ratings, config) {
            Ok(simulation) => simulation,
            Err(error) => panic!("{year} should simulate: {error}"),
        }
    }

    fn config(simulations: u32, focus: &str) -> SimConfig {
        SimConfig {
            simulations,
            seed: 7,
            focus: team(focus),
            swings: true,
        }
    }

    fn without_playoffs(game: Game) -> Option<Game> {
        (game.game_type == GameType::Regular).then_some(game)
    }

    /// 2023 with week 18 unplayed and no playoffs.
    fn before_week_18(game: Game) -> Option<Game> {
        let mut game = without_playoffs(game)?;
        if game.week == 18 {
            game.score = None;
        }
        Some(game)
    }

    fn close_to(actual: f64, expected: f64, within: f64) {
        assert!(
            (actual - expected).abs() < within,
            "expected {expected}, got {actual}"
        );
    }

    fn close(actual: f64, expected: f64) {
        assert!(
            (actual - expected).abs() < 1e-9,
            "{actual} should be {expected}"
        );
    }

    #[test]
    fn weekly_config_is_fixed_by_season_and_week() {
        let config = SimConfig::weekly(2026, 12);
        assert_eq!(config.simulations, DEFAULT_SIMULATIONS);
        assert_eq!(config.focus, Team::BEARS);
        assert_eq!(config, SimConfig::weekly(2026, 12));
        assert_ne!(config.seed, SimConfig::weekly(2026, 13).seed);
        assert_ne!(config.seed, SimConfig::weekly(2025, 12).seed);
    }

    #[test]
    fn rng_repeats_for_the_same_seed() {
        let draws = |seed| {
            let mut rng = Rng::new(seed);
            (0..5).map(|_| rng.next_u64()).collect::<Vec<_>>()
        };
        assert_eq!(draws(1), draws(1));
        assert_ne!(draws(1), draws(2));
    }

    #[test]
    fn rng_stays_in_range_and_matches_probabilities() {
        let mut rng = Rng::new(42);
        let mut hits = 0;
        let mut faces = [0; 3];
        for _ in 0..30_000 {
            let x = rng.next_f64();
            assert!((0.0..1.0).contains(&x));
            hits += u32::from(rng.next_f64() < 0.3);
            faces[rng.below(3)] += 1;
        }
        let share = f64::from(hits) / 30_000.0;
        assert!((share - 0.3).abs() < 0.01, "{share}");
        for count in faces {
            assert!((9_500..10_500).contains(&count), "{faces:?}");
        }
    }

    #[test]
    fn a_round_pairs_the_best_seed_with_the_worst() {
        let seeded = teams(&["KC", "BUF", "BAL", "HOU"]);
        let mut games = Vec::new();
        let winners = play_round(&seeded, &mut |home, away, neutral| {
            games.push((home.abbr(), away.abbr(), neutral));
            away
        });
        assert_eq!(games, [("KC", "HOU", false), ("BUF", "BAL", false)]);
        assert_eq!(winners, teams(&["HOU", "BAL"]));
    }

    const AFC: [&str; 7] = ["BAL", "BUF", "KC", "HOU", "CLE", "MIA", "PIT"];
    const NFC: [&str; 7] = ["SF", "DAL", "DET", "TB", "PHI", "LA", "GB"];

    fn reached(postseason: &Postseason, abbrs: &[&str]) -> Vec<u8> {
        abbrs
            .iter()
            .map(|abbr| postseason.reached[team(abbr).index()])
            .collect()
    }

    #[test]
    fn seven_team_bracket_gives_only_the_top_seed_a_bye() {
        let seeds = [teams(&AFC), teams(&NFC)];
        let mut neutral_games = Vec::new();
        let postseason = play_postseason(&seeds, &mut |home, away, neutral| {
            if neutral {
                neutral_games.push((home, away));
            }
            home
        });
        // Home teams always win: the top two seeds meet in each conference
        // game, and the AFC's top seed wins the neutral-site Super Bowl.
        assert_eq!(reached(&postseason, &AFC), [5, 3, 2, 2, 1, 1, 1]);
        assert_eq!(reached(&postseason, &NFC), [4, 3, 2, 2, 1, 1, 1]);
        assert_eq!(neutral_games, [(team("BAL"), team("SF"))]);
        assert_eq!(postseason.reached[team("CHI").index()], 0);
    }

    #[test]
    fn survivors_are_reseeded_each_round() {
        let seeds = [teams(&AFC), teams(&NFC)];
        let mut games = Vec::new();
        let postseason = play_postseason(&seeds, &mut |home, away, neutral| {
            if !neutral && home.conference() == Conference::Nfc {
                games.push((home.abbr(), away.abbr()));
            }
            away
        });
        assert_eq!(
            games,
            [
                // Wild card: 2-7, 3-6, 4-5.
                ("DAL", "GB"),
                ("DET", "LA"),
                ("TB", "PHI"),
                // Divisional: the top seed hosts the lowest seed left.
                ("SF", "GB"),
                ("PHI", "LA"),
                // Conference: the better seed left hosts.
                ("LA", "GB"),
            ]
        );
        assert_eq!(reached(&postseason, &NFC), [2, 1, 1, 1, 2, 3, 5]);
    }

    #[test]
    fn six_team_bracket_gives_the_top_two_seeds_byes() {
        let afc = teams(&["NE", "DEN", "IND", "BAL", "KC", "LAC"]);
        let nfc = teams(&["SEA", "NO", "PHI", "GB", "SF", "CAR"]);
        let postseason = play_postseason(&[afc, nfc], &mut |home, _, _| home);
        assert_eq!(
            reached(&postseason, &["SEA", "NO", "PHI", "GB", "SF", "CAR"]),
            [4, 3, 2, 2, 1, 1]
        );
    }

    #[test]
    fn a_finished_season_keeps_its_real_results() {
        let schedule = schedule(2023, Some);
        let simulation = run(&schedule, 2023, &config(200, "CHI"));
        assert_eq!(simulation.week, None);
        assert!(simulation.games.is_empty());
        let champion = simulation.odds(team("KC"));
        close(champion.champion, 1.0);
        close(simulation.odds(team("SF")).super_bowl, 1.0);
        for abbr in AFC.iter().chain(&NFC) {
            close(simulation.odds(team(abbr)).playoffs, 1.0);
        }
        close(simulation.focus_odds().playoffs, 0.0);
        // 2023's divisional round: GB was the only NFC North team besides DET.
        close(simulation.odds(team("GB")).divisional_round, 1.0);
        close(simulation.nfc_north, 0.0);
    }

    #[test]
    fn a_bye_rests_the_top_seed_for_the_divisional_round() {
        let schedule = schedule(2023, without_playoffs);
        let Some(season) = schedule.season(2023) else {
            panic!("schedule should have 2023");
        };
        let config = SimConfig {
            swings: false,
            ..config(2_000, "CHI")
        };
        let run_rested = |bye_rest| {
            let params = EloParams {
                bye_rest,
                ..EloParams::default()
            };
            let ratings = Ratings::from_schedule(&schedule, params);
            simulate(&season, &ratings, &config)
                .unwrap_or_else(|error| panic!("2023 should simulate: {error}"))
        };
        let (plain, rested) = (run_rested(0.0), run_rested(60.0));
        for abbr in ["BAL", "SF"] {
            let (plain, rested) = (plain.odds(team(abbr)), rested.odds(team(abbr)));
            assert!(
                rested.conference_game > plain.conference_game + 0.03,
                "{abbr}: {plain:?} {rested:?}"
            );
            // Only the first game is rested: the same draws decide the rest.
            close(rested.divisional_round, 1.0);
        }
    }

    #[test]
    fn every_simulated_postseason_is_a_full_bracket() {
        let schedule = schedule(2023, without_playoffs);
        let simulation = run(&schedule, 2023, &config(2_000, "CHI"));
        let total = |field: fn(TeamOdds) -> f64| -> f64 {
            Team::all().map(|team| field(simulation.odds(team))).sum()
        };
        close(total(|odds| odds.playoffs), 14.0);
        close(total(|odds| odds.divisional_round), 8.0);
        close(total(|odds| odds.conference_game), 4.0);
        close(total(|odds| odds.super_bowl), 2.0);
        close(total(|odds| odds.champion), 1.0);
        // Top seeds have the bye.
        close(simulation.odds(team("BAL")).divisional_round, 1.0);
        close(simulation.odds(team("SF")).divisional_round, 1.0);
        for team in Team::all() {
            let odds = simulation.odds(team);
            assert!(odds.playoffs >= odds.divisional_round);
            assert!(odds.divisional_round >= odds.conference_game);
            assert!(odds.conference_game >= odds.super_bowl);
            assert!(odds.super_bowl >= odds.champion);
        }
    }

    /// `schedule`.s season `year` simulated with ratings `sd` Elo points
    /// unsure (decision 0013).
    fn run_unsure(schedule: &Schedule, year: u16, sd: f64, config: &SimConfig) -> Simulation {
        let Some(season) = schedule.season(year) else {
            panic!("schedule should have {year}");
        };
        let params = EloParams {
            rating_sd: sd,
            ..EloParams::default()
        };
        let ratings = Ratings::from_schedule(schedule, params);
        match simulate(&season, &ratings, config) {
            Ok(simulation) => simulation,
            Err(error) => panic!("{year} should simulate: {error}"),
        }
    }

    /// The whole 2023 season still to play, with no betting lines.
    fn before_week_1(game: Game) -> Option<Game> {
        let mut game = without_playoffs(game)?;
        game.score = None;
        game.spread_line = None;
        Some(game)
    }

    #[test]
    fn unsure_ratings_pull_season_odds_toward_the_middle() {
        let schedule = schedule(2023, before_week_1);
        let config = SimConfig {
            swings: false,
            ..config(1500, "CHI")
        };
        let sure = run_unsure(&schedule, 2023, 0.0, &config);
        let unsure = run_unsure(&schedule, 2023, 100.0, &config);
        let playoffs = |simulation: &Simulation| {
            let mut odds: Vec<f64> = Team::all()
                .map(|team| simulation.odds(team).playoffs)
                .collect();
            odds.sort_by(f64::total_cmp);
            odds
        };
        let (sure, unsure) = (playoffs(&sure), playoffs(&unsure));
        // The same 14 places are handed out either way.
        close_to(sure.iter().sum::<f64>(), 14.0, 1e-9);
        close_to(unsure.iter().sum::<f64>(), 14.0, 1e-9);
        // The best team is less of a lock and the worst less of a write-off.
        assert!(unsure[31] < sure[31] - 0.02, "{} {}", unsure[31], sure[31]);
        assert!(unsure[0] > sure[0] + 0.02, "{} {}", unsure[0], sure[0]);
    }

    #[test]
    fn hot_results_pull_season_odds_toward_the_middle() {
        // Each simulated result moves the teams' strengths, so an early
        // stumble can sink the best team: the hot simulator spreads
        // seasons out even with sure ratings.
        let schedule = schedule(2023, before_week_1);
        let Some(season) = schedule.season(2023) else {
            panic!("schedule should have 2023");
        };
        let config = SimConfig {
            swings: false,
            ..config(1500, "CHI")
        };
        let sure = EloParams {
            rating_sd: 0.0,
            ..EloParams::default()
        };
        let ratings = Ratings::from_schedule(&schedule, sure);
        let run = |ratings: &Ratings| match simulate(&season, ratings, &config) {
            Ok(simulation) => {
                let mut odds: Vec<f64> = Team::all()
                    .map(|team| simulation.odds(team).playoffs)
                    .collect();
                odds.sort_by(f64::total_cmp);
                odds
            }
            Err(error) => panic!("2023 should simulate: {error}"),
        };
        let (cold, hot) = (run(&ratings), run(&ratings.with_hot_k(40.0)));
        close_to(hot.iter().sum::<f64>(), 14.0, 1e-9);
        assert!(hot[31] < cold[31] - 0.01, "{} {}", hot[31], cold[31]);
        assert!(hot[0] > cold[0] + 0.01, "{} {}", hot[0], cold[0]);
    }

    #[test]
    fn sure_ratings_match_the_fixed_win_chances() {
        // With no uncertainty every game is played with the chance shown.
        let schedule = schedule(2023, before_week_18);
        let sure = run_unsure(&schedule, 2023, 0.0, &config(300, "GB"));
        let again = run_unsure(&schedule, 2023, 0.0, &config(300, "GB"));
        assert_eq!(sure, again);
        assert_ne!(sure, run_unsure(&schedule, 2023, 100.0, &config(300, "GB")));
    }

    #[test]
    fn a_pair_of_seasons_shares_its_drawn_ratings() {
        // The draws depend on the seed alone, never on a forced game, so
        // paired seasons differ only in that game.
        let rating = [1500.0; 32];
        let drawn = drawn_ratings(&rating, 100.0, 42);
        assert_eq!(drawn, drawn_ratings(&rating, 100.0, 42));
        assert_ne!(drawn, drawn_ratings(&rating, 100.0, 43));
        assert_eq!(rating, drawn_ratings(&rating, 0.0, 42));
        let mean = drawn.iter().sum::<f64>() / 32.0;
        assert!((mean - 1500.0).abs() < 60.0, "{mean}");
        assert!(drawn.iter().any(|rating| (rating - 1500.0).abs() > 100.0));
    }

    #[test]
    fn normal_draws_have_mean_zero_and_spread_one() {
        let mut rng = Rng::new(9);
        let draws: Vec<f64> = (0..20_000).map(|_| rng.normal()).collect();
        let mean = draws.iter().sum::<f64>() / 20_000.0;
        let variance = draws.iter().map(|draw| (draw - mean).powi(2)).sum::<f64>() / 20_000.0;
        assert!(mean.abs() < 0.03, "{mean}");
        assert!((variance - 1.0).abs() < 0.05, "{variance}");
        assert!(draws.iter().all(|draw| draw.is_finite()));
    }

    #[test]
    fn same_seed_same_result() {
        let schedule = schedule(2023, before_week_18);
        let first = run(&schedule, 2023, &config(500, "GB"));
        assert_eq!(first, run(&schedule, 2023, &config(500, "GB")));
        let other = SimConfig {
            seed: 8,
            ..config(500, "GB")
        };
        assert_ne!(first, run(&schedule, 2023, &other));
    }

    /// `simulate_each` for `abbrs` at once, checked against one `simulate`
    /// per team.
    fn each_matches_one_at_a_time(
        schedule: &Schedule,
        year: u16,
        simulations: u32,
        abbrs: &[&str],
    ) {
        let Some(season) = schedule.season(year) else {
            panic!("schedule should have {year}");
        };
        let ratings = Ratings::from_schedule(schedule, EloParams::default());
        let teams = teams(abbrs);
        let together = match simulate_each(&season, &ratings, &config(simulations, "CHI"), &teams) {
            Ok(together) => together,
            Err(error) => panic!("{year} should simulate: {error}"),
        };
        assert_eq!(together.len(), teams.len());
        for (simulation, abbr) in together.iter().zip(abbrs) {
            assert_eq!(
                simulation,
                &run(schedule, year, &config(simulations, abbr)),
                "{abbr}"
            );
        }
    }

    #[test]
    fn one_simulation_for_many_teams_matches_one_per_team() {
        // Week 18 of 2023: contenders, close calls that get more pairs, and
        // the eliminated Panthers, whose games aren't simulated at all.
        each_matches_one_at_a_time(
            &schedule(2023, before_week_18),
            2023,
            1_000,
            &["GB", "CHI", "CAR", "PIT", "SEA", "TB"],
        );
        // A playoff round, with the Bears' own game in it.
        each_matches_one_at_a_time(&as_of(2020, 18), 2020, 500, &["CHI", "NO", "BUF"]);
    }

    #[test]
    fn simulating_for_no_teams_is_an_error() {
        let schedule = schedule(2023, before_week_18);
        let Some(season) = schedule.season(2023) else {
            panic!("schedule should have 2023");
        };
        let ratings = Ratings::from_schedule(&schedule, EloParams::default());
        assert!(matches!(
            simulate_each(&season, &ratings, &config(10, "CHI"), &[]),
            Err(Error::NoTeams)
        ));
    }

    #[test]
    fn measures_each_game_left_this_week() {
        let schedule = schedule(2023, before_week_18);
        let simulation = run(&schedule, 2023, &config(4_000, "GB"));
        assert_eq!(simulation.week, Some(18));
        assert_eq!(simulation.games.len(), 16);
        // 2023 week 18: the Packers clinched by beating the Bears.
        let Some(game) = simulation.games.iter().find(|game| game.home == team("GB")) else {
            panic!("GB should host a week 18 game");
        };
        assert_eq!(game.away, Team::BEARS);
        close(game.playoffs.if_home_wins, 1.0);
        assert!(game.playoffs.if_away_wins < 1.0);
        assert_eq!(game.root_for(&game.playoffs), Some(team("GB")));
        assert!(game.home_win_probability > 0.5);
        // The overall odds sit between the two conditional ones.
        let overall = simulation.focus_odds().playoffs;
        assert!(game.playoffs.if_away_wins <= overall && overall <= 1.0);
    }

    /// The fixture as it stood just before `week` of `year`, playoffs
    /// included.
    fn as_of(year: u16, week: u8) -> Schedule {
        let full = match Schedule::parse(SEASONS) {
            Ok(schedule) => schedule,
            Err(error) => panic!("seasons fixture should parse: {error}"),
        };
        match full.as_of(year, week) {
            Ok(schedule) => schedule,
            Err(error) => panic!("{year} week {week}: {error}"),
        }
    }

    #[test]
    fn measures_each_playoff_game_this_round() {
        // 2020 wild card round: the Bears (No. 7) at the Saints (No. 2).
        let simulation = run(&as_of(2020, 18), 2020, &config(2_000, "CHI"));
        assert_eq!(simulation.round, Some(GameType::WildCard));
        assert_eq!(simulation.games.len(), 6);
        close(simulation.focus_odds().playoffs, 1.0);
        let Some(own) = simulation.games.iter().find(|game| game.home == team("NO")) else {
            panic!("the Saints should host the Bears");
        };
        // Their line was Saints by 11.
        close(own.home_win_probability, spread_win_probability(11.0));
        // A Saints win ends the Bears' season.
        close(own.champion.if_home_wins, 0.0);
        assert!(own.champion.if_away_wins > 0.0);
        assert_eq!(own.root_for(&own.champion), Some(team("CHI")));
        // Already in: no playoff game moves the playoff odds.
        for game in &simulation.games {
            close(game.playoffs.swing(), 0.0);
        }
        // They win it all only when they win this game, so the swing is at
        // least their overall odds.
        assert!(own.champion.swing().abs() >= simulation.focus_odds().champion - 1e-12);
    }

    #[test]
    fn the_regular_season_has_no_round() {
        let schedule = schedule(2023, before_week_18);
        let simulation = run(&schedule, 2023, &config(100, "CHI"));
        assert_eq!(simulation.round, None);
    }

    #[test]
    fn an_eliminated_team_has_no_swings() {
        let schedule = schedule(2023, before_week_18);
        let simulation = run(&schedule, 2023, &config(1_000, "CHI"));
        // The 7-9 Bears were out before week 18.
        close(simulation.focus_odds().playoffs, 0.0);
        for game in &simulation.games {
            close(game.playoffs.swing(), 0.0);
            close(game.champion.swing(), 0.0);
            assert_eq!(game.root_for(&game.playoffs), None);
        }
    }

    #[test]
    fn channel_shares_add_up_to_the_swing() {
        // 2023 before week 18, measured for the Packers, who were in a
        // wild-card race decided by records and tiebreakers.
        let schedule = schedule(2023, before_week_18);
        let simulation = run(&schedule, 2023, &config(2_000, "GB"));
        let mut tiebreakers = 0;
        for game in &simulation.games {
            let sum =
                |share: fn(&ChannelImpact) -> f64| -> f64 { game.channels.iter().map(share).sum() };
            close(sum(|c| c.playoffs.swing), game.playoffs.swing());
            close(sum(|c| c.champion.swing), game.champion.swing());
            for channel in &game.channels {
                assert!(channel.pairs > 0);
                assert!(channel.pairs <= game.pairs);
                assert_eq!(channel.cause.is_some(), channel.channel.is_seeding());
                if channel.channel.is_seeding() {
                    assert_eq!(channel.home_better + channel.away_better, channel.pairs);
                } else {
                    assert_eq!(channel.home_better + channel.away_better, 0);
                }
                tiebreakers += u32::from(matches!(channel.cause, Some(Cause::Tiebreaker(_))));
            }
            // Each channel and cause appears once.
            for (i, a) in game.channels.iter().enumerate() {
                for b in &game.channels[i + 1..] {
                    assert!(a.channel != b.channel || a.cause != b.cause);
                }
            }
        }
        assert!(
            tiebreakers > 0,
            "some seedings should hinge on a tiebreaker"
        );

        // The Packers clinched by beating the Bears: a Packers loss costs
        // them a wild card in many seasons, by record, never by noise alone.
        let Some(game) = simulation.games.iter().find(|game| game.home == team("GB")) else {
            panic!("GB should host a week 18 game");
        };
        let Some(biggest) = game.channels.first() else {
            panic!("GB vs CHI should change something");
        };
        assert_eq!(biggest.channel, Channel::WildCard);
        assert_eq!(biggest.cause, Some(Cause::Record));
        assert_eq!(biggest.away_better, 0);
    }

    #[test]
    fn the_cause_is_the_first_tiebreak_that_went_differently() {
        let ties = |events: &[(Option<Step>, bool)]| {
            let mut ties = FocusTies::default();
            for &(step, survived) in events {
                ties.push(step, survived);
            }
            ties
        };
        let h2h = Some(Step::HeadToHead);
        let sov = Some(Step::StrengthOfVictory);
        // Same first tie, then strength of victory went the other way.
        let worse = ties(&[(h2h, true), (sov, false)]);
        let better = ties(&[(h2h, true), (sov, true)]);
        assert_eq!(worse.first_difference(&better), Some(sov));
        // A tie only the worse season had.
        assert_eq!(
            ties(&[(None, false)]).first_difference(&ties(&[])),
            Some(None)
        );
        // A tie only the better season had.
        assert_eq!(ties(&[]).first_difference(&ties(&[(sov, true)])), Some(sov));
        // The same ties both ways: the records decided it.
        assert_eq!(worse.first_difference(&worse), None);
        // Past the capacity, ties are dropped rather than stored.
        let many = ties(&[(h2h, true); 20]);
        assert_eq!(many.events().len(), FocusTies::CAPACITY);
    }

    #[test]
    fn a_game_that_changes_nothing_has_no_channels() {
        // The 7-9 Bears were out before week 18: no game can reach them.
        let schedule = schedule(2023, before_week_18);
        let simulation = run(&schedule, 2023, &config(500, "CHI"));
        for game in &simulation.games {
            assert!(
                game.channels
                    .iter()
                    .all(|c| c.playoffs.swing == 0.0 && c.champion.swing == 0.0),
                "{}: {:?}",
                game.game_id,
                game.channels
            );
        }
    }

    /// A game with every link open, for hand-built impacts.
    fn open_game(home: &str, away: &str) -> Relevance {
        Relevance {
            home: team(home),
            away: team(away),
            postseason: false,
            focus_alive: true,
            alive: [true, true],
            links: vec![crate::relevance::Link::Race(team(home))],
        }
    }

    #[test]
    fn tiers_follow_the_line_with_confidence() {
        let swing = |home_only: u32, away_only: u32, runs: u32| {
            Swing::from_pairs(home_only, away_only, home_only, away_only, runs)
        };
        // 1 point, clearly above the 0.05-point line.
        assert_eq!(swing(1_000, 0, 100_000).tier(), Tier::Matters);
        // 0.01 points, clearly below it.
        assert_eq!(swing(10, 0, 100_000).tier(), Tier::Negligible);
        assert_eq!(swing(0, 0, 100_000).tier(), Tier::Negligible);
        // 0.05 points from 100,000 pairs: too close to call.
        assert_eq!(swing(50, 0, 100_000).tier(), Tier::Small);
        // Too few pairs to say anything.
        assert_eq!(swing(1, 0, 100).tier(), Tier::Small);
        // The same swing from 10,000 pairs is near the line and gets more;
        // from 100,000 it is already as precise as the plan asks.
        assert!(too_close_to_call(&swing(5, 0, 10_000)));
        assert!(!too_close_to_call(&swing(50, 0, 100_000)));
        assert!(!too_close_to_call(&swing(1_000, 0, 100_000)));
        assert!(!too_close_to_call(&swing(10, 0, 100_000)));
        // A game that can't reach the focus team is in no tier but None,
        // whatever its swing says.
        let mut game = GameImpact {
            game_id: "x".to_owned(),
            gameday: Date {
                year: 2026,
                month: 11,
                day: 26,
            },
            gametime: None,
            home: team("DET"),
            away: team("GB"),
            home_win_probability: 0.5,
            from_betting_line: false,
            playoffs: swing(1_000, 0, 100_000),
            champion: swing(1_000, 0, 100_000),
            nfc_north: Swing::none(),
            division: Swing::none(),
            top_seed: Swing::none(),
            channels: Vec::new(),
            pairs: 100_000,
            relevance: open_game("DET", "GB"),
        };
        assert_eq!(game.tier(&game.champion), Tier::Matters);
        game.relevance.links.clear();
        assert_eq!(game.tier(&game.champion), Tier::None);
    }

    #[test]
    fn a_final_gives_the_odds_the_build_before_it_promised() {
        // With one game of week 18 final, the odds are exactly the ones the
        // build before it gave for that result: every other game keeps its
        // draws. (The ratings are kept too, which a real final also moves.)
        let before = schedule(2023, before_week_18);
        let ratings = Ratings::from_schedule(&before, EloParams::default());
        let config = config(2_000, "GB");
        let build = |schedule: &Schedule| {
            let Some(season) = schedule.season(2023) else {
                panic!("schedule should have 2023");
            };
            match simulate(&season, &ratings, &config) {
                Ok(simulation) => simulation,
                Err(error) => panic!("2023 should simulate: {error}"),
            }
        };
        let promised = build(&before);
        let mut checked = 0;
        for game in &promised.games {
            // The odds come from the first round of seasons only.
            if game.pairs != 2_000 {
                continue;
            }
            for home_wins in [true, false] {
                let after = Schedule::from_games(
                    before
                        .games()
                        .iter()
                        .cloned()
                        .map(|mut played| {
                            if played.id == game.game_id {
                                played.score = Some(Score {
                                    away: if home_wins { 10 } else { 20 },
                                    home: if home_wins { 20 } else { 10 },
                                });
                            }
                            played
                        })
                        .collect(),
                );
                let odds = build(&after).focus_odds();
                let promise = |swing: &Swing| {
                    if home_wins {
                        swing.if_home_wins
                    } else {
                        swing.if_away_wins
                    }
                };
                close(odds.playoffs, promise(&game.playoffs));
                close(odds.champion, promise(&game.champion));
            }
            checked += 1;
        }
        assert!(checked > 0, "some game should be settled in one round");
    }

    #[test]
    fn close_calls_get_more_pairs_and_closed_games_none() {
        let schedule = schedule(2023, before_week_18);
        let simulation = run(&schedule, 2023, &config(2_000, "GB"));
        let cap = 2_000 * MAX_PAIR_FACTOR;
        for game in &simulation.games {
            assert!(game.relevance.can_matter());
            assert!((2_000..=cap).contains(&game.pairs), "{}", game.pairs);
            assert!(game.pairs % 2_000 == 0 || game.pairs == cap);
            // A game stops short of the cap only once it is settled.
            if game.pairs < cap {
                assert!(!too_close_to_call(&game.champion), "{}", game.game_id);
            }
        }
        assert!(
            simulation.games.iter().any(|game| game.pairs > 2_000),
            "some game should be close enough to the line for more pairs"
        );

        // The 2-14 Panthers were out: no game can reach them, so none is
        // simulated and every swing is exactly zero.
        let simulation = run(&schedule, 2023, &config(500, "CAR"));
        for game in &simulation.games {
            assert_eq!(game.pairs, 0);
            assert_eq!(game.champion, Swing::none());
            assert_eq!(game.playoffs, Swing::none());
            assert!(game.channels.is_empty());
            assert_eq!(game.tier(&game.champion), Tier::None);
        }
    }

    #[test]
    fn swing_noise_comes_from_the_pairs() {
        // Every pair agrees: no swing and no noise.
        let none = Swing::from_pairs(50, 50, 0, 0, 100);
        close(none.swing(), 0.0);
        close(none.std_error, 0.0);
        assert!(!none.matters());

        // One pair in a hundred: a small swing, but clearly not noise once
        // there are enough pairs.
        let small = Swing::from_pairs(5_100, 5_000, 100, 0, 10_000);
        close(small.swing(), 0.01);
        assert!(small.matters());

        // Disagreements both ways that cancel out.
        let cancels = Swing::from_pairs(50, 50, 10, 10, 100);
        close(cancels.swing(), 0.0);
        assert!(!cancels.matters());

        let empty = Swing::from_pairs(0, 0, 0, 0, 0);
        assert!(empty.std_error.is_infinite());
        assert!(!empty.matters());
    }

    #[test]
    fn betting_lines_become_win_probabilities() {
        close(spread_win_probability(0.0), 0.5);
        // A 3-point favorite wins about 60% of the time.
        assert!((spread_win_probability(3.0) - 0.603).abs() < 0.002);
        close(
            spread_win_probability(-7.0) + spread_win_probability(7.0),
            1.0,
        );
        assert!(spread_win_probability(14.5) > 0.85);
    }

    #[test]
    fn each_game_says_whether_its_chance_comes_from_the_line() {
        let schedule = schedule(2023, |game| {
            let mut game = before_week_18(game)?;
            game.spread_line = (game.id == "2023_18_CHI_GB").then_some(3.0);
            Some(game)
        });
        let simulation = run(&schedule, 2023, &config(200, "CHI"));
        assert!(!simulation.games.is_empty());
        for game in &simulation.games {
            let lined = game.game_id == "2023_18_CHI_GB";
            assert_eq!(game.from_betting_line, lined, "{}", game.game_id);
            if lined {
                close(game.home_win_probability, spread_win_probability(3.0));
            }
        }
        assert!(simulation.games.iter().any(|game| game.from_betting_line));
    }

    #[test]
    fn root_for_follows_the_sign() {
        let game = GameImpact {
            game_id: "x".to_owned(),
            gameday: Date {
                year: 2026,
                month: 11,
                day: 26,
            },
            gametime: None,
            home: team("DET"),
            away: team("GB"),
            home_win_probability: 0.5,
            from_betting_line: false,
            playoffs: Swing::from_pairs(10, 90, 0, 80, 100),
            champion: Swing::from_pairs(90, 10, 80, 0, 100),
            nfc_north: Swing::from_pairs(1, 1, 0, 0, 100),
            division: Swing::from_pairs(1, 1, 0, 0, 100),
            top_seed: Swing::from_pairs(1, 1, 0, 0, 100),
            channels: Vec::new(),
            pairs: 100,
            relevance: open_game("DET", "GB"),
        };
        assert_eq!(game.root_for(&game.playoffs), Some(team("GB")));
        assert_eq!(game.root_for(&game.champion), Some(team("DET")));
        assert_eq!(game.root_for(&game.nfc_north), None);
    }

    #[test]
    fn rejects_old_seasons_and_unknown_teams() {
        let ratings = Ratings::new(EloParams::default());
        let old = schedule(2023, |mut game| {
            game.season = 2001;
            Some(game)
        });
        let Some(season) = old.season(2001) else {
            panic!("the edited games should be in 2001");
        };
        assert!(simulate(&season, &ratings, &config(1, "CHI")).is_err());

        let schedule = schedule(2023, |mut game| {
            if game.id == "2023_18_CHI_GB" {
                game.away_team = "XYZ".to_owned();
                game.score = None;
            }
            Some(game)
        });
        let Some(season) = schedule.season(2023) else {
            panic!("2023 should be in the fixture");
        };
        let error = simulate(&season, &ratings, &config(1, "CHI"));
        assert!(
            matches!(error, Err(crate::Error::UnknownTeam { ref team, .. }) if team == "XYZ"),
            "{error:?}"
        );
    }

    #[test]
    fn zero_simulations_give_zero_odds() {
        let schedule = schedule(2023, before_week_18);
        let simulation = run(&schedule, 2023, &config(0, "CHI"));
        assert_eq!(simulation.focus_odds(), TeamOdds::default());
        close(simulation.nfc_north, 0.0);
    }
}
