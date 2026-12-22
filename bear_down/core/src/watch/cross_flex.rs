//! Sunday afternoon cross-flexes: the league switching a game between CBS
//! and FOX after the schedule is out, same day, to balance the two
//! networks' games (`docs/plans/2026-12-cheapest-way-to-watch.md`,
//! "Cross-flexes between CBS and FOX"). An in-market fan
//! whose plan has only one of the two networks that month loses the game
//! or buys a month of the other.
//!
//! The model is a base rate per Sunday afternoon game for each band of
//! weeks, learned from `data/flex/cross.csv` over the seasons
//! `data/flex/seasons.toml` marks complete, and scored on held-out seasons
//! against one flat rate ([`held_out_cross`]).

use std::collections::HashSet;

use serde::Deserialize;

use super::flex::{Candidate, Window};
use super::outlet::Outlet;
use crate::games::Date;

/// The weeks a Sunday afternoon game can be switched: those Sunday night
/// can take a flex (Wikipedia lists none outside them but the last week,
/// whose games are all placed after the week before).
pub const CROSS_WEEKS: (u8, u8) = (5, 17);

/// How many weeks the model looks back: the league changed how it places
/// Sunday afternoon games in 2023 (Wikipedia, "2023 NFL season", "Changes
/// to flexible scheduling rules": most switching now happens when the
/// schedule is made), and in-season switches dropped from about 1 game in
/// 36 a week in 2014 to 2021 to about 1 in 190 since 2022. Learning from
/// the latest seasons only scores better on held-out seasons than all of
/// them (the eval checks).
pub const RECENT_SEASONS: usize = 4;

/// How many games' weight the rate over every season gets beside the
/// recent ones, so a band with no recent switch isn't said to be safe.
pub const PRIOR_GAMES: f64 = 100.0;

/// One switched game, a row of `data/flex/cross.csv`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CrossFlex {
    /// The season.
    pub season: u16,
    /// The week.
    pub week: u8,
    /// The nflverse game id.
    pub game_id: String,
    /// The network it was scheduled on, `CBS` or `FOX`.
    pub from: Outlet,
    /// The network it was switched to, the other one.
    pub to: Outlet,
    /// Where it was found.
    pub source: String,
    /// When the row was last checked, `YYYY-MM-DD`.
    pub checked: String,
}

/// The band of weeks `week` falls in for the base rate (5 to 10, 11 to
/// 17), or `None` when a game can't be switched that week.
#[must_use]
pub fn cross_band(week: u8) -> Option<usize> {
    let (first, last) = CROSS_WEEKS;
    if !(first..=last).contains(&week) {
        return None;
    }
    Some(usize::from(week > 10))
}

/// How many days before the game a switch is announced at the latest.
/// Wikipedia doesn't say; the league announces them with the Sunday night
/// flexes, so this is Sunday night's notice.
#[must_use]
pub fn cross_notice_days(week: u8) -> i64 {
    Window::SundayNight.notice_days(week)
}

/// Parses and checks `cross.csv`: a week a game can be switched, an id for
/// that season and week, CBS to FOX or FOX to CBS, a dated source, and
/// each game once.
///
/// # Errors
///
/// The first problem found, naming the game.
pub fn parse_cross(text: &str) -> Result<Vec<CrossFlex>, String> {
    let mut reader = csv::Reader::from_reader(text.as_bytes());
    let mut rows = Vec::new();
    let mut seen = HashSet::new();
    for row in reader.deserialize::<CrossFlex>() {
        let row = row.map_err(|error| error.to_string())?;
        let id = &row.game_id;
        if !id.starts_with(&format!("{}_{:02}_", row.season, row.week)) {
            return Err(format!("{id}: not season {} week {}", row.season, row.week));
        }
        if cross_band(row.week).is_none() {
            return Err(format!("{id}: week {} can't be switched", row.week));
        }
        if !matches!(
            (row.from, row.to),
            (Outlet::Cbs, Outlet::Fox) | (Outlet::Fox, Outlet::Cbs)
        ) {
            return Err(format!("{id}: must go CBS to FOX or FOX to CBS"));
        }
        if !row.source.starts_with("http") {
            return Err(format!("{id}: no source"));
        }
        row.checked
            .parse::<Date>()
            .map_err(|error| format!("{id}: {error}"))?;
        if !seen.insert(id.clone()) {
            return Err(format!("{id}: listed twice"));
        }
        rows.push(row);
    }
    Ok(rows)
}

/// The fitted model: the share of Sunday afternoon games switched, by band
/// of weeks.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CrossModel {
    /// Weeks 5 to 10, then 11 to 17.
    pub base: [f64; 2],
    /// The seasons it learned from.
    pub seasons: Vec<u16>,
}

impl CrossModel {
    /// The chance a Sunday afternoon game in `week` is switched to the
    /// other network.
    #[must_use]
    pub fn chance(&self, week: u8) -> f64 {
        cross_band(week).map_or(0.0, |band| self.base[band])
    }
}

/// The Sunday afternoon candidates of `seasons`: those not scheduled in a
/// night window.
fn afternoon<'a>(
    candidates: &'a [Candidate],
    seasons: &'a [u16],
) -> impl Iterator<Item = &'a Candidate> {
    candidates.iter().filter(|candidate| {
        candidate.scheduled.is_none()
            && seasons.contains(&candidate.season)
            && cross_band(candidate.week).is_some()
    })
}

/// Fits the model on `seasons`: the share of the Sunday afternoon
/// `candidates` in each band that `cross` lists, over the last
/// [`RECENT_SEASONS`], with [`PRIOR_GAMES`] games at the share over all of
/// them.
#[must_use]
pub fn fit_cross(cross: &[CrossFlex], candidates: &[Candidate], seasons: &[u16]) -> CrossModel {
    let recent = &seasons[seasons.len().saturating_sub(RECENT_SEASONS)..];
    let (all_hits, all_games) = counts(cross, candidates, seasons);
    let (hits, games) = counts(cross, candidates, recent);
    CrossModel {
        base: std::array::from_fn(|band| {
            let prior = f64::from(all_hits[band]) / f64::from(all_games[band].max(1));
            (f64::from(hits[band]) + prior * PRIOR_GAMES) / (f64::from(games[band]) + PRIOR_GAMES)
        }),
        seasons: recent.to_vec(),
    }
}

/// Switched and Sunday afternoon games of `seasons`, by band.
fn counts(cross: &[CrossFlex], candidates: &[Candidate], seasons: &[u16]) -> ([u32; 2], [u32; 2]) {
    let switched: HashSet<&str> = cross.iter().map(|row| row.game_id.as_str()).collect();
    let mut hits = [0_u32; 2];
    let mut games = [0_u32; 2];
    for candidate in afternoon(candidates, seasons) {
        if let Some(band) = cross_band(candidate.week) {
            games[band] += 1;
            if switched.contains(candidate.game_id.as_str()) {
                hits[band] += 1;
            }
        }
    }
    (hits, games)
}

/// Brier scores on held-out seasons for the cross-flex model.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CrossHeldOut {
    /// How many games were scored.
    pub scored: u32,
    /// The model's Brier score ([`fit_cross`], recent seasons by band).
    pub model: f64,
    /// The Brier score of one flat rate from every season before.
    pub flat: f64,
}

/// Scores each of `seasons` after the first two with models fitted on the
/// seasons before it: [`fit_cross`] against one rate over all of them.
#[must_use]
pub fn held_out_cross(
    cross: &[CrossFlex],
    candidates: &[Candidate],
    seasons: &[u16],
) -> CrossHeldOut {
    let switched: HashSet<&str> = cross.iter().map(|row| row.game_id.as_str()).collect();
    let was_switched = |candidate: &Candidate| switched.contains(candidate.game_id.as_str());
    let (mut scored, mut model_sum, mut flat_sum) = (0_u32, 0.0, 0.0);
    for (index, &season) in seasons.iter().enumerate().skip(2) {
        let before = &seasons[..index];
        let model = fit_cross(cross, candidates, before);
        let (mut hits, mut games) = (0_u32, 0_u32);
        for candidate in afternoon(candidates, before) {
            games += 1;
            hits += u32::from(was_switched(candidate));
        }
        let flat = f64::from(hits) / f64::from(games.max(1));
        for candidate in afternoon(candidates, &[season]) {
            let happened = if was_switched(candidate) { 1.0 } else { 0.0 };
            let said = model.chance(candidate.week);
            model_sum += (said - happened) * (said - happened);
            flat_sum += (flat - happened) * (flat - happened);
            scored += 1;
        }
    }
    let count = f64::from(scored.max(1));
    CrossHeldOut {
        scored,
        model: model_sum / count,
        flat: flat_sum / count,
    }
}

#[cfg(test)]
#[path = "cross_flex_tests.rs"]
mod tests;
