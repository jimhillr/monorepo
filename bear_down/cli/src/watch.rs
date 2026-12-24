//! The `watch` section of each team's guide: the cheapest way to watch the
//! team's remaining games, in market and out (BEAR-013). The format is in
//! `docs/rooting-json.md`; change both together.

use std::collections::{BTreeSet, HashMap};

use bear_down_core::watch::{
    BROADCASTS_2026, Choices, Coverage, DEALS, Deal, FLEX_CROSS, FLEX_HISTORY, FLEX_SEASONS,
    FanGames, FanMarket, FlexModel, FlexRisk, GameRisk, MARKETS, MIN_COMPLETE_SEASONS, Move, Offer,
    Period, Plan, SERVICES, SeasonFile, WatchGame, candidates, choices, fewer_games, fit,
    fit_cross, flex_losses, flex_risk, games_shown, parse_complete_seasons, parse_cross,
    parse_deals, parse_history, parse_markets, parse_offers, remaining_games,
    simulated_playoff_odds,
};
use bear_down_core::{Date, Game, Schedule, Season, Team};
use serde::{Deserialize, Serialize};

/// The whole section.
#[derive(Debug, Serialize, Deserialize)]
pub struct Watch {
    /// The team's home TV market, for the in-market question.
    pub market: MarketEntry,
    /// The cheapest plan for a fan in the team's home market.
    pub in_market: PlanEntry,
    /// The cheapest plan for a fan anywhere else in the US.
    pub out_of_market: PlanEntry,
    /// Every offer either plan buys, with its price's source and date.
    pub offers: Vec<OfferEntry>,
    /// Deals on those offers that are open on the build day, each shown
    /// only beside a plan that buys every offer it names. Never in a total.
    /// Missing in older files.
    #[serde(default)]
    pub deals: Vec<DealEntry>,
}

/// The team's home market in plain words.
#[derive(Debug, Serialize, Deserialize)]
pub struct MarketEntry {
    pub name: String,
    pub description: String,
    pub source: String,
    pub checked: String,
}

/// One fan's cheapest plan.
#[derive(Debug, Serialize, Deserialize)]
pub struct PlanEntry {
    /// The total in US cents, before tax.
    pub total_cents: u64,
    /// What to subscribe to and when, in date order.
    pub subscriptions: Vec<SubscriptionEntry>,
    /// Every remaining regular-season game, in date order.
    pub games: Vec<GameEntry>,
    /// The next cheapest plan with a different set of services, when it
    /// costs at most $10 more, in the same shape (without a runner-up of
    /// its own). Missing when there is none, and in older files.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub runner_up: Option<Box<PlanEntry>>,
    /// What flexes could add (phase 5), on the cheapest plan only. Missing
    /// until the flex history lists enough seasons in full, and in older
    /// files.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flex: Option<FlexEntry>,
    /// Plans that show fewer games for less, on the cheapest plan only:
    /// each the most games for its price, most games first. Empty (and
    /// missing) when there are none, and in older files.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fewer: Vec<FewerEntry>,
}

/// A plan that shows fewer of the games for less (Jim, 2026-12-22: "most
/// games for [minimum] cost").
#[derive(Debug, Serialize, Deserialize)]
pub struct FewerEntry {
    /// The total in US cents, before tax.
    pub total_cents: u64,
    /// How many of the plan's `games` it shows, free ones included.
    pub shows: usize,
    /// What to subscribe to and when, in date order.
    pub subscriptions: Vec<SubscriptionEntry>,
    /// The games it leaves out, by id, in date order.
    pub missed: Vec<String>,
    /// The moves over a 1 in 20 chance that would take a game it shows
    /// onto a service it doesn't buy (`lost` is always true;
    /// `added_cents` is the cheapest pass that shows the moved game).
    /// Empty (and missing) without a flex model.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub flex: Vec<FlexGameEntry>,
}

/// One subscription in a plan.
#[derive(Debug, Serialize, Deserialize)]
pub struct SubscriptionEntry {
    /// The offer's id, in `offers`.
    pub offer: String,
    /// The day to subscribe, `YYYY-MM-DD`.
    pub start: String,
    /// The last day before a monthly offer renews, or null for a season
    /// offer.
    pub cancel_by: Option<String>,
    /// Its price in US cents.
    pub price_cents: u32,
    /// The games it is bought for.
    pub games: Vec<String>,
}

/// One remaining game and how this fan watches it.
#[derive(Debug, Serialize, Deserialize)]
pub struct GameEntry {
    pub id: String,
    pub gameday: String,
    pub gametime: Option<String>,
    pub away: String,
    pub home: String,
    /// The channels and streams that show it, as data file codes such as
    /// `CBS` or `PRIME`; `LOCAL` is the local station in the two teams'
    /// home markets. Empty when not yet known.
    pub outlets: Vec<String>,
    /// The offer id it is watched on, or `free`, `unavailable` (nothing
    /// this fan can buy shows it) or `unknown` (its outlet isn't set yet).
    pub watch: String,
    /// Where its outlets were found, from the season file; null when the
    /// Sunday afternoon rule sets them or nobody knows them yet (BEAR-013).
    pub source: Option<String>,
    /// When `source` was last checked, `YYYY-MM-DD`; null with it.
    pub checked: Option<String>,
}

/// An offer a plan buys.
#[derive(Debug, Serialize, Deserialize)]
pub struct OfferEntry {
    pub id: String,
    pub name: String,
    pub price_cents: u32,
    /// `month` or `season`.
    pub period: String,
    pub source: String,
    /// Whether `source` is the vendor's own page.
    pub vendor_page: bool,
    pub checked: String,
    pub note: String,
}

/// A deal on offers a plan buys, from `data/watch/deals.toml`.
#[derive(Debug, Serialize, Deserialize)]
pub struct DealEntry {
    pub id: String,
    /// The offer ids it applies to, all of them in `offers`.
    pub offers: Vec<String>,
    pub text: String,
    pub source: String,
    /// Whether `source` is the vendor's own page.
    pub vendor_page: bool,
    pub checked: String,
    /// Its last day, or null for a standing deal.
    pub ends: Option<String>,
}

/// What reacting to flexes could add to a plan (phase 5 of the plan). Only
/// on the cheapest plan, and only once the flex history lists enough
/// seasons in full ([`MIN_COMPLETE_SEASONS`]).
#[derive(Debug, Serialize, Deserialize)]
pub struct FlexEntry {
    /// The expected cost of reacting to flexes, in US cents.
    pub expected_cents: u64,
    /// The games over a 1 in 20 chance of moving to an outlet the plan lacks,
    /// most likely first.
    pub games: Vec<FlexGameEntry>,
    /// The plan that covers those games up front, when it costs at most
    /// twice the expected flex cost more. Null otherwise.
    pub robust: Option<RobustEntry>,
    /// The seasons the model learned from.
    pub seasons: Vec<u16>,
    /// The fan's Sunday afternoon games that a switch between CBS and FOX
    /// would cost money or lose from the plan as bought, whatever the
    /// odds. Null when none would; missing in files written before it.
    #[serde(default)]
    pub cross: Option<CrossEntry>,
}

/// Switches between CBS and FOX (cross-flexes) that would hurt the plan.
#[derive(Debug, Serialize, Deserialize)]
pub struct CrossEntry {
    /// How many of the fan's games a switch would hurt.
    pub games: usize,
    /// The highest chance any one of them is switched, 0 to 1.
    pub chance: f64,
    /// The most one switch would add to the plan, in US cents.
    pub worst_cents: u64,
    /// Whether a switch would leave a game the plan as bought doesn't
    /// show.
    pub lost: bool,
}

/// One game that could move.
#[derive(Debug, Serialize, Deserialize)]
pub struct FlexGameEntry {
    /// The game id, in `games`.
    pub id: String,
    /// Where it would move: `SNF`, `MNF` or `TNF`, `SUN` for a night game
    /// moved out to a Sunday afternoon, or `SWAP` for a Sunday afternoon
    /// game switched between CBS and FOX.
    pub window: String,
    /// The outlet it would move to, as a data file code such as `PRIME`.
    pub outlet: String,
    /// The day it would be played, `YYYY-MM-DD`.
    pub gameday: String,
    /// The chance it moves, 0 to 1.
    pub chance: f64,
    /// What it would add to the plan, in US cents.
    pub added_cents: u64,
    /// Whether the plan as bought would no longer show it.
    #[serde(default)]
    pub lost: bool,
}

/// The plan that covers the likely flexes up front.
#[derive(Debug, Serialize, Deserialize)]
pub struct RobustEntry {
    pub total_cents: u64,
    /// What to subscribe to and when; a game id ending `@TNF` (or `@SNF`,
    /// `@MNF`) is that game if it moves.
    pub subscriptions: Vec<SubscriptionEntry>,
}

/// What the flex estimate is built from: the fitted model and each team's
/// playoff odds now, for the stakes.
pub struct FlexInputs {
    pub model: FlexModel,
    pub playoff_odds: HashMap<String, f64>,
}

/// Simulated seasons for the flex model's stakes, past and present: enough
/// to sort games into stakes bins.
pub const FLEX_SIMULATIONS: u32 = 200;

/// Fits the flex model on the complete seasons of the committed history
/// that `schedule` has, or `None` while there are too few of them.
///
/// # Errors
///
/// When a committed flex file doesn't parse or the simulator fails.
pub fn flex_inputs(schedule: &Schedule) -> anyhow::Result<Option<FlexInputs>> {
    let history = parse_history(FLEX_HISTORY).map_err(anyhow::Error::msg)?;
    let complete: Vec<u16> = parse_complete_seasons(FLEX_SEASONS)
        .map_err(anyhow::Error::msg)?
        .into_iter()
        .filter(|&year| {
            schedule
                .season(year)
                .is_some_and(|season| season.remaining().next().is_none())
        })
        .collect();
    if complete.len() < MIN_COMPLETE_SEASONS {
        return Ok(None);
    }
    let Some(season) = schedule.latest_season() else {
        return Ok(None);
    };
    let Some(week) = season.current_week().map(|week| week.number) else {
        return Ok(None);
    };
    let candidates = candidates(schedule, &complete, &history, |year, week| {
        simulated_playoff_odds(schedule, year, week, FLEX_SIMULATIONS)
    })?;
    let cross = parse_cross(FLEX_CROSS).map_err(anyhow::Error::msg)?;
    Ok(Some(FlexInputs {
        model: FlexModel {
            cross: fit_cross(&cross, &candidates, &complete),
            ..fit(&history, &candidates, &complete)
        },
        playoff_odds: simulated_playoff_odds(schedule, season.year, week, FLEX_SIMULATIONS)?,
    }))
}

fn flex_entry(
    risk: &FlexRisk,
    offers: &[Offer],
    seasons: &[u16],
    games: &[WatchGame],
) -> FlexEntry {
    FlexEntry {
        expected_cents: risk.expected_cents,
        games: risk
            .risks
            .iter()
            .filter(|game| game.worth_a_warning())
            .map(|game| flex_game_entry(game, games))
            .collect(),
        robust: risk.robust.as_ref().map(|robust| RobustEntry {
            total_cents: robust.plan.total_cents,
            subscriptions: subscription_entries(&robust.plan, &robust.games, offers),
        }),
        seasons: seasons.to_vec(),
        cross: cross_entry(risk),
    }
}

fn flex_game_entry(game: &GameRisk, games: &[WatchGame]) -> FlexGameEntry {
    FlexGameEntry {
        id: games[game.game].id.clone(),
        window: game.kind.code().to_owned(),
        outlet: game.outlet.code().to_owned(),
        gameday: game.date.to_string(),
        chance: (game.chance * 100.0).round() / 100.0,
        added_cents: game.added_cents,
        lost: game.lost,
    }
}

/// The plans for fewer games, with the offers they buy (which the section
/// lists), each carrying the flexes that would take one of its games.
fn fewer(
    flex: Option<&FlexInputs>,
    fan_games: &FanGames,
    today: Date,
) -> anyhow::Result<(Vec<FewerEntry>, BTreeSet<usize>)> {
    let FanGames {
        games, offers, fan, ..
    } = *fan_games;
    let plans = fewer_games(games, offers, fan).map_err(anyhow::Error::msg)?;
    let used = plans
        .iter()
        .flat_map(|plan| plan.subscriptions.iter().map(|s| s.offer))
        .collect();
    let entries = plans
        .iter()
        .map(|plan| FewerEntry {
            total_cents: plan.total_cents,
            shows: games_shown(plan),
            subscriptions: subscription_entries(plan, games, offers),
            missed: games
                .iter()
                .zip(&plan.coverage)
                .filter(|(_, coverage)| **coverage == Coverage::Missed)
                .map(|(game, _)| game.id.clone())
                .collect(),
            flex: flex.map_or_else(Vec::new, |flex| {
                let odds = |team: &str| flex.playoff_odds.get(team).copied().unwrap_or(0.0);
                flex_losses(&flex.model, fan_games, plan, today, |game| {
                    odds(&game.away_team).min(odds(&game.home_team))
                })
                .iter()
                .map(|game| flex_game_entry(game, games))
                .collect()
            }),
        })
        .collect();
    Ok((entries, used))
}

/// The switches between CBS and FOX that would cost money or lose a game,
/// at any odds (a fan lives one season: Jim, 2026-12-22).
fn cross_entry(risk: &FlexRisk) -> Option<CrossEntry> {
    let hurt: Vec<_> = risk
        .risks
        .iter()
        .filter(|game| game.kind == Move::Cross && (game.added_cents > 0 || game.lost))
        .collect();
    (!hurt.is_empty()).then(|| CrossEntry {
        games: hurt.len(),
        chance: (hurt.iter().map(|game| game.chance).fold(0.0, f64::max) * 1000.0).round() / 1000.0,
        worst_cents: hurt.iter().map(|game| game.added_cents).max().unwrap_or(0),
        lost: hurt.iter().any(|game| game.lost),
    })
}

/// `team`'s watch section for `season`, or `None` when no broadcast file
/// covers that season. Deals are those open on `today`, the build day. With
/// `flex`, each cheapest plan carries its flex estimate.
///
/// # Errors
///
/// When a committed data file doesn't parse or the solver refuses the
/// schedule.
pub fn section(
    season: &Season,
    team: Team,
    today: Date,
    flex: Option<&FlexInputs>,
) -> anyhow::Result<Option<Watch>> {
    let file = SeasonFile::parse(BROADCASTS_2026).map_err(anyhow::Error::msg)?;
    if file.season != season.year {
        return Ok(None);
    }
    let offers = parse_offers(SERVICES).map_err(anyhow::Error::msg)?;
    let deals = parse_deals(DEALS, &offers).map_err(anyhow::Error::msg)?;
    let markets = parse_markets(MARKETS).map_err(anyhow::Error::msg)?;
    let market = markets
        .get(team.abbr())
        .ok_or_else(|| anyhow::anyhow!("{team}: no market"))?;
    let games = remaining_games(season, &file, team.abbr());
    let schedule: Vec<&Game> = games
        .iter()
        .filter_map(|game| season.games().iter().find(|g| g.id == game.id))
        .collect();
    let in_market = choices(&games, &offers, FanMarket::In).map_err(anyhow::Error::msg)?;
    let out_of_market = choices(&games, &offers, FanMarket::Out).map_err(anyhow::Error::msg)?;
    let in_flex = plan_flex(
        flex,
        &in_market.best,
        &games,
        &schedule,
        &offers,
        FanMarket::In,
        today,
    )?;
    let out_flex = plan_flex(
        flex,
        &out_of_market.best,
        &games,
        &schedule,
        &offers,
        FanMarket::Out,
        today,
    )?;
    let fan_games = |fan| FanGames {
        games: &games,
        schedule: &schedule,
        offers: &offers,
        fan,
    };
    let (in_fewer, in_fewer_used) = fewer(flex, &fan_games(FanMarket::In), today)?;
    let (out_fewer, out_fewer_used) = fewer(flex, &fan_games(FanMarket::Out), today)?;
    let mut used: BTreeSet<usize> = [&in_market, &out_of_market]
        .iter()
        .flat_map(|choices| [Some(&choices.best), choices.runner_up.as_ref()])
        .flatten()
        .flat_map(|plan| plan.subscriptions.iter().map(|s| s.offer))
        .collect();
    // The offers a robust plan buys get their prices listed too.
    for robust in [&in_flex, &out_flex]
        .into_iter()
        .flatten()
        .filter_map(|(_, robust)| robust.as_ref())
    {
        used.extend(robust.subscriptions.iter().map(|s| s.offer));
    }
    used.extend(in_fewer_used);
    used.extend(out_fewer_used);
    Ok(Some(Watch {
        market: MarketEntry {
            name: market.name.clone(),
            description: market.description.clone(),
            source: market.source.clone(),
            checked: market.checked.clone(),
        },
        in_market: PlanEntry {
            flex: in_flex.map(|(entry, _)| entry),
            fewer: in_fewer,
            ..choices_entry(&in_market, &games, &schedule, &offers, &file)
        },
        out_of_market: PlanEntry {
            flex: out_flex.map(|(entry, _)| entry),
            fewer: out_fewer,
            ..choices_entry(&out_of_market, &games, &schedule, &offers, &file)
        },
        deals: deals
            .iter()
            .filter(|deal| deal.open_on(today))
            .filter(|deal| {
                deal.offers
                    .iter()
                    .all(|id| used.iter().any(|&index| &offers[index].id == id))
            })
            .map(deal_entry)
            .collect(),
        offers: used
            .into_iter()
            .map(|index| offer_entry(&offers[index]))
            .collect(),
    }))
}

fn choices_entry(
    choices: &Choices,
    games: &[WatchGame],
    schedule: &[&Game],
    offers: &[Offer],
    file: &SeasonFile,
) -> PlanEntry {
    PlanEntry {
        runner_up: choices
            .runner_up
            .as_ref()
            .map(|plan| Box::new(plan_entry(plan, games, schedule, offers, file))),
        ..plan_entry(&choices.best, games, schedule, offers, file)
    }
}

fn plan_entry(
    plan: &Plan,
    games: &[WatchGame],
    schedule: &[&Game],
    offers: &[Offer],
    file: &SeasonFile,
) -> PlanEntry {
    PlanEntry {
        runner_up: None,
        flex: None,
        fewer: Vec::new(),
        total_cents: plan.total_cents,
        subscriptions: subscription_entries(plan, games, offers),
        games: games
            .iter()
            .zip(schedule)
            .zip(&plan.coverage)
            .map(|((watch_game, game), coverage)| GameEntry {
                id: game.id.clone(),
                gameday: game.gameday.to_string(),
                gametime: game.gametime.map(|kickoff| kickoff.to_string()),
                away: game.away_team.clone(),
                home: game.home_team.clone(),
                outlets: watch_game
                    .broadcasts
                    .iter()
                    .map(|broadcast| broadcast.outlet.code().to_owned())
                    .collect(),
                watch: match coverage {
                    Coverage::Free => "free".to_owned(),
                    Coverage::Subscription(index) => {
                        offers[plan.subscriptions[*index].offer].id.clone()
                    }
                    Coverage::Unavailable => "unavailable".to_owned(),
                    Coverage::Unknown => "unknown".to_owned(),
                    Coverage::Missed => "missed".to_owned(),
                },
                source: file.entry(&game.id).map(|entry| entry.source.clone()),
                checked: file.entry(&game.id).map(|entry| entry.checked.clone()),
            })
            .collect(),
    }
}

fn subscription_entries(
    plan: &Plan,
    games: &[WatchGame],
    offers: &[Offer],
) -> Vec<SubscriptionEntry> {
    plan.subscriptions
        .iter()
        .map(|subscription| SubscriptionEntry {
            offer: offers[subscription.offer].id.clone(),
            start: subscription.start.to_string(),
            cancel_by: subscription.cancel_by.map(|date| date.to_string()),
            price_cents: offers[subscription.offer].price_cents,
            games: subscription
                .games
                .iter()
                .map(|&game| games[game].id.clone())
                .collect(),
        })
        .collect()
}

/// The flex estimate on `plan`, when there is a model, with its robust plan
/// (whose offers the section lists).
fn plan_flex(
    flex: Option<&FlexInputs>,
    plan: &Plan,
    games: &[WatchGame],
    schedule: &[&Game],
    offers: &[Offer],
    fan: FanMarket,
    today: Date,
) -> anyhow::Result<Option<(FlexEntry, Option<Plan>)>> {
    let Some(flex) = flex else {
        return Ok(None);
    };
    let odds = |team: &str| flex.playoff_odds.get(team).copied().unwrap_or(0.0);
    let fan_games = FanGames {
        games,
        schedule,
        offers,
        fan,
    };
    let risk = flex_risk(&flex.model, &fan_games, plan, today, |game| {
        odds(&game.away_team).min(odds(&game.home_team))
    })
    .map_err(anyhow::Error::msg)?;
    let entry = flex_entry(&risk, offers, &flex.model.seasons, games);
    Ok(Some((entry, risk.robust.map(|robust| robust.plan))))
}

fn deal_entry(deal: &Deal) -> DealEntry {
    DealEntry {
        id: deal.id.clone(),
        offers: deal.offers.clone(),
        text: deal.text.clone(),
        source: deal.source.clone(),
        vendor_page: deal.vendor_page,
        checked: deal.checked.clone(),
        ends: deal.ends.clone(),
    }
}

fn offer_entry(offer: &Offer) -> OfferEntry {
    OfferEntry {
        id: offer.id.clone(),
        name: offer.name.clone(),
        price_cents: offer.price_cents,
        period: match offer.period {
            Period::Month => "month",
            Period::Season => "season",
        }
        .to_owned(),
        source: offer.source.clone(),
        vendor_page: offer.vendor_page,
        checked: offer.checked.clone(),
        note: offer.note.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bear_down_core::Schedule;

    fn today() -> Date {
        "2026-12-14"
            .parse()
            .unwrap_or_else(|_| unreachable!("a date"))
    }

    const CSV: &str = "game_id,season,game_type,week,gameday,gametime,away_team,away_score,home_team,home_score,location,result,spread_line,div_game
2026_14_CLE_CHI,2026,REG,14,2026-12-13,13:00,CLE,,CHI,,Home,,,0
2026_16_GB_CHI,2026,REG,16,2026-12-25,20:15,GB,,CHI,,Home,,,1
2026_17_CHI_SF,2026,REG,17,2026-12-27,16:25,CHI,,SF,,Home,,,0
2026_18_CHI_DET,2026,REG,18,2027-01-10,13:00,CHI,,DET,,Home,,,1
";

    #[test]
    fn writes_both_plans_for_the_bears() -> anyhow::Result<()> {
        let schedule = Schedule::parse(CSV)?;
        let season = schedule
            .latest_season()
            .ok_or_else(|| anyhow::anyhow!("no season"))?;
        let watch = section(
            &season,
            Team::from_abbr("CHI").ok_or_else(|| anyhow::anyhow!("CHI"))?,
            today(),
            None,
        )?
        .ok_or_else(|| anyhow::anyhow!("no section"))?;
        assert!(watch.market.description.contains("Chicago"));
        for plan in [&watch.in_market, &watch.out_of_market] {
            assert_eq!(plan.games.len(), 4);
            assert_eq!(plan.games[3].watch, "unknown");
            assert!(plan.total_cents > 0);
            let sum: u64 = plan
                .subscriptions
                .iter()
                .map(|s| u64::from(s.price_cents))
                .sum();
            assert_eq!(sum, plan.total_cents);
            for game in &plan.games[..3] {
                assert!(
                    watch.offers.iter().any(|offer| offer.id == game.watch),
                    "{}",
                    game.watch
                );
            }
        }
        // Out of market, the Sunday afternoon game needs Sunday Ticket.
        assert!(
            watch.out_of_market.games[0]
                .watch
                .starts_with("sunday-ticket")
        );
        Ok(())
    }

    #[test]
    fn a_runner_up_is_within_ten_dollars_and_lists_its_offers() -> anyhow::Result<()> {
        let schedule = Schedule::parse(CSV)?;
        let season = schedule
            .latest_season()
            .ok_or_else(|| anyhow::anyhow!("no season"))?;
        let team = Team::from_abbr("CHI").ok_or_else(|| anyhow::anyhow!("CHI"))?;
        let watch =
            section(&season, team, today(), None)?.ok_or_else(|| anyhow::anyhow!("no section"))?;
        let mut seen = 0;
        for plan in [&watch.in_market, &watch.out_of_market] {
            let Some(runner_up) = &plan.runner_up else {
                continue;
            };
            seen += 1;
            assert!(runner_up.runner_up.is_none());
            assert!(runner_up.total_cents >= plan.total_cents);
            assert!(runner_up.total_cents <= plan.total_cents + 1_000);
            assert_eq!(runner_up.games.len(), plan.games.len());
            for subscription in &runner_up.subscriptions {
                assert!(watch.offers.iter().any(|o| o.id == subscription.offer));
            }
        }
        let json = serde_json::to_string(&watch)?;
        assert_eq!(json.matches("\"runner_up\"").count(), seen);
        Ok(())
    }

    #[test]
    fn games_the_season_file_lists_carry_its_source_and_date() -> anyhow::Result<()> {
        let schedule = Schedule::parse(CSV)?;
        let season = schedule
            .latest_season()
            .ok_or_else(|| anyhow::anyhow!("no season"))?;
        let team = Team::from_abbr("CHI").ok_or_else(|| anyhow::anyhow!("CHI"))?;
        let watch =
            section(&season, team, today(), None)?.ok_or_else(|| anyhow::anyhow!("no section"))?;
        let games = &watch.in_market.games;
        // Christmas night is listed in the season file.
        assert_eq!(games[1].id, "2026_16_GB_CHI");
        assert!(
            games[1]
                .source
                .as_deref()
                .is_some_and(|s| s.starts_with("https://"))
        );
        assert!(games[1].checked.is_some());
        // The Sunday afternoon rule, and week 18 before its slots are set.
        for game in [&games[0], &games[3]] {
            assert!(
                game.source.is_none() && game.checked.is_none(),
                "{}",
                game.id
            );
        }
        let json = serde_json::to_string(&watch.in_market.games[0])?;
        assert!(json.contains("\"source\":null"), "{json}");
        Ok(())
    }

    #[test]
    fn deals_listed_only_for_offers_a_plan_buys() -> anyhow::Result<()> {
        let schedule = Schedule::parse(CSV)?;
        let season = schedule
            .latest_season()
            .ok_or_else(|| anyhow::anyhow!("no season"))?;
        let team = Team::from_abbr("CHI").ok_or_else(|| anyhow::anyhow!("CHI"))?;
        let watch =
            section(&season, team, today(), None)?.ok_or_else(|| anyhow::anyhow!("no section"))?;
        for deal in &watch.deals {
            assert!(!deal.text.is_empty() && deal.source.starts_with("https://"));
            for id in &deal.offers {
                assert!(watch.offers.iter().any(|offer| &offer.id == id), "{id}");
            }
        }
        // A deal whose offers no plan buys never appears.
        let offers = parse_offers(SERVICES).map_err(anyhow::Error::msg)?;
        let all = parse_deals(DEALS, &offers).map_err(anyhow::Error::msg)?;
        let missing = all.iter().filter(|deal| {
            deal.offers
                .iter()
                .any(|id| !watch.offers.iter().any(|offer| &offer.id == id))
        });
        for deal in missing {
            assert!(watch.deals.iter().all(|d| d.id != deal.id), "{}", deal.id);
        }
        Ok(())
    }

    #[test]
    fn a_flex_model_adds_an_estimate_to_each_cheapest_plan() -> anyhow::Result<()> {
        let schedule = Schedule::parse(CSV)?;
        let season = schedule
            .latest_season()
            .ok_or_else(|| anyhow::anyhow!("no season"))?;
        let team = Team::from_abbr("CHI").ok_or_else(|| anyhow::anyhow!("CHI"))?;
        // Every week 14 to 17 Sunday game moves to Monday night a third of
        // the time; nothing else moves.
        let flex = FlexInputs {
            model: FlexModel {
                base: HashMap::from([
                    ((bear_down_core::watch::Window::MondayNight, 0), 1.0 / 3.0),
                    ((bear_down_core::watch::Window::SundayNight, 2), 0.0),
                ]),
                factor: [1.0; 4],
                out_base: HashMap::new(),
                out_factor: [1.0; 4],
                out_cross: 0.0,
                cross: bear_down_core::watch::CrossModel::default(),
                settled: std::collections::HashSet::new(),
                seasons: vec![2023, 2024, 2025],
            },
            playoff_odds: HashMap::new(),
        };
        let watch = section(&season, team, today(), Some(&flex))?
            .ok_or_else(|| anyhow::anyhow!("no section"))?;
        let mut named = 0;
        for plan in [&watch.in_market, &watch.out_of_market] {
            let estimate = plan
                .flex
                .as_ref()
                .ok_or_else(|| anyhow::anyhow!("no flex"))?;
            assert_eq!(estimate.seasons, vec![2023, 2024, 2025]);
            // Only the week 17 Sunday afternoon game at San Francisco can
            // still move; week 14 is past its notice.
            for game in &estimate.games {
                assert_eq!(game.id, "2026_17_CHI_SF");
                assert_eq!(
                    (game.window.as_str(), game.outlet.as_str()),
                    ("MNF", "ESPN")
                );
                assert_eq!(game.gameday, "2026-12-28");
                assert!((game.chance - 0.33).abs() < 1e-9);
                assert!(game.added_cents > 0);
            }
            let added: u64 = estimate.games.iter().map(|game| game.added_cents).sum();
            assert_eq!(estimate.expected_cents, (added + 1) / 3);
            named += estimate.games.len();
            if let Some(robust) = &estimate.robust {
                assert!(robust.total_cents > plan.total_cents);
                assert!(robust.total_cents <= plan.total_cents + 2 * estimate.expected_cents);
                for subscription in &robust.subscriptions {
                    assert!(watch.offers.iter().any(|o| o.id == subscription.offer));
                }
            }
            assert!(plan.runner_up.as_ref().is_none_or(|r| r.flex.is_none()));
        }
        assert!(named > 0);
        // Without a model there is no estimate, and older readers see no key.
        let plain =
            section(&season, team, today(), None)?.ok_or_else(|| anyhow::anyhow!("no section"))?;
        assert!(plain.in_market.flex.is_none());
        assert!(!serde_json::to_string(&plain)?.contains("\"flex\""));
        Ok(())
    }

    #[test]
    fn cheaper_plans_show_fewer_games_and_list_their_offers() -> anyhow::Result<()> {
        let schedule = Schedule::parse(CSV)?;
        let season = schedule
            .latest_season()
            .ok_or_else(|| anyhow::anyhow!("no season"))?;
        let team = Team::from_abbr("CHI").ok_or_else(|| anyhow::anyhow!("CHI"))?;
        let watch =
            section(&season, team, today(), None)?.ok_or_else(|| anyhow::anyhow!("no section"))?;
        let mut seen = 0;
        for plan in [&watch.in_market, &watch.out_of_market] {
            let shown = plan
                .games
                .iter()
                .filter(|game| game.watch != "unknown" && game.watch != "unavailable")
                .count();
            let (mut cents, mut games) = (plan.total_cents, shown);
            for fewer in &plan.fewer {
                seen += 1;
                assert!(fewer.total_cents < cents && fewer.shows < games);
                assert_eq!(fewer.shows + fewer.missed.len(), shown);
                for subscription in &fewer.subscriptions {
                    assert!(watch.offers.iter().any(|o| o.id == subscription.offer));
                }
                for id in &fewer.missed {
                    assert!(plan.games.iter().any(|game| &game.id == id));
                }
                assert!(fewer.flex.is_empty());
                (cents, games) = (fewer.total_cents, fewer.shows);
            }
        }
        // Out of market, Sunday Ticket ($108) for one Sunday game is the
        // dearest part; at least one plan leaves it out.
        assert!(watch.out_of_market.fewer.iter().any(|fewer| {
            fewer
                .subscriptions
                .iter()
                .all(|s| !s.offer.starts_with("sunday-ticket"))
        }));
        assert!(seen > 0);
        Ok(())
    }

    #[test]
    fn no_section_without_a_broadcast_file() -> anyhow::Result<()> {
        let schedule = Schedule::parse(
            &CSV.replace("2026,REG", "2025,REG")
                .replace("2026_", "2025_"),
        )?;
        let season = schedule
            .latest_season()
            .ok_or_else(|| anyhow::anyhow!("no season"))?;
        let team = Team::from_abbr("CHI").ok_or_else(|| anyhow::anyhow!("CHI"))?;
        assert!(section(&season, team, today(), None)?.is_none());
        Ok(())
    }
}
