//! What flexes could do to one fan's plan (phase 5 of
//! `docs/plans/2026-12-cheapest-way-to-watch.md`, "Into the estimate").
//!
//! Flexes are announced 6 to 21 days ahead and monthly passes can be
//! bought on the day, so a fan can react. The estimate is the cheapest
//! plan for the schedule as it stands plus, for each game and window it
//! could move to, the chance times what reacting would add: the cheapest
//! plan with that one game moved, less the plan. A flex that would save
//! money (out of market, a Sunday Ticket game moving to NBC) counts as
//! adding nothing, so the estimate leans high.
//!
//! A game moves two ways: a Sunday afternoon game into a night window, or
//! a night game out of its window to a Sunday afternoon on CBS or FOX, to
//! make room for one. Fans buy only what the plan says (Jim, 2026-12-22:
//! "If a game gets flexed they might lose a game they were counting on
//! watching"), so each move also says whether the plan as bought would
//! still show the game.
//!
//! A Sunday afternoon game can also be switched between CBS and FOX, same
//! day (a cross-flex, [`super::cross_flex`]): an in-market fan whose plan
//! has only one of the two that month loses it or buys the other.

use super::calendar::add_days;
use super::cover::{FanMarket, is_free, shows};
use super::cross_flex::cross_notice_days;
use super::flex::{FlexModel, Window};
use super::offers::{Offer, Period};
use super::outlet::{Broadcast, Outlet, Reach, is_sunday_afternoon, with_local_simulcast};
use super::solver::{Plan, WatchGame, cheapest};
use crate::games::{Date, Game};

/// A game named on the page when its chance of moving is over this: 1 in
/// 20 (Jim, 2026-12-22: a fan lives one season, so an unlikely move that
/// costs a month of a service still matters).
pub const WARN_ABOVE: f64 = 0.05;

/// How a game could move.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Move {
    /// From a Sunday afternoon into a night window.
    Into(Window),
    /// Out of the night window it was scheduled in, to a Sunday afternoon.
    Out(Window),
    /// Switched between CBS and FOX, same Sunday afternoon.
    Cross,
}

impl Move {
    /// The code the CLI writes for it: the window moved into (`SNF`,
    /// `MNF`, `TNF`), `SUN` for a move out to a Sunday afternoon, `SWAP`
    /// for a switch between CBS and FOX.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Move::Into(window) => window.code(),
            Move::Out(_) => "SUN",
            Move::Cross => "SWAP",
        }
    }
}

/// One game that could move, and what that would do to the plan.
#[derive(Debug, Clone, PartialEq)]
pub struct GameRisk {
    /// The game, as an index into the games passed in.
    pub game: usize,
    /// How it would move.
    pub kind: Move,
    /// The outlet it would be on after the move.
    pub outlet: Outlet,
    /// The day it would be played after the move.
    pub date: Date,
    /// The chance it moves.
    pub chance: f64,
    /// What reacting to the move would add to the plan, in US cents.
    pub added_cents: u64,
    /// Whether the plan as bought would no longer show the game.
    pub lost: bool,
}

impl GameRisk {
    /// Whether the page names it: likely enough, and it costs the fan
    /// money or the game.
    #[must_use]
    pub fn worth_a_warning(&self) -> bool {
        self.chance > WARN_ABOVE && (self.added_cents > 0 || self.lost)
    }
}

/// The plan built to cover the likely flexes up front.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RobustPlan {
    /// The plan; its game indices are into `games`.
    pub plan: Plan,
    /// The games it was solved for: every game, plus each likely flex as
    /// a game of its own on its new day (id ending `@` and the move's
    /// [`Move::code`]).
    pub games: Vec<WatchGame>,
}

/// The flex risk on one fan's plan.
#[derive(Debug, Clone, PartialEq)]
pub struct FlexRisk {
    /// The expected cost of reacting to flexes, in US cents, rounded.
    pub expected_cents: u64,
    /// Every game and move with a chance, most likely first.
    pub risks: Vec<GameRisk>,
    /// The plan that covers every flex worth a warning up front, when it
    /// costs more than the plan but at most twice the expected flex cost
    /// more: close enough that certainty may be worth it.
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

/// The Sunday of the week of a game played in `window` on `date`.
#[must_use]
pub fn sunday_of(window: Window, date: Date) -> Date {
    match window {
        Window::SundayNight => date,
        Window::MondayNight => add_days(date, -1),
        Window::ThursdayNight => add_days(date, 3),
    }
}

/// The network a game moved out of a night window goes to by the Sunday
/// afternoon rule: CBS when the road team is in the AFC, FOX when NFC.
/// The league sends some to the other one ([`FlexModel::out_cross`]).
fn afternoon_network(game: &Game) -> Option<Outlet> {
    super::flex::rule_network(&game.away_team)
}

/// `games` with the game at `index` replaced by `copy`, in date order.
fn moved(games: &[WatchGame], index: usize, copy: WatchGame) -> Vec<WatchGame> {
    let mut moved = games.to_vec();
    moved[index] = copy;
    moved.sort_by_key(|game| game.date);
    moved
}

/// The game as it would be after the move.
fn moved_copy(game: &WatchGame, risk: &GameRisk) -> WatchGame {
    let broadcasts = match risk.kind {
        Move::Out(_) | Move::Cross => vec![Broadcast {
            outlet: risk.outlet,
            reach: Reach::Regional,
        }],
        Move::Into(_) => with_local_simulcast(&[risk.outlet], Reach::National),
    };
    WatchGame {
        id: format!("{}@{}", game.id, risk.kind.code()),
        date: risk.date,
        broadcasts,
    }
}

/// Whether `plan`, as bought, shows `game` to a fan in `fan`'s market: a
/// free broadcast, or a subscription running that day whose offer shows
/// one of its broadcasts.
#[must_use]
pub fn plan_shows(plan: &Plan, offers: &[Offer], fan: FanMarket, game: &WatchGame) -> bool {
    if game.broadcasts.iter().any(|&broadcast| is_free(broadcast)) {
        return true;
    }
    plan.subscriptions.iter().any(|subscription| {
        let offer = &offers[subscription.offer];
        let running = subscription.start <= game.date
            && match offer.period {
                Period::Season => true,
                Period::Month => subscription.cancel_by.is_some_and(|last| game.date <= last),
            };
        running
            && game
                .broadcasts
                .iter()
                .any(|&broadcast| shows(offer, broadcast, fan))
    })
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

/// The other one of CBS and FOX, `None` for any other outlet.
fn other_network(outlet: Option<Outlet>) -> Option<Outlet> {
    match outlet? {
        Outlet::Cbs => Some(Outlet::Fox),
        Outlet::Fox => Some(Outlet::Cbs),
        _ => None,
    }
}

/// The CBS or FOX broadcast a Sunday afternoon game is on, if any.
fn afternoon_network_of(game: &WatchGame) -> Option<Outlet> {
    game.broadcasts
        .iter()
        .map(|broadcast| broadcast.outlet)
        .find(|outlet| matches!(outlet, Outlet::Cbs | Outlet::Fox))
}

/// The moves `game` could make, each with its chance, before the cost. None
/// is into or out of a window a flex has already filled that week. A
/// Sunday afternoon game on `on` (CBS or FOX) can also be switched to the
/// other.
fn possible_moves(
    model: &FlexModel,
    game: &Game,
    on: Option<Outlet>,
    index: usize,
    today: Date,
    stakes: f64,
) -> Vec<GameRisk> {
    let risk = |kind, outlet, date, chance| GameRisk {
        game: index,
        kind,
        outlet,
        date,
        chance,
        added_cents: 0,
        lost: false,
    };
    let mut moves = Vec::new();
    if is_sunday_afternoon(game) {
        for window in Window::ALL {
            if model.is_settled(window, game) {
                continue;
            }
            let chance = model.chance(window, game.week, stakes);
            let deadline = add_days(game.gameday, -window.notice_days(game.week));
            if chance > 0.0 && today <= deadline {
                let date = moved_date(window, game.gameday);
                moves.push(risk(Move::Into(window), window.outlet(), date, chance));
            }
        }
        let chance = model.cross.chance(game.week);
        let deadline = add_days(game.gameday, -cross_notice_days(game.week));
        if let (Some(other), true) = (other_network(on), chance > 0.0 && today <= deadline) {
            moves.push(risk(Move::Cross, other, game.gameday, chance));
        }
    } else if let (Some(window), Some(outlet)) = (Window::of(game), afternoon_network(game)) {
        let chance = model.chance_out(window, game.week, stakes);
        let deadline = add_days(game.gameday, -window.notice_days(game.week));
        if chance > 0.0 && today <= deadline && !model.is_settled(window, game) {
            let date = sunday_of(window, game.gameday);
            let other = other_network(Some(outlet)).unwrap_or(Outlet::Cbs);
            for (outlet, share) in [(outlet, 1.0 - model.out_cross), (other, model.out_cross)] {
                if share > 0.0 {
                    moves.push(risk(Move::Out(window), outlet, date, chance * share));
                }
            }
        }
    }
    moves
}

/// The flex risk on `plan`, the cheapest plan for `games` (in date order,
/// each with its schedule entry in `schedule`) for a fan in `fan`'s
/// market. A Sunday afternoon game can move into a night window, and a
/// night game out of its window, only in a week the window takes flexes,
/// and only while the league's notice period hasn't passed on `today` and
/// no flex has filled the window ([`FlexModel::settled`]).
/// `stakes` gives a game's stakes as in [`super::flex::Candidate`].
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
        if watch_game.broadcasts.is_empty() {
            continue;
        }
        let on = afternoon_network_of(watch_game);
        for mut risk in possible_moves(model, game, on, index, today, stakes(game)) {
            let copy = moved_copy(watch_game, &risk);
            risk.lost =
                plan_shows(plan, offers, fan, watch_game) && !plan_shows(plan, offers, fan, &copy);
            let after = cheapest(&moved(games, index, copy), offers, fan)?;
            risk.added_cents = after.total_cents.saturating_sub(plan.total_cents);
            risks.push(risk);
        }
    }
    risks.sort_by(|a, b| b.chance.total_cmp(&a.chance).then(a.game.cmp(&b.game)));
    let expected: f64 = risks
        .iter()
        .map(|risk| risk.chance * cents(risk.added_cents))
        .sum();
    let expected_cents = whole_cents(expected);
    let robust = robust_plan(fan_games, plan, &risks, expected_cents)?;
    Ok(FlexRisk {
        expected_cents,
        risks,
        robust,
    })
}

/// The likely moves that would take a game `plan` shows off it, for a
/// plan that shows fewer games than the fan has ([`super::fewer_games`]).
/// Each says what the cheapest pass that shows the game after its move
/// costs (`added_cents`, "to keep it"), and only moves over [`WARN_ABOVE`]
/// are listed, most likely first. A missed game that moves onto a service
/// the plan has isn't counted.
#[must_use]
pub fn flex_losses(
    model: &FlexModel,
    fan_games: &FanGames,
    plan: &Plan,
    today: Date,
    stakes: impl Fn(&Game) -> f64,
) -> Vec<GameRisk> {
    let FanGames {
        games,
        schedule,
        offers,
        fan,
    } = *fan_games;
    let mut losses = Vec::new();
    for (index, (watch_game, game)) in games.iter().zip(schedule).enumerate() {
        if watch_game.broadcasts.is_empty() || !plan_shows(plan, offers, fan, watch_game) {
            continue;
        }
        let on = afternoon_network_of(watch_game);
        for mut risk in possible_moves(model, game, on, index, today, stakes(game)) {
            let copy = moved_copy(watch_game, &risk);
            if risk.chance <= WARN_ABOVE || plan_shows(plan, offers, fan, &copy) {
                continue;
            }
            risk.lost = true;
            risk.added_cents = offers
                .iter()
                .filter(|offer| {
                    copy.broadcasts
                        .iter()
                        .any(|&broadcast| shows(offer, broadcast, fan))
                })
                .map(|offer| u64::from(offer.price_cents))
                .min()
                .unwrap_or(0);
            losses.push(risk);
        }
    }
    losses.sort_by(|a, b| b.chance.total_cmp(&a.chance).then(a.game.cmp(&b.game)));
    losses
}

fn robust_plan(
    fan_games: &FanGames,
    plan: &Plan,
    risks: &[GameRisk],
    expected_cents: u64,
) -> Result<Option<RobustPlan>, String> {
    let likely: Vec<&GameRisk> = risks.iter().filter(|risk| risk.worth_a_warning()).collect();
    if likely.is_empty() {
        return Ok(None);
    }
    let games = fan_games.games;
    let mut all = games.to_vec();
    all.extend(
        likely
            .iter()
            .map(|risk| moved_copy(&games[risk.game], risk)),
    );
    all.sort_by_key(|game| game.date);
    let robust = cheapest(&all, fan_games.offers, fan_games.fan)?;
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
