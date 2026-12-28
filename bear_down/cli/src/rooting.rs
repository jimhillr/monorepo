//! The `rooting.json` the web page reads. The format is described in
//! `docs/rooting-json.md`; change both together.

use bear_down_core::{
    Cause, Channel, Game, GameImpact, GameType, Record, Setting, Simulation, Standings, Swing,
    Team, TeamOdds, flips_under, lean_line,
};
use serde::{Deserialize, Serialize};

use crate::banner::Banner;
use crate::why::{self, Goal};

/// The whole file.
#[derive(Debug, Serialize, Deserialize)]
pub struct Guide {
    /// When the guide was built, as an RFC 3339 UTC timestamp.
    pub generated_at: String,
    /// The season simulated.
    pub season: u16,
    /// The current week (the first with a game left), or `None` once the
    /// season is over.
    pub week: Option<u8>,
    /// The playoff round the current week is: `wild_card`, `divisional`,
    /// `conference` or `super_bowl`. `None` in the regular season.
    pub round: Option<String>,
    /// How many seasons were simulated.
    pub simulations: u32,
    /// The prediction model's version, [`bear_down_core::MODEL_VERSION`].
    /// Missing in older files.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// The inputs key ([`crate::inputs`]): a hash of the schedule, the model,
    /// the simulator's source and the simulation count this guide was
    /// built from. Missing in older files.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inputs: Option<String>,
    /// The first 32 hex digits of the hash of the `bear_down/core` source
    /// this guide was built with ([`crate::inputs::simulator`]), so the
    /// record can tell a simulator change from a new final. Missing in
    /// older files.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub simulator: Option<String>,
    /// The games whose finals this guide took from our live feed, both live
    /// sources agreeing, before nflverse had them (fast-guide-refresh step
    /// 4, decision 0019 point 5). Empty, and left out, for a guide built
    /// only from nflverse.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub provisional: Vec<String>,
    /// How many seasons each second opinion simulated (`flips_under`), or
    /// 0 when none was run. Missing in older files.
    #[serde(default)]
    pub second_opinion_simulations: u32,
    /// The most recent game with a final score, to show how fresh the data is.
    pub latest_game: Option<LatestGame>,
    /// The team the guide is for, as an nflverse abbreviation: `CHI` for
    /// `rooting.json`, any team for `teams/<team>.json`.
    pub team: String,
    /// That team's record and odds.
    pub focus: Focus,
    /// The celebration banner, worked out from the current results: only
    /// when the team's most recent game was a win, otherwise `None`.
    pub banner: Option<Banner>,
    /// The chance all four NFC North teams reach the divisional round.
    pub nfc_north_divisional: f64,
    /// The current week's remaining games, in schedule order.
    pub games: Vec<GameEntry>,
    /// The current week's finished games with the verdicts from before the
    /// week began, for the week ahead (`week_ahead.rs`). Missing when none
    /// has finished, and in older files.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub played: Vec<crate::week_ahead::PlayedEntry>,
    /// The cheapest way to watch the team's remaining games (BEAR-013),
    /// or `None` when no broadcast file covers the season. Missing in older
    /// files.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub watch: Option<crate::watch::Watch>,
    /// What the team has clinched and what it still needs, from results and
    /// tiebreakers alone (BEAR-024). Missing in the playoffs, before
    /// anything is certain or close, and in older files.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clinch: Option<crate::clinch::Clinch>,
    /// The sides of this week's games proven from the axioms of decision
    /// 0027. No page reads it yet. Missing in the playoffs and older files.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proven: Option<crate::proven::Proven>,
}

/// The latest played game.
#[derive(Debug, Serialize, Deserialize)]
pub struct LatestGame {
    pub id: String,
    pub gameday: String,
    pub away: String,
    pub home: String,
    pub away_score: u16,
    pub home_score: u16,
}

/// The focus team's record and odds.
#[derive(Debug, Serialize, Deserialize)]
pub struct Focus {
    pub record: RecordEntry,
    pub odds: Odds,
    /// Games ahead of the best division rival, by record alone (no
    /// tiebreakers): positive is alone in first place, 0 is tied for it,
    /// negative is behind.
    pub division_lead: f64,
    /// That best division rival.
    pub division_rival: String,
}

/// How many games `focus` leads its best division rival by (half a game
/// per tie), and that rival.
fn division_lead(standings: &Standings, focus: Team) -> (f64, Team) {
    let margin = |team: Team| {
        let record = standings.record(team);
        f64::from(record.wins) - f64::from(record.losses)
    };
    let rival = focus
        .division()
        .teams()
        .into_iter()
        .filter(|&team| team != focus)
        .max_by(|&a, &b| margin(a).total_cmp(&margin(b)))
        .unwrap_or(focus);
    ((margin(focus) - margin(rival)) / 2.0, rival)
}

/// A win-loss-tie record.
#[derive(Debug, Serialize, Deserialize)]
pub struct RecordEntry {
    pub wins: u32,
    pub losses: u32,
    pub ties: u32,
}

/// How far a team gets, as shares of the simulations.
#[derive(Debug, Serialize, Deserialize)]
pub struct Odds {
    pub playoffs: f64,
    pub divisional_round: f64,
    pub conference_game: f64,
    pub super_bowl: f64,
    pub champion: f64,
}

/// One remaining game and its swing on each goal.
#[derive(Debug, Serialize, Deserialize)]
pub struct GameEntry {
    pub id: String,
    pub gameday: String,
    /// Kickoff, `HH:MM` in US Eastern time, or `None` when nflverse has none.
    pub gametime: Option<String>,
    pub away: String,
    pub home: String,
    pub home_win_probability: f64,
    /// Where `home_win_probability` comes from: `line` (the betting line) or
    /// `elo` (Elo ratings, for games without a line), BEAR-007.
    pub odds_source: String,
    /// The swing on the team winning the Super Bowl (the default goal).
    pub champion: SwingEntry,
    /// The swing on the team making the playoffs.
    pub playoffs: SwingEntry,
    /// The swing on all four NFC North teams reaching the divisional round.
    pub nfc_north: SwingEntry,
    /// The betting line as the home team's expected margin (negative when
    /// the away team is favored), from nflverse's `spread_line`, for the
    /// week ahead (decision 0018). Missing when there is none, and in
    /// older files.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spread_line: Option<f64>,
    /// Who shows the game (`week_ahead.rs`), or missing when no broadcast
    /// file covers the season, and in older files.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tv: Option<crate::week_ahead::Tv>,
}

/// One goal's odds if each team wins.
#[derive(Debug, Serialize, Deserialize)]
pub struct SwingEntry {
    pub if_home_wins: f64,
    pub if_away_wins: f64,
    /// `if_home_wins - if_away_wins`.
    pub swing: f64,
    /// The standard error of `swing`, so the page can apply its own
    /// "doesn't matter" line with the same rule (`bear_down_core::tier_against`).
    pub std_error: f64,
    /// The team to root for, or `None` for "doesn't matter".
    pub root_for: Option<String>,
    /// Whether the pick is firm: there is one, and its direction held under
    /// every second opinion. A pick that isn't firm is a lean. Missing in
    /// older files, which ran no second opinions.
    #[serde(default)]
    pub firm: bool,
    /// For a swing clear of noise, the second opinions (`elo_only`,
    /// `steadier_teams`, `shakier_teams`) under which it doesn't point the
    /// same way. Empty otherwise, and in older files.
    #[serde(default)]
    pub flips_under: Vec<String>,
    /// How much the game matters: `matters`, `small`, `negligible` or
    /// `none` (it can't reach the team).
    pub tier: String,
    /// The plain-language explanation, never empty: the channels through
    /// which the game reaches the team, or why it doesn't.
    pub why: Vec<String>,
    /// The measured channels behind `why`, biggest first. Empty for the
    /// NFC North goal.
    pub channels: Vec<ChannelEntry>,
}

/// One channel's share of a swing.
#[derive(Debug, Serialize, Deserialize)]
pub struct ChannelEntry {
    /// `division_title`, `wild_card`, `seed`, `playoff_path`, `bracket` or
    /// `super_bowl_opponent`.
    pub channel: String,
    /// For the seeding channels, what decided it: `record`, `coin flip` or a
    /// tiebreaker step such as `strength of victory`. Null otherwise.
    pub cause: Option<String>,
    /// The team whose win this channel favors.
    pub favors: String,
    /// The size of the share, as a probability.
    pub share: f64,
    /// Its standard error.
    pub std_error: f64,
    /// The share of simulated seasons in this channel and cause.
    pub seasons: f64,
}

impl Guide {
    /// Builds the guide from a simulation, the same week simulated under
    /// each second opinion (`others`, none to skip them), the season's
    /// current standings and its latest played game.
    pub fn new(
        simulation: &Simulation,
        others: &[(Setting, &Simulation)],
        standings: &Standings,
        latest: Option<&Game>,
        banner: Option<Banner>,
        generated_at: String,
    ) -> Self {
        let focus = simulation.focus;
        Guide {
            generated_at,
            season: simulation.season,
            week: simulation.week,
            round: simulation.round.and_then(round_name).map(String::from),
            simulations: simulation.simulations,
            model: Some(bear_down_core::MODEL_VERSION.to_string()),
            inputs: None,
            simulator: None,
            provisional: Vec::new(),
            second_opinion_simulations: others.first().map_or(0, |(_, other)| other.simulations),
            latest_game: latest.and_then(LatestGame::new),
            team: team(focus),
            focus: Focus {
                record: record(standings.record(focus)),
                odds: odds(simulation.odds(focus)),
                division_lead: division_lead(standings, focus).0,
                division_rival: team(division_lead(standings, focus).1),
            },
            banner,
            nfc_north_divisional: simulation.nfc_north,
            games: simulation
                .games
                .iter()
                .map(|impact| {
                    let others: Vec<(Setting, &GameImpact)> = others
                        .iter()
                        .filter_map(|&(setting, other)| {
                            Some((setting, same_game(other, &impact.game_id)?))
                        })
                        .collect();
                    GameEntry::new(focus, impact, &others, standings, &|team| {
                        simulation.odds(team).playoffs
                    })
                })
                .collect(),
            played: Vec::new(),
            watch: None,
            clinch: None,
            proven: None,
        }
    }
}

impl LatestGame {
    fn new(game: &Game) -> Option<Self> {
        let score = game.score?;
        Some(LatestGame {
            id: game.id.clone(),
            gameday: game.gameday.to_string(),
            away: game.away_team.clone(),
            home: game.home_team.clone(),
            away_score: score.away,
            home_score: score.home,
        })
    }
}

impl GameEntry {
    /// The entry for one game, `others` being the same game under each
    /// second opinion.
    fn new(
        focus: Team,
        impact: &GameImpact,
        others: &[(Setting, &GameImpact)],
        standings: &Standings,
        playoff_odds: &dyn Fn(Team) -> f64,
    ) -> Self {
        let swing = |swing: &Swing, goal: Goal| {
            let (root, tier) = why::verdict(impact, goal, swing);
            let flips = flips(impact, swing, goal, others);
            let mut why = why::reasons(focus, impact, goal, swing, standings, playoff_odds);
            if root.is_some()
                && let Some(lean) = lean_line(&flips)
            {
                why.insert(0, lean);
            }
            SwingEntry {
                if_home_wins: swing.if_home_wins,
                if_away_wins: swing.if_away_wins,
                swing: swing.swing(),
                std_error: swing.std_error,
                root_for: root.map(team),
                firm: root.is_some() && !others.is_empty() && flips.is_empty(),
                flips_under: flips
                    .iter()
                    .map(|setting| setting.name().to_string())
                    .collect(),
                tier: tier.name().to_string(),
                why,
                channels: why::shown_channels(impact, goal)
                    .into_iter()
                    .filter_map(|channel| {
                        let (share, std_error) = why::share(channel, goal)?;
                        Some(ChannelEntry {
                            channel: channel_name(channel.channel).to_string(),
                            cause: channel.cause.map(cause_name),
                            favors: team(if share > 0.0 {
                                impact.home
                            } else {
                                impact.away
                            }),
                            share: share.abs(),
                            std_error,
                            seasons: if impact.pairs == 0 {
                                0.0
                            } else {
                                f64::from(channel.pairs) / f64::from(impact.pairs)
                            },
                        })
                    })
                    .collect(),
            }
        };
        GameEntry {
            id: impact.game_id.clone(),
            gameday: impact.gameday.to_string(),
            gametime: impact.gametime.map(|kickoff| kickoff.to_string()),
            away: team(impact.away),
            home: team(impact.home),
            home_win_probability: impact.home_win_probability,
            odds_source: if impact.from_betting_line {
                "line".to_string()
            } else {
                "elo".to_string()
            },
            champion: swing(&impact.champion, Goal::Champion),
            playoffs: swing(&impact.playoffs, Goal::Playoffs),
            nfc_north: swing(&impact.nfc_north, Goal::NfcNorth),
            spread_line: None,
            tv: None,
        }
    }
}

/// `simulation`'s game with id `id`, if it measured one.
fn same_game<'s>(simulation: &'s Simulation, id: &str) -> Option<&'s GameImpact> {
    simulation.games.iter().find(|game| game.game_id == id)
}

/// The second opinions under which `swing`, `goal`'s swing in `impact`,
/// doesn't point the same way: none unless it is clear of noise and can
/// reach the team.
fn flips(
    impact: &GameImpact,
    swing: &Swing,
    goal: Goal,
    others: &[(Setting, &GameImpact)],
) -> Vec<Setting> {
    if !impact.relevance.can_matter() || !swing.matters() {
        return Vec::new();
    }
    let others: Vec<(Setting, Swing)> = others
        .iter()
        .map(|&(setting, other)| (setting, *goal.swing(other)))
        .collect();
    flips_under(swing, &others)
}

/// A playoff round's name in `rooting.json`; `None` for the regular season.
pub(crate) fn round_name(round: GameType) -> Option<&'static str> {
    match round {
        GameType::Regular => None,
        GameType::WildCard => Some("wild_card"),
        GameType::Divisional => Some("divisional"),
        GameType::Conference => Some("conference"),
        GameType::SuperBowl => Some("super_bowl"),
    }
}

fn team(team: Team) -> String {
    team.abbr().to_string()
}

fn channel_name(channel: Channel) -> &'static str {
    match channel {
        Channel::DivisionTitle => "division_title",
        Channel::WildCard => "wild_card",
        Channel::Seed => "seed",
        Channel::PlayoffPath => "playoff_path",
        Channel::Bracket => "bracket",
        Channel::SuperBowlOpponent => "super_bowl_opponent",
        Channel::Chance => "chance",
    }
}

fn cause_name(cause: Cause) -> String {
    match cause {
        Cause::Record => "record".to_string(),
        Cause::Tiebreaker(step) => step.name().to_string(),
        Cause::CoinFlip => "coin flip".to_string(),
    }
}

fn record(record: Record) -> RecordEntry {
    RecordEntry {
        wins: record.wins,
        losses: record.losses,
        ties: record.ties,
    }
}

fn odds(odds: TeamOdds) -> Odds {
    Odds {
        playoffs: odds.playoffs,
        divisional_round: odds.divisional_round,
        conference_game: odds.conference_game,
        super_bowl: odds.super_bowl,
        champion: odds.champion,
    }
}
