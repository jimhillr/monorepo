use super::*;
use crate::watch::{FLEX_HISTORY, FLEX_SEASONS};

const SEASONS: &str = include_str!("../../fixtures/seasons.csv");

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
    }
}

fn candidate(season: u16, week: u8, id: &str, stakes: f64) -> Candidate {
    Candidate {
        season,
        week,
        game_id: id.into(),
        stakes,
    }
}

#[test]
fn committed_history_parses_and_names_real_games() -> Result<(), String> {
    let history = parse_history(FLEX_HISTORY)?;
    assert!(history.len() >= 20);
    let schedule = Schedule::parse(SEASONS).map_err(|error| error.to_string())?;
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
    let schedule = Schedule::parse(SEASONS).map_err(|error| error.to_string())?;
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
    eprintln!(
        "flex held out on {seasons:?}: {} chances, model {:.5}, base rate {:.5}",
        scores.scored, scores.model, scores.base_rate
    );
    let all = fit(&history, &candidates, &seasons);
    let mut base: Vec<_> = all.base.iter().collect();
    base.sort_by_key(|(key, _)| **key);
    eprintln!("base rates {base:?}, stakes factors {:?}", all.factor);
    assert!(scores.scored > 1_000, "{}", scores.scored);
    assert!(scores.model <= scores.base_rate, "{scores:?}");
    Ok(())
}

#[test]
fn candidates_leave_out_week_17_while_it_was_the_last_week() -> Result<(), String> {
    let schedule = Schedule::parse(SEASONS).map_err(|error| error.to_string())?;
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
