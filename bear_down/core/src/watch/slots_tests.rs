use super::*;
use crate::watch::BROADCASTS_2026;

const HEADER: &str = "game_id,season,game_type,week,gameday,gametime,away_team,away_score,home_team,home_score,location,result,spread_line,div_game";

/// Unplayed 2026 games as `(id, day, time)`; a score plays one.
fn schedule(rows: &[(&str, &str, &str, &str)]) -> Result<Schedule, String> {
    let mut csv = HEADER.to_owned();
    for (id, day, time, score) in rows {
        let parts: Vec<&str> = id.split('_').collect();
        let (away, home) = score.split_once('-').unwrap_or(("", ""));
        csv += &format!(
            "\n{id},2026,REG,{},{day},{time},{},{away},{},{home},Home,,,0",
            parts[1], parts[2], parts[3]
        );
    }
    Schedule::parse(&csv).map_err(|error| error.to_string())
}

fn slot(schedule: &Schedule, id: &str) -> Option<String> {
    let game = schedule.games().iter().find(|game| game.id == id)?;
    let time = game
        .gametime
        .map_or_else(|| "none".to_owned(), |time| time.to_string());
    Some(format!("{} {time}", game.gameday))
}

fn to_check(schedule: &Schedule, file: &SeasonFile) -> Vec<String> {
    schedule
        .latest_season()
        .map(|season| kickoffs_to_check(&season, file))
        .unwrap_or_default()
}

/// The four games the league moved on 2026-12-22, as nflverse had them on
/// 2026-12-24.
const WEEK_17: [(&str, &str, &str, &str); 4] = [
    ("2026_17_WAS_JAX", "2027-01-03", "13:00", ""),
    ("2026_17_KC_LAC", "2027-01-03", "13:00", ""),
    ("2026_17_DEN_NE", "2027-01-03", "13:00", ""),
    ("2026_17_PHI_SF", "2027-01-03", "20:20", ""),
];

#[test]
fn week_17_moved_games_get_the_leagues_slots() -> Result<(), String> {
    let file = SeasonFile::parse(BROADCASTS_2026)?;
    let before = schedule(&WEEK_17)?;
    // The channels alone show that something is wrong.
    assert_eq!(to_check(&before, &file).len(), 4);
    let after = with_league_slots(&before, &file);
    for (id, expected) in [
        ("2026_17_WAS_JAX", "2027-01-02 16:30"),
        ("2026_17_KC_LAC", "2027-01-02 20:00"),
        ("2026_17_DEN_NE", "2027-01-03 20:20"),
        ("2026_17_PHI_SF", "2027-01-03 16:25"),
    ] {
        assert_eq!(slot(&after, id).as_deref(), Some(expected), "{id}");
    }
    assert_eq!(to_check(&after, &file), Vec::<String>::new());
    // In date order again, as a schedule always is.
    let days: Vec<Date> = after.games().iter().map(|game| game.gameday).collect();
    assert!(days.is_sorted());
    Ok(())
}

#[test]
fn a_correction_stops_once_nflverse_shows_anything_else() -> Result<(), String> {
    let file = SeasonFile::parse(BROADCASTS_2026)?;
    // Caught up, moved again since, or played.
    let rows = [
        ("2026_17_WAS_JAX", "2027-01-02", "16:30", ""),
        ("2026_17_KC_LAC", "2027-01-04", "17:00", ""),
        ("2026_17_DEN_NE", "2027-01-03", "13:00", "20-17"),
    ];
    let before = schedule(&rows)?;
    assert_eq!(with_league_slots(&before, &file), before);
    Ok(())
}

#[test]
fn the_last_weeks_placeholder_time_is_dropped_until_the_week_is_set() -> Result<(), String> {
    let file = SeasonFile::parse("season = 2026")?;
    let placeholder = schedule(&[
        ("2026_17_KC_LAC", "2027-01-03", "13:00", ""),
        ("2026_18_CHI_MIN", "2027-01-10", "13:00", ""),
        ("2026_18_DET_GB", "2027-01-10", "13:00", ""),
    ])?;
    let unset = with_league_slots(&placeholder, &file);
    assert_eq!(
        slot(&unset, "2026_18_CHI_MIN").as_deref(),
        Some("2027-01-10 none")
    );
    assert_eq!(
        slot(&unset, "2026_17_KC_LAC").as_deref(),
        Some("2027-01-03 13:00")
    );
    // Nothing to do about it before week 17 is played.
    assert_eq!(to_check(&unset, &file), Vec::<String>::new());

    let set = schedule(&[
        ("2026_18_CHI_MIN", "2027-01-10", "13:00", ""),
        ("2026_18_DET_GB", "2027-01-09", "20:00", ""),
    ])?;
    assert_eq!(with_league_slots(&set, &file), set);

    // One game's slot known from the season file, the rest still unset
    // after week 17: those need a look.
    let file = SeasonFile::parse(
        "season = 2026\n[[game]]\nid = \"2026_18_DET_GB\"\noutlets = [\"ESPN\", \"ABC\"]\n\
         gameday = \"2027-01-09\"\ngametime = \"20:00\"\nmoved_from = \"2027-01-10 13:00\"\n\
         source = \"https://example.com\"\nchecked = \"2027-01-04\"\n",
    )?;
    let played = schedule(&[
        ("2026_17_KC_LAC", "2027-01-02", "20:00", "20-17"),
        ("2026_18_CHI_MIN", "2027-01-10", "13:00", ""),
        ("2026_18_DET_GB", "2027-01-10", "13:00", ""),
    ])?;
    let half = with_league_slots(&played, &file);
    assert_eq!(
        slot(&half, "2026_18_DET_GB").as_deref(),
        Some("2027-01-09 20:00")
    );
    assert_eq!(to_check(&half, &file), ["2026_18_CHI_MIN"]);
    Ok(())
}

#[test]
fn a_channel_that_cant_show_the_slot_is_flagged() -> Result<(), String> {
    let flagged = |outlet: &str, regional: bool, day: &str, time: &str| {
        let file = SeasonFile::parse(&format!(
            "season = 2026\n[[game]]\nid = \"2026_15_KC_CHI\"\noutlets = [\"{outlet}\"]\n\
             regional = {regional}\nsource = \"https://example.com\"\nchecked = \"2026-12-05\"\n"
        ))?;
        let schedule = schedule(&[("2026_15_KC_CHI", day, time, "")])?;
        Ok::<bool, String>(!to_check(&schedule, &file).is_empty())
    };
    let (saturday, sunday) = ("2026-12-19", "2026-12-20");
    for (outlet, regional, day, time, expected) in [
        ("NBC", false, sunday, "13:00", true),
        ("PEACOCK", false, sunday, "13:00", true),
        ("FOX", true, sunday, "20:20", true),
        ("CBS", false, sunday, "20:20", true),
        ("CBS", true, saturday, "16:30", true),
        ("NBC", false, sunday, "20:20", false),
        ("NBC", false, saturday, "16:30", false),
        ("FOX", false, saturday, "17:00", false),
        ("FOX", true, sunday, "16:25", false),
        ("NFLN", false, sunday, "09:30", false),
    ] {
        assert_eq!(
            flagged(outlet, regional, day, time)?,
            expected,
            "{outlet} {day} {time}"
        );
    }
    Ok(())
}
