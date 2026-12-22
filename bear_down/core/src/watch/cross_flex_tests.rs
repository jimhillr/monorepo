use std::collections::HashMap;

use super::*;
use crate::games::Schedule;
use crate::watch::flex::candidates;
use crate::watch::{FLEX_CROSS, FLEX_SEASONS, parse_complete_seasons};

const SEASONS: &str = include_str!("../../fixtures/seasons.csv");
const KICKOFFS: &str = include_str!("../../fixtures/kickoffs.csv");

/// `seasons.csv` with kickoff times, as the flex tests build it.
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
        .map(|game| crate::games::Game {
            gametime: times.get(game.id.as_str()).copied().or(game.gametime),
            ..game.clone()
        })
        .collect();
    Ok(Schedule::from_games(games))
}

/// The complete seasons up to 2025 and every candidate in them (stakes
/// play no part in the cross-flex model, so none are simulated).
fn complete_candidates() -> Result<(Schedule, Vec<u16>, Vec<Candidate>), String> {
    let schedule = timed_schedule()?;
    let seasons: Vec<u16> = parse_complete_seasons(FLEX_SEASONS)?
        .into_iter()
        .filter(|season| *season <= 2025)
        .collect();
    let found = candidates(&schedule, &seasons, &[], |_, _| {
        Ok::<_, String>(HashMap::new())
    })?;
    Ok((schedule, seasons, found))
}

#[test]
fn committed_cross_flexes_parse_and_are_sunday_afternoon_games() -> Result<(), String> {
    let cross = parse_cross(FLEX_CROSS)?;
    assert!(cross.len() >= 30, "{}", cross.len());
    let schedule = timed_schedule()?;
    for row in &cross {
        let game = schedule
            .games()
            .iter()
            .find(|game| game.id == row.game_id)
            .ok_or_else(|| format!("{}: not in seasons.csv", row.game_id))?;
        assert_eq!(game.week, row.week, "{}", row.game_id);
        assert!(
            crate::watch::is_sunday_afternoon(game),
            "{}: not a Sunday afternoon game",
            row.game_id
        );
    }
    Ok(())
}

#[test]
fn cross_rows_the_rules_forbid_are_refused() {
    let header = "season,week,game_id,from,to,source,checked\n";
    let bad = [
        "2024,4,2024_04_DEN_NYJ,CBS,FOX,https://x,2026-12-22",
        "2024,18,2024_18_DEN_KC,CBS,FOX,https://x,2026-12-22",
        "2024,10,2024_10_DEN_KC,CBS,CBS,https://x,2026-12-22",
        "2024,10,2024_10_DEN_KC,CBS,NBC,https://x,2026-12-22",
        "2024,10,2024_11_DEN_KC,CBS,FOX,https://x,2026-12-22",
        "2024,10,2024_10_DEN_KC,CBS,FOX,,2026-12-22",
    ];
    for row in bad {
        assert!(parse_cross(&format!("{header}{row}\n")).is_err(), "{row}");
    }
    let row = "2024,10,2024_10_DEN_KC,CBS,FOX,https://x,2026-12-22\n";
    assert!(parse_cross(&format!("{header}{row}")).is_ok());
    assert!(parse_cross(&format!("{header}{row}{row}")).is_err());
}

#[test]
fn bands_and_notice_follow_the_sunday_night_rules() {
    assert_eq!(cross_band(4), None);
    assert_eq!(cross_band(5), Some(0));
    assert_eq!(cross_band(10), Some(0));
    assert_eq!(cross_band(11), Some(1));
    assert_eq!(cross_band(17), Some(1));
    assert_eq!(cross_band(18), None);
    assert_eq!(cross_notice_days(13), 12);
    assert_eq!(cross_notice_days(14), 6);
}

#[test]
fn the_rate_is_the_share_of_afternoon_games_switched() {
    let candidate = |id: &str, week, scheduled| Candidate {
        season: 2024,
        week,
        game_id: id.into(),
        stakes: 0.5,
        scheduled,
    };
    let candidates = vec![
        candidate("2024_12_A_B", 12, None),
        candidate("2024_12_C_D", 12, None),
        candidate("2024_12_E_F", 12, None),
        candidate("2024_12_G_H", 12, None),
        candidate("2024_12_I_J", 12, Some(Window::SundayNight)),
        candidate("2024_06_K_L", 6, None),
    ];
    let cross = vec![CrossFlex {
        season: 2024,
        week: 12,
        game_id: "2024_12_A_B".into(),
        from: Outlet::Cbs,
        to: Outlet::Fox,
        source: "https://example.com".into(),
        checked: "2026-12-22".into(),
    }];
    let model = fit_cross(&cross, &candidates, &[2024]);
    // 1 of the 4 afternoon games in weeks 11 to 17; the night game
    // doesn't count.
    assert!((model.chance(12) - 0.25).abs() < 1e-9);
    assert!(model.chance(6).abs() < 1e-9);
    assert!(model.chance(18).abs() < 1e-9);
}

/// The eval (BEAR-013 cross-flexes): fitted on the seasons before each one
/// and scored on it, the model must beat one flat rate from all of them.
#[test]
fn cross_model_beats_one_flat_rate_on_held_out_seasons() -> Result<(), String> {
    let (_, seasons, candidates) = complete_candidates()?;
    let cross = parse_cross(FLEX_CROSS)?;
    let scores = held_out_cross(&cross, &candidates, &seasons);
    let all = fit_cross(&cross, &candidates, &seasons);
    eprintln!(
        "cross-flex held out on {seasons:?}: {} games, model {:.5}, flat {:.5}; now {:?} from {:?}",
        scores.scored, scores.model, scores.flat, all.base, all.seasons
    );
    assert!(scores.scored > 1_000, "{}", scores.scored);
    assert!(scores.model <= scores.flat, "{scores:?}");
    Ok(())
}
