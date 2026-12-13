//! Tests for the cheapest plan's ties and the runner-up.

use super::*;
use crate::games::Date;
use crate::watch::calendar::add_days;
use crate::watch::offers::Period;
use crate::watch::outlet::{Broadcast, Outlet, Reach, with_local_simulcast};
use crate::watch::solver::{Coverage, cheapest};

fn date(month: u8, day: u8) -> Date {
    let year = if month >= 8 { 2026 } else { 2027 };
    Date { year, month, day }
}

fn offer(id: &str, carries: &[Outlet], cents: u32) -> Offer {
    Offer {
        id: id.into(),
        name: id.into(),
        carries: carries.to_vec(),
        out_of_market_sundays: false,
        price_cents: cents,
        period: Period::Month,
        source: "https://example.com".into(),
        vendor_page: true,
        checked: "2026-12-13".into(),
        note: String::new(),
    }
}

fn regional(id: &str, on: Date, outlet: Outlet) -> WatchGame {
    WatchGame {
        id: id.into(),
        date: on,
        broadcasts: vec![Broadcast {
            outlet,
            reach: Reach::Regional,
        }],
    }
}

fn national(id: &str, on: Date, outlets: &[Outlet]) -> WatchGame {
    WatchGame {
        id: id.into(),
        date: on,
        broadcasts: with_local_simulcast(outlets, Reach::National),
    }
}

fn names(plan: &Plan, offers: &[Offer]) -> Vec<String> {
    plan.subscriptions
        .iter()
        .map(|subscription| offers[subscription.offer].id.clone())
        .collect()
}

/// Three networks in one month: three streamers ($29.00) or one live-TV
/// service at `live_cents`.
fn three_networks(live_cents: u32) -> (Vec<WatchGame>, Vec<Offer>) {
    let games = vec![
        regional("fox", date(12, 6), Outlet::Fox),
        national("nbc", date(12, 13), &[Outlet::Nbc]),
        regional("cbs", date(12, 20), Outlet::Cbs),
    ];
    let offers = vec![
        offer("fox-one", &[Outlet::Fox], 1000),
        offer("peacock", &[Outlet::Nbc], 900),
        offer("paramount", &[Outlet::Cbs], 1000),
        offer(
            "live-tv",
            &[Outlet::Fox, Outlet::Nbc, Outlet::Cbs],
            live_cents,
        ),
    ];
    (games, offers)
}

#[test]
fn ties_go_to_fewer_services() -> Result<(), String> {
    // Two months apart, so either way is two subscriptions for $10.00;
    // "both" twice is one service, where the offer listed first would
    // make it two.
    let offers = vec![
        offer("prime", &[Outlet::Prime], 500),
        offer("both", &[Outlet::Prime, Outlet::Netflix], 500),
    ];
    let games = [
        national("a", date(12, 1), &[Outlet::Prime]),
        national("b", date(1, 15), &[Outlet::Netflix]),
    ];
    let plan = cheapest(&games, &offers, FanMarket::In)?;
    assert_eq!(plan.total_cents, 1000);
    assert_eq!(names(&plan, &offers), ["both", "both"]);
    Ok(())
}

#[test]
fn ties_in_services_go_to_the_offer_listed_first() -> Result<(), String> {
    let offers = vec![
        offer("prime", &[Outlet::Prime], 500),
        offer("also-prime", &[Outlet::Prime], 500),
    ];
    let games = [national("a", date(12, 1), &[Outlet::Prime])];
    let plan = cheapest(&games, &offers, FanMarket::In)?;
    assert_eq!(names(&plan, &offers), ["prime"]);
    Ok(())
}

#[test]
fn the_runner_up_is_one_service_for_a_dollar_more() -> Result<(), String> {
    let (games, offers) = three_networks(3000);
    let found = choices(&games, &offers, FanMarket::In)?;
    assert_eq!(found.best.total_cents, 2900);
    assert_eq!(
        names(&found.best, &offers),
        ["fox-one", "peacock", "paramount"]
    );
    let runner_up = found.runner_up.ok_or("no runner-up")?;
    assert_eq!(runner_up.total_cents, 3000);
    assert_eq!(names(&runner_up, &offers), ["live-tv"]);
    assert_eq!(runner_up.subscriptions[0].games, vec![0, 1, 2]);
    assert_eq!(runner_up.coverage, vec![Coverage::Subscription(0); 3]);
    Ok(())
}

#[test]
fn no_runner_up_over_ten_dollars_more() -> Result<(), String> {
    let (games, offers) = three_networks(2900 + 1001);
    assert_eq!(choices(&games, &offers, FanMarket::In)?.runner_up, None);
    let (games, offers) = three_networks(2900 + 1000);
    let runner_up = choices(&games, &offers, FanMarket::In)?.runner_up;
    assert_eq!(runner_up.map(|plan| plan.total_cents), Some(3900));
    Ok(())
}

#[test]
fn no_runner_up_when_it_would_miss_a_game() -> Result<(), String> {
    // Only Prime shows the Thursday game, so every plan buys it.
    let offers = vec![offer("prime", &[Outlet::Prime], 899)];
    let games = [national("a", date(12, 1), &[Outlet::Prime])];
    assert_eq!(choices(&games, &offers, FanMarket::In)?.runner_up, None);
    Ok(())
}

#[test]
fn nothing_to_buy_has_no_runner_up() -> Result<(), String> {
    let offers = vec![offer("prime", &[Outlet::Prime], 899)];
    let games = [national("free", date(9, 5), &[Outlet::Youtube])];
    let found = choices(&games, &offers, FanMarket::Out)?;
    assert_eq!(found.best.total_cents, 0);
    assert_eq!(found.runner_up, None);
    Ok(())
}

#[test]
fn rejects_too_many_offers() {
    let offers: Vec<Offer> = (0..=MAX_OFFERS)
        .map(|index| offer(&format!("o{index}"), &[Outlet::Prime], 100))
        .collect();
    let games = [national("a", date(12, 1), &[Outlet::Prime])];
    assert!(choices(&games, &offers, FanMarket::In).is_err());
}

/// The services a plan buys, as a mask over offer indices.
fn services(plan: &Plan) -> u32 {
    plan.subscriptions
        .iter()
        .fold(0, |mask, subscription| mask | (1 << subscription.offer))
}

#[test]
fn the_runner_up_is_dearer_different_and_shows_the_same_games() -> Result<(), String> {
    let outlets = [
        Outlet::Prime,
        Outlet::Netflix,
        Outlet::Espn,
        Outlet::Nbc,
        Outlet::Fox,
        Outlet::Cbs,
    ];
    let mut seed = 7u64;
    let mut below = |n: u64| {
        seed = seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        usize::try_from((seed >> 33) % n).unwrap_or(0)
    };
    let mut seen = 0;
    for _ in 0..150 {
        let mut games = Vec::new();
        let mut on = date(9, 1);
        for _ in 0..below(10) + 1 {
            on = add_days(on, i64::try_from(below(12) + 1).unwrap_or(1));
            games.push(regional("g", on, outlets[below(outlets.len() as u64)]));
        }
        let offers: Vec<Offer> = (0..below(5) + 2)
            .map(|_| {
                let carries: Vec<Outlet> = (0..below(3) + 1)
                    .map(|_| outlets[below(outlets.len() as u64)])
                    .collect();
                let cents = u32::try_from(below(3000) + 100).unwrap_or(100);
                offer("o", &carries, cents)
            })
            .collect();
        for fan in FanMarket::BOTH {
            let found = choices(&games, &offers, fan)?;
            let Some(runner_up) = found.runner_up else {
                continue;
            };
            seen += 1;
            assert!(runner_up.total_cents >= found.best.total_cents);
            assert!(runner_up.total_cents <= found.best.total_cents + RUNNER_UP_WITHIN_CENTS);
            let best = services(&found.best);
            assert_ne!(services(&runner_up) & best, best);
            let bought = |plan: &Plan| {
                plan.coverage
                    .iter()
                    .map(|c| matches!(c, Coverage::Subscription(_)))
                    .collect::<Vec<_>>()
            };
            assert_eq!(bought(&runner_up), bought(&found.best));
        }
    }
    assert!(seen > 10, "only {seen} runner-ups");
    Ok(())
}
