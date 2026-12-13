//! Builds many teams' guides from one simulation (`issues/fast-guide-refresh.md`,
//! step 1). The seasons are played once and every team's swings are read
//! from them ([`bear_down_core::simulate_each`]), so all 32 guides cost
//! about as much as one did. Each guide is the same as building it alone.

use std::collections::BTreeMap;

use anyhow::Context as _;

use bear_down_core::{
    EloParams, Ratings, Schedule, SecondOpinion, SimConfig, Simulation, Standings, Team, TeamOdds,
    second_opinions, simulate_each,
};

use crate::{banner, rooting};

/// Whether a build asks the second opinions of decision 0016.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Opinions {
    /// Run them, so each pick says whether it is firm: the live guides.
    Ask,
    /// Skip them: the archive's past weeks, where they would add about half
    /// again to the slowest part of the data build
    /// (`issues/second-opinions-in-past-weeks.md`).
    Skip,
}

/// Simulates the schedule's latest season once and builds a guide for each
/// of `teams`, in order, with or without second opinions.
pub fn build_each(
    schedule: &Schedule,
    simulations: Option<u32>,
    generated_at: &str,
    teams: &[Team],
    opinions: Opinions,
) -> anyhow::Result<Vec<rooting::Guide>> {
    let season = schedule.latest_season().context("games.csv has no games")?;
    let standings = Standings::from_season(&season)?;
    let (simulated, opinions) = simulate_with_opinions(schedule, simulations, teams, opinions)?;
    let before = Before::new(schedule, simulations, teams)?;
    Ok(simulated
        .iter()
        .enumerate()
        .map(|(index, simulation)| {
            let others: Vec<_> = opinions
                .iter()
                .filter_map(|opinion| Some((opinion.setting, opinion.simulations.get(index)?)))
                .collect();
            let banner = banner::banner(&banner::Context {
                season: &season,
                standings: &standings,
                focus: simulation.focus,
                odds: simulation.odds(simulation.focus),
                odds_before: before.odds(simulation.focus),
            });
            rooting::Guide::new(
                simulation,
                &others,
                &standings,
                season.latest_played(),
                banner,
                generated_at.to_string(),
            )
        })
        .collect())
}

/// Simulates the rest of the schedule's latest season once, measuring each
/// game's swing on each of `teams` when `swings` is on.
fn simulate(
    schedule: &Schedule,
    simulations: Option<u32>,
    teams: &[Team],
    swings: bool,
) -> anyhow::Result<Vec<Simulation>> {
    let season = schedule.latest_season().context("games.csv has no games")?;
    let ratings = Ratings::from_schedule(schedule, EloParams::default());
    let config = config(&season, simulations, swings);
    Ok(simulate_each(&season, &ratings, &config, teams)?)
}

/// [`simulate`] with swings and, when asked, the same week under every
/// second opinion (`bear_down_core::robust`), so each pick can say whether
/// it is firm.
fn simulate_with_opinions(
    schedule: &Schedule,
    simulations: Option<u32>,
    teams: &[Team],
    opinions: Opinions,
) -> anyhow::Result<(Vec<Simulation>, Vec<SecondOpinion>)> {
    let season = schedule.latest_season().context("games.csv has no games")?;
    let ratings = Ratings::from_schedule(schedule, EloParams::default());
    let config = config(&season, simulations, true);
    let simulated = simulate_each(&season, &ratings, &config, teams)?;
    let opinions = match opinions {
        Opinions::Ask => second_opinions(&season, &ratings, &config, teams)?,
        Opinions::Skip => Vec::new(),
    };
    Ok((simulated, opinions))
}

/// The weekly build's setup for `season`, with `simulations` seasons if
/// given and swings measured if `swings`.
fn config(
    season: &bear_down_core::Season<'_>,
    simulations: Option<u32>,
    swings: bool,
) -> SimConfig {
    let week = season.current_week().map_or(0, |week| week.number);
    let mut config = SimConfig::weekly(season.year, week);
    config.swings = swings;
    if let Some(simulations) = simulations {
        config.simulations = simulations;
    }
    config
}

/// Each team's odds just before the week of its latest regular-season game,
/// for the banner's "odds up from" line: one simulation of the schedule as
/// it stood then for each week needed, shared by the teams that need it.
struct Before {
    /// The week each team's line needs, if any.
    weeks: BTreeMap<Team, u8>,
    /// The odds simulated before each of those weeks; `None` when the
    /// simulation failed, which only drops the line.
    simulated: BTreeMap<u8, Option<Simulation>>,
}

impl Before {
    fn new(schedule: &Schedule, simulations: Option<u32>, teams: &[Team]) -> anyhow::Result<Self> {
        let season = schedule.latest_season().context("games.csv has no games")?;
        let weeks: BTreeMap<Team, u8> = teams
            .iter()
            .filter_map(|&team| {
                let game = banner::latest_game(&season, team)?;
                // The banner only follows a regular-season win.
                (game.winner() == Some(team.abbr()) && !game.game_type.is_playoff())
                    .then_some((team, game.week))
            })
            .collect();
        let mut simulated = BTreeMap::new();
        for &week in weeks.values() {
            simulated.entry(week).or_insert_with(|| {
                let before = schedule.as_of(season.year, week).ok()?;
                // Odds don't depend on the team measured, so any team will do.
                simulate(&before, simulations, &[Team::BEARS], false)
                    .ok()?
                    .pop()
            });
        }
        Ok(Before { weeks, simulated })
    }

    /// `team`'s odds before its latest game, if the banner follows it.
    fn odds(&self, team: Team) -> Option<TeamOdds> {
        let week = self.weeks.get(&team)?;
        let simulation = self.simulated.get(week)?.as_ref()?;
        Some(simulation.odds(team))
    }
}
