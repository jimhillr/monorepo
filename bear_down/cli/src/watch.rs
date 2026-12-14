//! The `watch` section of each team's guide: the cheapest way to watch the
//! team's remaining games, in market and out (BEAR-013). The format is in
//! `docs/rooting-json.md`; change both together.

use std::collections::BTreeSet;

use bear_down_core::watch::{
    BROADCASTS_2026, Choices, Coverage, DEALS, Deal, FanMarket, MARKETS, Offer, Period, Plan,
    SERVICES, SeasonFile, WatchGame, choices, parse_deals, parse_markets, parse_offers,
    remaining_games,
};
use bear_down_core::{Date, Game, Season, Team};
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

/// `team`'s watch section for `season`, or `None` when no broadcast file
/// covers that season. Deals are those open on `today`, the build day.
///
/// # Errors
///
/// When a committed data file doesn't parse or the solver refuses the
/// schedule.
pub fn section(season: &Season, team: Team, today: Date) -> anyhow::Result<Option<Watch>> {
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
    let used: BTreeSet<usize> = [&in_market, &out_of_market]
        .iter()
        .flat_map(|choices| [Some(&choices.best), choices.runner_up.as_ref()])
        .flatten()
        .flat_map(|plan| plan.subscriptions.iter().map(|s| s.offer))
        .collect();
    Ok(Some(Watch {
        market: MarketEntry {
            name: market.name.clone(),
            description: market.description.clone(),
            source: market.source.clone(),
            checked: market.checked.clone(),
        },
        in_market: choices_entry(&in_market, &games, &schedule, &offers, &file),
        out_of_market: choices_entry(&out_of_market, &games, &schedule, &offers, &file),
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
        total_cents: plan.total_cents,
        subscriptions: plan
            .subscriptions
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
            .collect(),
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
                },
                source: file.entry(&game.id).map(|entry| entry.source.clone()),
                checked: file.entry(&game.id).map(|entry| entry.checked.clone()),
            })
            .collect(),
    }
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
            section(&season, team, today())?.ok_or_else(|| anyhow::anyhow!("no section"))?;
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
            section(&season, team, today())?.ok_or_else(|| anyhow::anyhow!("no section"))?;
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
            section(&season, team, today())?.ok_or_else(|| anyhow::anyhow!("no section"))?;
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
    fn no_section_without_a_broadcast_file() -> anyhow::Result<()> {
        let schedule = Schedule::parse(
            &CSV.replace("2026,REG", "2025,REG")
                .replace("2026_", "2025_"),
        )?;
        let season = schedule
            .latest_season()
            .ok_or_else(|| anyhow::anyhow!("no season"))?;
        let team = Team::from_abbr("CHI").ok_or_else(|| anyhow::anyhow!("CHI"))?;
        assert!(section(&season, team, today())?.is_none());
        Ok(())
    }
}
