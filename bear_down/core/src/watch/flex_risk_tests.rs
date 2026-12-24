use std::collections::{HashMap, HashSet};

use super::*;
use crate::games::Schedule;
use crate::watch::flex::settled_slots;
use crate::watch::offers::Period;
use crate::watch::outlet::{Broadcast, Outlet};
use crate::watch::{FLEX_HISTORY, parse_history};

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
        out_base: HashMap::new(),
        out_factor: [1.0; 4],
        out_cross: 0.0,
        cross: crate::watch::CrossModel::default(),
        settled: HashSet::new(),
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
        assert_eq!(game.kind, Move::Into(Window::ThursdayNight));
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

/// A Bears game on CBS on a Sunday afternoon in week 15, then Bills at
/// Bears on Sunday night in week 16.
const NIGHT_CSV: &str = "game_id,season,game_type,week,gameday,gametime,away_team,away_score,home_team,home_score,location,result,spread_line,div_game
2026_15_CLE_CHI,2026,REG,15,2026-12-20,13:00,CLE,,CHI,,Home,,,0
2026_16_BUF_CHI,2026,REG,16,2026-12-27,20:20,BUF,,CHI,,Home,,,0
";

/// A model where every week-14-to-17 Sunday night game moves out with
/// chance `out`, to the other network than the rule says half the time.
fn out_model(out: f64) -> FlexModel {
    FlexModel {
        out_base: HashMap::from([((Window::SundayNight, 2), out)]),
        out_cross: 0.5,
        ..model(0.0)
    }
}

#[test]
fn a_sunday_night_game_moved_out_can_be_lost_from_the_plan() -> Result<(), String> {
    let schedule = Schedule::parse(NIGHT_CSV).map_err(|error| error.to_string())?;
    let season = schedule.latest_season().ok_or("no season")?;
    let games: Vec<&Game> = season.games().iter().collect();
    let watch = vec![
        on_cbs(games[0]),
        WatchGame {
            id: games[1].id.clone(),
            date: games[1].gameday,
            broadcasts: vec![Broadcast {
                outlet: Outlet::Nbc,
                reach: Reach::National,
            }],
        },
    ];
    let mut offers = offers();
    offers.push(offer("fox", &[Outlet::Fox], 1999));
    let plan = cheapest(&watch, &offers, FanMarket::In)?;
    // Paramount+ from Dec 20 and Peacock from Dec 27.
    assert_eq!(plan.total_cents, 899 + 1299);
    let risk = flex_risk(
        &out_model(0.4),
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
    assert_eq!(risk.risks.len(), 2);
    let to = |outlet| {
        risk.risks
            .iter()
            .find(|game| game.outlet == outlet)
            .ok_or("no such move")
    };
    // Buffalo is in the AFC, so the rule says CBS: Paramount+ still runs
    // that day, and the game needs nothing more.
    let cbs = to(Outlet::Cbs)?;
    assert!(!cbs.lost);
    assert_eq!((cbs.game, cbs.kind), (1, Move::Out(Window::SundayNight)));
    assert_eq!(cbs.date, date("2026-12-27"));
    assert!((cbs.chance - 0.2).abs() < 1e-9);
    assert_eq!(cbs.added_cents, 0);
    assert!(!cbs.worth_a_warning());
    // On FOX the plan as bought loses it: FOX for the month instead of
    // Peacock is $7.00 more.
    let fox = to(Outlet::Fox)?;
    assert!(fox.kind == Move::Out(Window::SundayNight) && fox.lost);
    assert_eq!(fox.added_cents, 700);
    assert!(fox.worth_a_warning());
    assert_eq!(risk.expected_cents, 140);
    Ok(())
}

#[test]
fn no_move_out_once_the_notice_period_has_passed() -> Result<(), String> {
    let schedule = Schedule::parse(NIGHT_CSV).map_err(|error| error.to_string())?;
    let season = schedule.latest_season().ok_or("no season")?;
    let games: Vec<&Game> = season.games().iter().collect();
    let watch: Vec<WatchGame> = games.iter().map(|game| on_cbs(game)).collect();
    let offers = offers();
    let plan = cheapest(&watch, &offers, FanMarket::In)?;
    // Dec 22: inside Sunday night's 6 days for week 16.
    let risk = flex_risk(
        &out_model(0.4),
        &FanGames {
            games: &watch,
            schedule: &games,
            offers: &offers,
            fan: FanMarket::In,
        },
        &plan,
        date("2026-12-22"),
        |_| 0.5,
    )?;
    assert!(risk.risks.is_empty());
    Ok(())
}

#[test]
fn the_plan_as_bought_shows_a_game_only_while_a_pass_runs() -> Result<(), String> {
    let schedule = Schedule::parse(CSV).map_err(|error| error.to_string())?;
    let season = schedule.latest_season().ok_or("no season")?;
    let watch: Vec<WatchGame> = season.games().iter().map(on_cbs).collect();
    let offers = offers();
    let plan = cheapest(&watch[..1], &offers, FanMarket::In)?;
    assert!(plan_shows(&plan, &offers, FanMarket::In, &watch[0]));
    // A week later is inside the same 30-day pass.
    assert!(plan_shows(&plan, &offers, FanMarket::In, &watch[1]));
    let later = WatchGame {
        date: date("2027-01-25"),
        ..watch[1].clone()
    };
    assert!(!plan_shows(&plan, &offers, FanMarket::In, &later));
    // Out of market, CBS's regional games need Sunday Ticket.
    assert!(!plan_shows(&plan, &offers, FanMarket::Out, &watch[0]));
    Ok(())
}

#[test]
fn a_cheaper_plan_hears_which_of_its_games_a_flex_would_take() -> Result<(), String> {
    let schedule = Schedule::parse(CSV).map_err(|error| error.to_string())?;
    let season = schedule.latest_season().ok_or("no season")?;
    let games: Vec<&Game> = season.games().iter().collect();
    let watch: Vec<WatchGame> = games.iter().map(|game| on_cbs(game)).collect();
    let offers = offers();
    let plan = cheapest(&watch, &offers, FanMarket::In)?;
    let fan_games = FanGames {
        games: &watch,
        schedule: &games,
        offers: &offers,
        fan: FanMarket::In,
    };
    // Paramount+ shows both; each could go to Prime Video on a Thursday,
    // which Paramount+ doesn't show: $8.99 to keep it.
    let losses = flex_losses(&model(0.3), &fan_games, &plan, date("2026-11-20"), |_| 0.5);
    assert_eq!(losses.len(), 2);
    for loss in &losses {
        assert!(loss.lost && loss.worth_a_warning());
        assert_eq!(loss.added_cents, 899);
    }
    // A move at 1 in 20 or less isn't named.
    let unlikely = flex_losses(&model(0.05), &fan_games, &plan, date("2026-11-20"), |_| 0.5);
    assert!(unlikely.is_empty());
    Ok(())
}

#[test]
fn a_switch_from_cbs_to_fox_can_lose_a_sunday_afternoon_game() -> Result<(), String> {
    let schedule = Schedule::parse(CSV).map_err(|error| error.to_string())?;
    let season = schedule.latest_season().ok_or("no season")?;
    let games: Vec<&Game> = season.games().iter().collect();
    let watch: Vec<WatchGame> = games.iter().map(|game| on_cbs(game)).collect();
    let mut offers = offers();
    offers.push(offer("fox", &[Outlet::Fox], 1999));
    let plan = cheapest(&watch, &offers, FanMarket::In)?;
    assert_eq!(plan.total_cents, 899);
    let model = FlexModel {
        cross: crate::watch::CrossModel {
            base: [0.0, 0.02],
            seasons: vec![2025],
        },
        ..model(0.0)
    };
    let risk = flex_risk(
        &model,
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
    let swaps: Vec<&GameRisk> = risk
        .risks
        .iter()
        .filter(|game| game.kind == Move::Cross)
        .collect();
    assert_eq!(swaps.len(), 2);
    for swap in swaps {
        assert_eq!(swap.outlet, Outlet::Fox);
        assert!((swap.chance - 0.02).abs() < 1e-9);
        // Paramount+ alone no longer shows it; a month of FOX keeps it.
        assert!(swap.lost);
        assert_eq!(swap.added_cents, 1999);
        // Under 1 in 20, so no line of its own; the CLI sums it up.
        assert!(!swap.worth_a_warning());
        assert_eq!(swap.date, games[swap.game].gameday);
    }
    // Week 16's notice (6 days) has passed on Dec 22; week 15's game too.
    let late = flex_risk(
        &model,
        &FanGames {
            games: &watch,
            schedule: &games,
            offers: &offers,
            fan: FanMarket::In,
        },
        &plan,
        date("2026-12-22"),
        |_| 0.5,
    )?;
    assert!(late.risks.is_empty());
    Ok(())
}

/// Every move the model gives the games of `csv` on `today`, as
/// `(game id, move code)`, for a fan of all of them.
fn moves(model: &FlexModel, csv: &str, today: &str) -> Result<Vec<(String, &'static str)>, String> {
    let schedule = Schedule::parse(csv).map_err(|error| error.to_string())?;
    let mut found = Vec::new();
    for (index, game) in schedule.games().iter().enumerate() {
        for risk in possible_moves(model, game, Some(Outlet::Fox), index, date(today), 0.5) {
            found.push((game.id.clone(), risk.kind.code()));
        }
    }
    Ok(found)
}

/// Every kind of move is likely, whatever the window.
fn everything_moves() -> FlexModel {
    let bands = [
        (Window::SundayNight, 1),
        (Window::SundayNight, 2),
        (Window::MondayNight, 0),
        (Window::ThursdayNight, 0),
    ];
    let rates: HashMap<(Window, u8), f64> = bands.into_iter().map(|band| (band, 0.3)).collect();
    FlexModel {
        base: rates.clone(),
        out_base: rates,
        ..model(0.0)
    }
}

/// The league moved Broncos at Patriots into week 17's Sunday night on
/// 2026-12-22. While its notice period ran on, to December 28,
/// the page still gave Lions at Bears a chance of moving there, and Eagles
/// at 49ers one of moving out of the slot it had left.
#[test]
fn no_game_moves_into_or_out_of_a_slot_a_flex_has_filled() -> Result<(), String> {
    let csv = "game_id,season,game_type,week,gameday,gametime,away_team,away_score,home_team,home_score,location,result,spread_line,div_game
2026_17_DET_CHI,2026,REG,17,2027-01-03,13:00,DET,,CHI,,Home,,,1
2026_17_DEN_NE,2026,REG,17,2027-01-03,13:00,DEN,,NE,,Home,,,0
2026_17_PHI_SF,2026,REG,17,2027-01-03,20:20,PHI,,SF,,Home,,,0
";
    let open = everything_moves();
    let before = moves(&open, csv, "2026-12-24")?;
    assert!(before.contains(&("2026_17_DET_CHI".into(), "SNF")));
    assert!(before.contains(&("2026_17_PHI_SF".into(), "SUN")));
    let settled = FlexModel {
        settled: settled_slots(&parse_history(FLEX_HISTORY)?),
        ..everything_moves()
    };
    assert_eq!(moves(&settled, csv, "2026-12-24")?, vec![]);
    // The same slot in nflverse's corrected schedule: the flexed game stays.
    let caught_up = csv
        .replace("13:00,DEN", "20:20,DEN")
        .replace("20:20,PHI", "16:25,PHI");
    assert_eq!(moves(&settled, &caught_up, "2026-12-24")?, vec![]);
    Ok(())
}

/// Each window, for any week: only the filled one closes, that week only.
#[test]
fn a_filled_slot_closes_only_its_own_window_and_week() -> Result<(), String> {
    let csv = "game_id,season,game_type,week,gameday,gametime,away_team,away_score,home_team,home_score,location,result,spread_line,div_game
2027_14_KC_MIA,2027,REG,14,2027-12-12,13:00,KC,,MIA,,Home,,,0
2027_15_BUF_DAL,2027,REG,15,2027-12-19,13:00,BUF,,DAL,,Home,,,0
";
    for filled in Window::ALL {
        let model = FlexModel {
            settled: HashSet::from([(2027, 14, filled)]),
            ..everything_moves()
        };
        let found = moves(&model, csv, "2027-11-01")?;
        for window in Window::ALL {
            let into = |id: &str| found.contains(&(id.to_owned(), window.code()));
            assert_eq!(into("2027_14_KC_MIA"), window != filled, "{window}");
            assert!(into("2027_15_BUF_DAL"), "{window}");
        }
    }
    Ok(())
}
