//! Builds many teams' guides from one simulation (`docs/retros/2026-12-22-fast-guide-refresh.md`,
//! step 1). The seasons are played once and every team's swings are read
//! from them ([`bear_down_core::simulate_each`]), so all 32 guides cost
//! about as much as one did. Each guide is the same as building it alone.

use anyhow::Context as _;

use bear_down_core::market::market_ratings;
use bear_down_core::{
    EloParams, Schedule, SecondOpinion, Setting, SimConfig, Simulation, Standings, Team,
    second_opinions, simulate_each,
};

use crate::{banner, rooting, week_ahead};

/// Simulates the schedule's latest season once, and again under each
/// second opinion of decision 0017, and builds a guide for each of `teams`,
/// in order.
pub fn build_each(
    schedule: &Schedule,
    simulations: Option<u32>,
    generated_at: &str,
    teams: &[Team],
) -> anyhow::Result<Vec<rooting::Guide>> {
    let season = schedule.latest_season().context("games.csv has no games")?;
    let standings = Standings::from_season(&season)?;
    let (simulated, opinions) = simulate_with_opinions(schedule, None, simulations, teams)?;
    let inputs = crate::inputs::key(schedule, simulations);
    let week_before = week_before(schedule, simulations, teams);
    Ok(simulated
        .iter()
        .enumerate()
        .map(|(index, simulation)| {
            let mut guide = rooting::Guide::new(
                simulation,
                &others(&opinions, index),
                &standings,
                season.latest_played(),
                banner::of(schedule, simulation.focus),
                generated_at.to_string(),
            );
            guide.inputs = Some(inputs.clone());
            guide.simulator = Some(crate::inputs::simulator().to_string());
            guide.played = week_before
                .as_ref()
                .and_then(|simulated| simulated.get(index))
                .map(|before| week_ahead::played(before, &season))
                .unwrap_or_default();
            guide
        })
        .collect())
}

/// Every team's guide for regular-season `week`, which is still to come,
/// from the results so far: the games before it that aren't played yet are
/// simulated like the rest (`crate::ahead`). It has no banner, which is about
/// the latest win, and no finished games.
pub fn build_ahead(
    schedule: &Schedule,
    week: u8,
    simulations: Option<u32>,
    generated_at: &str,
    teams: &[Team],
) -> anyhow::Result<Vec<rooting::Guide>> {
    let season = schedule.latest_season().context("games.csv has no games")?;
    let standings = Standings::from_season(&season)?;
    let (simulated, opinions) = simulate_with_opinions(schedule, Some(week), simulations, teams)?;
    let inputs = crate::inputs::key(schedule, simulations);
    Ok(simulated
        .iter()
        .enumerate()
        .map(|(index, simulation)| {
            let mut guide = rooting::Guide::new(
                simulation,
                &others(&opinions, index),
                &standings,
                season.latest_played(),
                None,
                generated_at.to_string(),
            );
            guide.inputs = Some(inputs.clone());
            guide.simulator = Some(crate::inputs::simulator().to_string());
            guide
        })
        .collect())
}

/// The second opinions' simulations for the team at `index`.
fn others(opinions: &[SecondOpinion], index: usize) -> Vec<(Setting, &Simulation)> {
    opinions
        .iter()
        .filter_map(|opinion| Some((opinion.setting, opinion.simulations.get(index)?)))
        .collect()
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
    let ratings = market_ratings(schedule, EloParams::default());
    let config = config(&season, None, simulations, swings);
    Ok(simulate_each(&season, &ratings, &config, teams)?)
}

/// [`simulate`] with swings on `week`'s games (`None` is the current week), and the same week under every second opinion
/// (`bear_down_core::robust`), so each pick can say whether it is firm.
fn simulate_with_opinions(
    schedule: &Schedule,
    week: Option<u8>,
    simulations: Option<u32>,
    teams: &[Team],
) -> anyhow::Result<(Vec<Simulation>, Vec<SecondOpinion>)> {
    let season = schedule.latest_season().context("games.csv has no games")?;
    let ratings = market_ratings(schedule, EloParams::default());
    let config = config(&season, week, simulations, true);
    Ok((
        simulate_each(&season, &ratings, &config, teams)?,
        second_opinions(&season, &ratings, &config, teams)?,
    ))
}

/// The weekly build's setup for `season`, measuring `week`'s games (`None` is
/// the current week), with `simulations` seasons if
/// given and swings measured if `swings`.
fn config(
    season: &bear_down_core::Season<'_>,
    week: Option<u8>,
    simulations: Option<u32>,
    swings: bool,
) -> SimConfig {
    let current = season.current_week().map_or(0, |week| week.number);
    let mut config = SimConfig::weekly(season.year, week.unwrap_or(current));
    config.week = week;
    config.swings = swings;
    if let Some(simulations) = simulations {
        config.simulations = simulations;
    }
    config
}

/// Every team's swings on the current week as it stood before its first
/// kickoff, so the week ahead can say whether each finished game was good
/// or bad for the team. `None` when no game of the week has finished, or
/// when the simulation fails, which only leaves the finished games out
/// (decision 0018 rule 2).
fn week_before(
    schedule: &Schedule,
    simulations: Option<u32>,
    teams: &[Team],
) -> Option<Vec<Simulation>> {
    let season = schedule.latest_season()?;
    let week = season.current_week()?;
    if !week.games().iter().any(bear_down_core::Game::is_played) {
        return None;
    }
    let before = schedule.as_of(season.year, week.number).ok()?;
    simulate(&before, simulations, teams, true).ok()
}
