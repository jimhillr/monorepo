use super::*;
use crate::watch::{BROADCASTS_2026, FLEX_HISTORY, FLEX_SEASONS};

const SEASONS: &str = include_str!("../../fixtures/seasons.csv");
const KICKOFFS: &str = include_str!("../../fixtures/kickoffs.csv");

/// `seasons.csv` with the 2014 to 2025 kickoff times from `kickoffs.csv`, so
/// night games can be told from Sunday afternoon ones.
fn timed_schedule() -> Result<Schedule, String> {
    let schedule = Schedule::parse(SEASONS).map_err(|error| error.to_string())?;
    let mut times = HashMap::new();
    for line in KICKOFFS.lines().skip(1) {
        let (id, time) = line.split_once(',').ok_or("a kickoffs row")?;
        times.insert(
            id,
            time.parse::<crate::games::Kickoff>()
                .map_err(|error| format!("{id}: {error}"))?,
        );
    }
    let games = schedule
        .games()
        .iter()
        .map(|game| Game {
            gametime: times.get(game.id.as_str()).copied().or(game.gametime),
            ..game.clone()
        })
        .collect();
    Ok(Schedule::from_games(games))
}

/// The seasons the eval scores while fewer than
/// [`MIN_COMPLETE_SEASONS`] are marked complete: those since the 2016 rule
/// change (Sunday night flexes from week 5) that the history has rows for.
/// Provisional, since a season may be missing flexes.
const PROVISIONAL: std::ops::RangeInclusive<u16> = 2016..=2025;

/// Simulated seasons per week for the eval's stakes: enough to sort games
/// into stakes bins, few enough to keep the test quick.
const EVAL_SIMULATIONS: u32 = 100;

fn flex(season: u16, week: u8, id: &str, to: Window) -> Flex {
    Flex {
        season,
        week,
        game_id: id.into(),
        from: Outlet::Cbs,
        to,
        announced: None,
        source: "https://example.com".into(),
        checked: "2026-12-21".into(),
        replaced: None,
        replaced_to: None,
    }
}

fn candidate(season: u16, week: u8, id: &str, stakes: f64) -> Candidate {
    Candidate {
        season,
        week,
        game_id: id.into(),
        stakes,
        scheduled: None,
    }
}

fn night(season: u16, week: u8, id: &str, stakes: f64) -> Candidate {
    Candidate {
        scheduled: Some(Window::SundayNight),
        ..candidate(season, week, id, stakes)
    }
}

#[test]
fn committed_history_parses_and_names_real_games() -> Result<(), String> {
    let history = parse_history(FLEX_HISTORY)?;
    assert!(history.len() >= 20);
    let schedule = timed_schedule()?;
    for row in history.iter().filter(|row| row.season <= 2025) {
        let game = schedule
            .games()
            .iter()
            .find(|game| game.id == row.game_id)
            .ok_or_else(|| format!("{}: not in seasons.csv", row.game_id))?;
        assert_eq!(game.week, row.week, "{}", row.game_id);
    }
    let complete = parse_complete_seasons(FLEX_SEASONS)?;
    assert!(complete.iter().all(|season| *season >= 2006));
    Ok(())
}

/// [`settled_slots`] rests on this: a window filled by a flex stays filled.
#[test]
fn no_window_was_ever_flexed_twice_in_a_week() -> Result<(), String> {
    let history = parse_history(FLEX_HISTORY)?;
    assert_eq!(settled_slots(&history).len(), history.len());
    Ok(())
}

/// A game the season file moves (`gameday` and `gametime`) into a night
/// window must be in the history too, or other games keep a chance of
/// moving into a slot that is taken.
#[test]
fn every_game_the_season_file_moves_into_a_night_window_is_in_the_history() -> Result<(), String> {
    let file: toml::Value = toml::from_str(BROADCASTS_2026).map_err(|error| error.to_string())?;
    let entries = file.get("game").and_then(toml::Value::as_array);
    let settled = settled_slots(&parse_history(FLEX_HISTORY)?);
    let mut csv = "game_id,season,game_type,week,gameday,gametime,away_team,away_score,home_team,home_score,location,result,spread_line,div_game".to_owned();
    for entry in entries.ok_or("no games")? {
        let text = |key: &str| entry.get(key).and_then(toml::Value::as_str);
        let (Some(id), Some(day), Some(time)) = (text("id"), text("gameday"), text("gametime"))
        else {
            continue;
        };
        let [season, week, away, home] = id.split('_').collect::<Vec<_>>()[..] else {
            return Err(format!("{id}: not a game id"));
        };
        csv += &format!("\n{id},{season},REG,{week},{day},{time},{away},,{home},,Home,,,0");
    }
    let moved = Schedule::parse(&csv).map_err(|error| error.to_string())?;
    for game in moved.games() {
        if let Some(window) = Window::of(game) {
            assert!(
                settled.contains(&(game.season, game.week, window)),
                "{}: add its flex into {window} to data/flex/history.csv",
                game.id
            );
        }
    }
    Ok(())
}

#[test]
fn history_rejects_a_flex_the_rules_forbid() {
    let header = "season,week,game_id,from,to,announced,source,checked\n";
    let bad = [
        "2024,10,2024_10_DEN_KC,CBS,MNF,,https://x,2026-12-21",
        "2022,15,2022_15_NYG_WAS,FOX,TNF,,https://x,2026-12-21",
        "2024,16,2024_15_DEN_LAC,CBS,SNF,,https://x,2026-12-21",
        "2024,16,2024_16_DEN_LAC,NBC,SNF,,https://x,2026-12-21",
        "2024,16,2024_16_DEN_LAC,CBS,SNF,,,2026-12-21",
    ];
    for row in bad {
        assert!(parse_history(&format!("{header}{row}\n")).is_err(), "{row}");
    }
    let twice = format!(
        "{header}2024,16,2024_16_DEN_LAC,CBS,SNF,,https://x,2026-12-21\n2024,16,2024_16_DEN_LAC,CBS,SNF,,https://x,2026-12-21\n"
    );
    assert!(parse_history(&twice).is_err());
}

#[test]
fn windows_follow_the_2026_rules() {
    assert_eq!(Window::SundayNight.band(4), None);
    assert_eq!(Window::SundayNight.band(5), Some(0));
    assert_eq!(Window::SundayNight.band(12), Some(1));
    assert_eq!(Window::SundayNight.band(17), Some(2));
    assert_eq!(Window::SundayNight.band(18), None);
    assert_eq!(Window::MondayNight.band(11), None);
    assert_eq!(Window::ThursdayNight.band(13), Some(0));
    assert_eq!(Window::ThursdayNight.outlet(), Outlet::Prime);
    assert_eq!(Window::SundayNight.notice_days(13), 12);
    assert_eq!(Window::SundayNight.notice_days(14), 6);
    assert_eq!(Window::ThursdayNight.notice_days(14), 21);
    assert_eq!("MNF".parse(), Ok(Window::MondayNight));
}

#[test]
fn base_rate_is_flexes_over_candidates_and_stakes_lift_it() {
    // Two seasons of week 15: 10 Sunday games each, one flexed into Sunday
    // night, always a high-stakes game.
    let mut candidates = Vec::new();
    for season in [2023, 2024] {
        for game in 0..10 {
            let stakes = if game == 0 { 0.9 } else { 0.1 };
            candidates.push(candidate(
                season,
                15,
                &format!("{season}_15_G{game}"),
                stakes,
            ));
        }
    }
    let history = [
        flex(2023, 15, "2023_15_G0", Window::SundayNight),
        flex(2024, 15, "2024_15_G0", Window::SundayNight),
    ];
    let model = fit(&history, &candidates, &[2023, 2024]);
    assert!((model.base_rate(Window::SundayNight, 15) - 0.1).abs() < 1e-9);
    assert!(model.base_rate(Window::MondayNight, 15).abs() < 1e-9);
    let high = model.chance(Window::SundayNight, 15, 0.9);
    let low = model.chance(Window::SundayNight, 15, 0.1);
    assert!(high > 0.1 && low < 0.1, "{high} {low}");
    assert!(high <= MAX_CHANCE);
    // A week no window takes has no chance.
    assert!(model.chance(Window::SundayNight, 3, 0.9).abs() < 1e-9);
}

#[test]
fn a_season_left_out_of_the_fit_teaches_nothing() {
    let candidates = [
        candidate(2023, 15, "2023_15_A", 0.5),
        candidate(2024, 15, "2024_15_A", 0.5),
    ];
    let history = [flex(2024, 15, "2024_15_A", Window::SundayNight)];
    let model = fit(&history, &candidates, &[2023]);
    assert!(model.base_rate(Window::SundayNight, 15).abs() < 1e-9);
}

#[test]
fn stakes_bins_split_at_the_edges() {
    assert_eq!(stakes_bin(0.0), 0);
    assert_eq!(stakes_bin(0.25), 1);
    assert_eq!(stakes_bin(0.6), 2);
    assert_eq!(stakes_bin(1.0), 3);
}

/// The eval (BEAR-013 flex model): fitted on the seasons before each one
/// and scored on it, the model must beat the base rate alone. It scores
/// the complete seasons once there are enough of them, and until then the
/// provisional ones.
#[test]
fn flex_model_beats_the_base_rate_on_held_out_seasons() -> Result<(), String> {
    let schedule = timed_schedule()?;
    let history = parse_history(FLEX_HISTORY)?;
    let complete = parse_complete_seasons(FLEX_SEASONS)?;
    let seasons: Vec<u16> = if complete.len() >= MIN_COMPLETE_SEASONS {
        complete
            .into_iter()
            .filter(|season| *season <= 2025)
            .collect()
    } else {
        PROVISIONAL.collect()
    };
    let candidates = candidates(&schedule, &seasons, &history, |year, week| {
        simulated_playoff_odds(&schedule, year, week, EVAL_SIMULATIONS)
    })
    .map_err(|error| error.to_string())?;
    let scores = held_out(&history, &candidates, &seasons);
    for (way, held) in [("into", scores.into), ("out of", scores.out)] {
        eprintln!(
            "flex {way} held out on {seasons:?}: {} chances, model {:.5}, base rate {:.5}",
            held.scored, held.model, held.base_rate
        );
    }
    let all = fit(&history, &candidates, &seasons);
    let mut base: Vec<_> = all.base.iter().collect();
    base.sort_by_key(|(key, _)| **key);
    eprintln!("base rates {base:?}, stakes factors {:?}", all.factor);
    let mut out: Vec<_> = all.out_base.iter().collect();
    out.sort_by_key(|(key, _)| **key);
    eprintln!(
        "out base rates {out:?}, stakes factors {:?}, other network {:.3}",
        all.out_factor, all.out_cross
    );
    assert!(scores.into.scored > 1_000, "{}", scores.into.scored);
    assert!(scores.into.model <= scores.into.base_rate, "{scores:?}");
    assert!(scores.out.scored > 100, "{}", scores.out.scored);
    assert!(scores.out.model <= scores.out.base_rate, "{scores:?}");
    Ok(())
}

#[test]
fn candidates_leave_out_week_17_while_it_was_the_last_week() -> Result<(), String> {
    let schedule = timed_schedule()?;
    let found = candidates(&schedule, &[2020, 2021], &[], |_, _| {
        Ok::<_, String>(HashMap::new())
    })?;
    let week_17 = |season| {
        found
            .iter()
            .filter(|candidate| candidate.season == season && candidate.week == 17)
            .count()
    };
    assert_eq!(week_17(2020), 0);
    assert!(week_17(2021) > 10, "{}", week_17(2021));
    Ok(())
}

#[test]
fn history_names_the_game_each_flex_replaced_in_complete_seasons() -> Result<(), String> {
    let history = parse_history(FLEX_HISTORY)?;
    let complete = parse_complete_seasons(FLEX_SEASONS)?;
    let schedule = timed_schedule()?;
    for row in history.iter().filter(|row| complete.contains(&row.season)) {
        let replaced = row
            .replaced
            .as_ref()
            .ok_or_else(|| format!("{}: no replaced game", row.game_id))?;
        let game = schedule
            .games()
            .iter()
            .find(|game| &game.id == replaced)
            .ok_or_else(|| format!("{replaced}: not in seasons.csv"))?;
        // As the schedule ended up, the replaced game is a Sunday
        // afternoon game.
        assert!(crate::watch::is_sunday_afternoon(game), "{replaced}");
    }
    Ok(())
}

#[test]
fn history_rejects_a_replaced_game_from_another_week() {
    let header = "season,week,game_id,from,to,announced,source,checked,replaced,replaced_to\n";
    let good = "2024,11,2024_11_CIN_LAC,CBS,SNF,,https://x,2026-12-22,2024_11_IND_NYJ,CBS";
    assert!(parse_history(&format!("{header}{good}\n")).is_ok());
    let bad = [
        "2024,11,2024_11_CIN_LAC,CBS,SNF,,https://x,2026-12-22,2024_12_IND_NYJ,CBS",
        "2024,11,2024_11_CIN_LAC,CBS,SNF,,https://x,2026-12-22,2024_11_IND_NYJ,NBC",
        "2024,11,2024_11_CIN_LAC,CBS,SNF,,https://x,2026-12-22,2024_11_IND_NYJ,",
    ];
    for row in bad {
        assert!(parse_history(&format!("{header}{row}\n")).is_err(), "{row}");
    }
}

#[test]
fn out_rate_is_games_moved_out_over_games_scheduled_and_low_stakes_lift_it() {
    // Two seasons of week 15 Sunday nights; each season's low-stakes game
    // was moved out for a flex, the high-stakes one never.
    let mut candidates = Vec::new();
    let mut history = Vec::new();
    for season in [2023, 2024] {
        for (game, stakes) in [(0, 0.1), (1, 0.9)] {
            candidates.push(night(season, 15, &format!("{season}_15_N{game}"), stakes));
        }
        candidates.push(candidate(season, 15, &format!("{season}_15_A0"), 0.9));
        let mut row = flex(season, 15, &format!("{season}_15_A0"), Window::SundayNight);
        row.replaced = Some(format!("{season}_15_N0"));
        row.replaced_to = Some(Outlet::Cbs);
        history.push(row);
    }
    let model = fit(&history, &candidates, &[2023, 2024]);
    assert!((model.out_base_rate(Window::SundayNight, 15) - 0.5).abs() < 1e-9);
    assert!(model.out_base_rate(Window::MondayNight, 15).abs() < 1e-9);
    let low = model.chance_out(Window::SundayNight, 15, 0.1);
    let high = model.chance_out(Window::SundayNight, 15, 0.9);
    assert!(low > 0.5 && high < 0.5, "{low} {high}");
    // Night games don't count toward flexes in.
    assert!((model.base_rate(Window::SundayNight, 15) - 1.0).abs() < 1e-9);
    // Made-up ids name no team, so no network share is known.
    assert!(model.out_cross.abs() < 1e-9);
}

#[test]
fn cross_share_counts_replaced_games_sent_to_the_other_network() {
    let mut rows = Vec::new();
    for (id, to) in [
        ("2018_14_PIT_OAK", Outlet::Fox),
        ("2018_14_SF_SEA", Outlet::Fox),
    ] {
        let mut row = flex(2018, 14, "2018_14_LA_CHI", Window::SundayNight);
        row.replaced = Some(id.into());
        row.replaced_to = Some(to);
        rows.push(row);
    }
    let model = fit(&rows, &[], &[2018]);
    assert!((model.out_cross - 0.5).abs() < 1e-9);
    assert_eq!(rule_network("OAK"), Some(Outlet::Cbs));
    assert_eq!(rule_network("SF"), Some(Outlet::Fox));
}

#[test]
fn candidates_put_flexes_back_where_they_were_scheduled() -> Result<(), String> {
    let schedule = timed_schedule()?;
    let history = parse_history(FLEX_HISTORY)?;
    let found = candidates(&schedule, &[2024], &history, |_, _| {
        Ok::<_, String>(HashMap::new())
    })?;
    let scheduled = |id: &str| {
        found
            .iter()
            .find(|candidate| candidate.game_id == id)
            .map(|candidate| candidate.scheduled)
    };
    // Flexed into Sunday night in week 11, replacing Colts at Jets.
    assert_eq!(scheduled("2024_11_CIN_LAC"), Some(None));
    assert_eq!(
        scheduled("2024_11_IND_NYJ"),
        Some(Some(Window::SundayNight))
    );
    // Flexed into Thursday night in week 16, replacing Browns at Bengals.
    assert_eq!(scheduled("2024_16_DEN_LAC"), Some(None));
    assert_eq!(
        scheduled("2024_16_CLE_CIN"),
        Some(Some(Window::ThursdayNight))
    );
    // A Monday night game; Thanksgiving night is never flexed, so it isn't
    // a candidate.
    assert_eq!(scheduled("2024_15_ATL_LV"), Some(Some(Window::MondayNight)));
    assert_eq!(scheduled("2024_13_MIA_GB"), None);
    Ok(())
}
