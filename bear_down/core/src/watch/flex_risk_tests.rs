use std::collections::HashMap;

use super::*;
use crate::games::Schedule;
use crate::watch::offers::Period;
use crate::watch::outlet::{Broadcast, Outlet};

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
        checked: "2026-12-05".into(),
        note: String::new(),
    }
}

fn offers() -> Vec<Offer> {
    vec![
        offer("paramount", &[Outlet::Cbs], 899),
        offer("peacock", &[Outlet::Nbc], 1299),
        offer("prime", &[Outlet::Prime], 899),
    ]
}

/// Two Bears games on CBS on Sunday afternoons, weeks 15 and 16.
const CSV: &str = "game_id,season,game_type,week,gameday,gametime,away_team,away_score,home_team,home_score,location,result,spread_line,div_game
2026_15_CLE_CHI,2026,REG,15,2026-12-20,13:00,CLE,,CHI,,Home,,,0
2026_16_BUF_CHI,2026,REG,16,2026-12-27,13:00,BUF,,CHI,,Home,,,0
";

fn date(text: &str) -> Date {
    text.parse().unwrap_or_else(|_| unreachable!("a date"))
}

fn on_cbs(game: &Game) -> WatchGame {
    WatchGame {
        id: game.id.clone(),
        date: game.gameday,
        broadcasts: vec![Broadcast {
            outlet: Outlet::Cbs,
            reach: Reach::Regional,
        }],
    }
}

/// A model where every week-15-to-17 game moves to Thursday night with
/// chance `thursday` and nothing else ever moves.
fn model(thursday: f64) -> FlexModel {
    FlexModel {
        base: HashMap::from([
            ((Window::ThursdayNight, 0), thursday),
            ((Window::SundayNight, 2), 0.0),
            ((Window::MondayNight, 0), 0.0),
        ]),
        factor: [1.0; 4],
        seasons: vec![2023, 2024, 2025],
    }
}

#[test]
fn a_likely_thursday_flex_adds_its_chance_of_prime_video() -> Result<(), String> {
    let schedule = Schedule::parse(CSV).map_err(|error| error.to_string())?;
    let season = schedule.latest_season().ok_or("no season")?;
    let games: Vec<&Game> = season.games().iter().collect();
    let watch: Vec<WatchGame> = games.iter().map(|game| on_cbs(game)).collect();
    let offers = offers();
    let plan = cheapest(&watch, &offers, FanMarket::In)?;
    assert_eq!(plan.total_cents, 899);
    // On Nov 20 both games are more than 21 days out.
    let risk = flex_risk(
        &model(0.3),
        &FanGames {
            games: &watch,
            schedule: &games,
            offers: &offers,
            fan: FanMarket::In,
        },
        &plan,
        date("2026-11-20"),
        |_| 0.5,
    )?;
    assert_eq!(risk.risks.len(), 2);
    for game in &risk.risks {
        assert_eq!(game.window, Window::ThursdayNight);
        assert_eq!(game.added_cents, 899);
    }
    // 0.3 * $8.99, twice.
    assert_eq!(risk.expected_cents, 539);
    // Prime Video for a month covers both up front for $8.99 more, under
    // twice the expected cost.
    let robust = risk.robust.ok_or("no robust plan")?;
    assert_eq!(robust.plan.total_cents, 899 + 899);
    assert_eq!(robust.games.len(), 4);
    assert!(
        robust
            .games
            .iter()
            .any(|game| game.id == "2026_15_CLE_CHI@TNF")
    );
    Ok(())
}

#[test]
fn no_risk_once_the_notice_period_has_passed() -> Result<(), String> {
    let schedule = Schedule::parse(CSV).map_err(|error| error.to_string())?;
    let season = schedule.latest_season().ok_or("no season")?;
    let games: Vec<&Game> = season.games().iter().collect();
    let watch: Vec<WatchGame> = games.iter().map(|game| on_cbs(game)).collect();
    let offers = offers();
    let plan = cheapest(&watch, &offers, FanMarket::In)?;
    // Dec 1: the week 15 game is 19 days out, inside Thursday's 21 days.
    let risk = flex_risk(
        &model(0.3),
        &FanGames {
            games: &watch,
            schedule: &games,
            offers: &offers,
            fan: FanMarket::In,
        },
        &plan,
        date("2026-12-01"),
        |_| 0.5,
    )?;
    assert_eq!(risk.risks.len(), 1);
    assert_eq!(risk.risks[0].game, 1);
    Ok(())
}

#[test]
fn an_unlikely_flex_gets_no_robust_plan() -> Result<(), String> {
    let schedule = Schedule::parse(CSV).map_err(|error| error.to_string())?;
    let season = schedule.latest_season().ok_or("no season")?;
    let games: Vec<&Game> = season.games().iter().collect();
    let watch: Vec<WatchGame> = games.iter().map(|game| on_cbs(game)).collect();
    let offers = offers();
    let plan = cheapest(&watch, &offers, FanMarket::In)?;
    let risk = flex_risk(
        &model(0.05),
        &FanGames {
            games: &watch,
            schedule: &games,
            offers: &offers,
            fan: FanMarket::In,
        },
        &plan,
        date("2026-11-20"),
        |_| 0.5,
    )?;
    assert_eq!(risk.expected_cents, 90);
    assert!(risk.robust.is_none());
    Ok(())
}

#[test]
fn moved_dates_follow_the_window() {
    let sunday = date("2026-12-20");
    assert_eq!(moved_date(Window::SundayNight, sunday), sunday);
    assert_eq!(moved_date(Window::MondayNight, sunday), date("2026-12-21"));
    assert_eq!(
        moved_date(Window::ThursdayNight, sunday),
        date("2026-12-17")
    );
}
