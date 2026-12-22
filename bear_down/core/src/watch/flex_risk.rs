//! What flexes could add to one fan's plan (phase 5 of
//! `docs/plans/2026-12-cheapest-way-to-watch.md`, "Into the estimate").
//!
//! Flexes are announced 6 to 21 days ahead and monthly passes can be
//! bought on the day, so a fan can react. The estimate is the cheapest
//! plan for the schedule as it stands plus, for each game and window it
//! could move to, the chance times what reacting would add: the cheapest
//! plan with that one game moved, less the plan. A flex that would save
//! money (out of market, a Sunday Ticket game moving to NBC) counts as
//! adding nothing, so the estimate leans high. Flexes out of Sunday night
//! aren't modeled yet.

use super::calendar::add_days;
use super::cover::FanMarket;
use super::flex::{FlexModel, Window};
use super::offers::Offer;
use super::outlet::{Reach, is_sunday_afternoon, with_local_simulcast};
use super::solver::{Plan, WatchGame, cheapest};
use crate::games::{Date, Game};

/// A game named on the page when its chance of moving is over this.
pub const WARN_ABOVE: f64 = 0.10;

/// One game that could move to a window, and what that would add.
#[derive(Debug, Clone, PartialEq)]
pub struct GameRisk {
    /// The game, as an index into the games passed in.
    pub game: usize,
    /// Where it could go.
    pub window: Window,
    /// The chance it does.
    pub chance: f64,
    /// What reacting to the move would add to the plan, in US cents.
    pub added_cents: u64,
}

/// The plan built to cover the likely flexes up front.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RobustPlan {
    /// The plan; its game indices are into `games`.
    pub plan: Plan,
    /// The games it was solved for: every game, plus each likely flex as
    /// a game of its own on its new day (id ending `@SNF`, `@MNF`, `@TNF`).
    pub games: Vec<WatchGame>,
}

/// The flex risk on one fan's plan.
#[derive(Debug, Clone, PartialEq)]
pub struct FlexRisk {
    /// The expected cost of reacting to flexes, in US cents, rounded.
    pub expected_cents: u64,
    /// Every game and window with a chance and a cost, most likely first.
    pub risks: Vec<GameRisk>,
    /// The plan that covers every flex over [`WARN_ABOVE`] up front, when
    /// it costs more than the plan but at most twice the expected flex
    /// cost more: close enough that certainty may be worth it.
    pub robust: Option<RobustPlan>,
}

/// The day a game in `window` is played, for a Sunday game on `sunday`.
#[must_use]
pub fn moved_date(window: Window, sunday: Date) -> Date {
    match window {
        Window::SundayNight => sunday,
        Window::MondayNight => add_days(sunday, 1),
        Window::ThursdayNight => add_days(sunday, -3),
    }
}

/// `games` with the game at `index` moved into `window`, in date order.
fn moved(games: &[WatchGame], index: usize, window: Window) -> Vec<WatchGame> {
    let mut moved = games.to_vec();
    moved[index] = flexed_copy(&games[index], window);
    moved.sort_by_key(|game| game.date);
    moved
}

fn flexed_copy(game: &WatchGame, window: Window) -> WatchGame {
    WatchGame {
        id: format!("{}@{window}", game.id),
        date: moved_date(window, game.date),
        broadcasts: with_local_simulcast(&[window.outlet()], Reach::National),
    }
}

/// One fan's games and what they can buy: what [`flex_risk`] re-plans with.
#[derive(Debug, Clone, Copy)]
pub struct FanGames<'a> {
    /// The games, in date order.
    pub games: &'a [WatchGame],
    /// Each game's schedule entry, in the same order.
    pub schedule: &'a [&'a Game],
    /// The offers.
    pub offers: &'a [Offer],
    /// The fan's market.
    pub fan: FanMarket,
}

/// The flex risk on `plan`, the cheapest plan for `games` (in date order,
/// each with its schedule entry in `schedule`) for a fan in `fan`'s
/// market. A game can move only from Sunday afternoon, only in a week its
/// window takes flexes, and only while the league's notice period hasn't
/// passed on `today`. `stakes` gives a game's stakes as in
/// [`super::flex::Candidate`].
///
/// # Errors
///
/// When the solver refuses a moved schedule.
pub fn flex_risk(
    model: &FlexModel,
    fan_games: &FanGames,
    plan: &Plan,
    today: Date,
    stakes: impl Fn(&Game) -> f64,
) -> Result<FlexRisk, String> {
    let FanGames {
        games,
        schedule,
        offers,
        fan,
    } = *fan_games;
    let mut risks = Vec::new();
    for (index, (watch_game, game)) in games.iter().zip(schedule).enumerate() {
        if !is_sunday_afternoon(game) || watch_game.broadcasts.is_empty() {
            continue;
        }
        for window in Window::ALL {
            let chance = model.chance(window, game.week, stakes(game));
            let deadline = add_days(game.gameday, -window.notice_days(game.week));
            if chance <= 0.0 || today > deadline {
                continue;
            }
            let after = cheapest(&moved(games, index, window), offers, fan)?;
            risks.push(GameRisk {
                game: index,
                window,
                chance,
                added_cents: after.total_cents.saturating_sub(plan.total_cents),
            });
        }
    }
    risks.sort_by(|a, b| b.chance.total_cmp(&a.chance).then(a.game.cmp(&b.game)));
    let expected: f64 = risks
        .iter()
        .map(|risk| risk.chance * cents(risk.added_cents))
        .sum();
    let expected_cents = whole_cents(expected);
    let robust = robust_plan(games, offers, fan, plan, &risks, expected_cents)?;
    Ok(FlexRisk {
        expected_cents,
        risks,
        robust,
    })
}

fn robust_plan(
    games: &[WatchGame],
    offers: &[Offer],
    fan: FanMarket,
    plan: &Plan,
    risks: &[GameRisk],
    expected_cents: u64,
) -> Result<Option<RobustPlan>, String> {
    let likely: Vec<&GameRisk> = risks
        .iter()
        .filter(|risk| risk.chance > WARN_ABOVE && risk.added_cents > 0)
        .collect();
    if likely.is_empty() {
        return Ok(None);
    }
    let mut all = games.to_vec();
    all.extend(
        likely
            .iter()
            .map(|risk| flexed_copy(&games[risk.game], risk.window)),
    );
    all.sort_by_key(|game| game.date);
    let robust = cheapest(&all, offers, fan)?;
    let extra = robust.total_cents.saturating_sub(plan.total_cents);
    Ok(
        (extra > 0 && extra <= 2 * expected_cents).then_some(RobustPlan {
            plan: robust,
            games: all,
        }),
    )
}

fn cents(value: u64) -> f64 {
    f64::from(u32::try_from(value).unwrap_or(u32::MAX))
}

fn whole_cents(value: f64) -> u64 {
    // Never negative, and far below u32::MAX cents.
    let rounded = value.round().clamp(0.0, f64::from(u32::MAX));
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let whole = rounded as u32;
    u64::from(whole)
}

#[cfg(test)]
#[path = "flex_risk_tests.rs"]
mod tests;
