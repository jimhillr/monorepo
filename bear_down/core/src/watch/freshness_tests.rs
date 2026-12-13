//! Tests for the watch freshness checks.

use super::*;
use crate::games::Schedule;
use crate::watch::offers::parse_offers;

const HEADER: &str = "game_id,season,game_type,week,gameday,gametime,away_team,away_score,home_team,home_score,location,result,spread_line,div_game";

/// One `games.csv` row; `score` is `"20-17"` for a played game, `""` if not.
fn row(id: &str, week: u8, day: &str, time: &str, score: &str) -> String {
    let (away_score, home_score) = score.split_once('-').unwrap_or(("", ""));
    let teams: Vec<&str> = id.split('_').skip(2).collect();
    format!(
        "{id},2026,REG,{week},{day},{time},{},{away_score},{},{home_score},Home,,,0",
        teams[0], teams[1]
    )
}

fn schedule(rows: &[String]) -> Result<Schedule, String> {
    let csv = std::iter::once(HEADER.to_owned())
        .chain(rows.iter().cloned())
        .collect::<Vec<_>>()
        .join("\n");
    Schedule::parse(&csv).map_err(|error| error.to_string())
}

fn date(text: &str) -> Result<Date, String> {
    text.parse()
}

/// A season file listing `games` on NBC.
fn season_file(games: &[&str]) -> Result<SeasonFile, String> {
    let entries = games
        .iter()
        .map(|id| {
            format!(
                "[[game]]\nid = \"{id}\"\noutlets = [\"NBC\"]\nsource = \"https://example.com\"\nchecked = \"2026-12-05\"\n"
            )
        })
        .collect::<Vec<_>>()
        .concat();
    SeasonFile::parse(&format!("season = 2026\n{entries}"))
}

/// Offers checked on each of `dates`, with ids `a`, `b`, ...
fn offers(dates: &[&str]) -> Result<Vec<Offer>, String> {
    let text = dates
        .iter()
        .zip('a'..)
        .map(|(checked, id)| {
            format!(
                "[[offer]]\nid = \"{id}\"\nname = \"{id}\"\ncarries = [\"NBC\"]\nprice_cents = 999\nperiod = \"month\"\nsource = \"https://example.com\"\nvendor_page = true\nchecked = \"{checked}\"\n"
            )
        })
        .collect::<Vec<_>>()
        .concat();
    parse_offers(&text)
}

/// A season with a played opener and a Sunday afternoon game to come.
fn in_progress() -> Result<Schedule, String> {
    schedule(&[
        row("2026_01_KC_CHI", 1, "2026-09-13", "13:00", "20-17"),
        row("2026_15_KC_CHI", 15, "2026-12-13", "13:00", ""),
    ])
}

#[test]
fn freshness_flags_prices_over_45_days_in_season() -> Result<(), String> {
    let schedule = in_progress()?;
    let season = schedule.latest_season().ok_or("no season")?;
    let offers = offers(&["2026-10-28", "2026-10-29", "2026-10-01", "2026-12-05"])?;
    let report = freshness(&season, &season_file(&[])?, &offers, date("2026-12-13")?)?;
    assert!(report.in_season);
    // 46 and 73 days old are flagged, oldest first; 45 days is still fine.
    assert_eq!(
        report.stale_offers,
        [
            StaleOffer {
                id: "c".into(),
                checked: date("2026-10-01")?,
                age_days: 73,
            },
            StaleOffer {
                id: "a".into(),
                checked: date("2026-10-28")?,
                age_days: 46,
            },
        ]
    );
    assert_eq!(report.games_without_outlet, Vec::<String>::new());
    Ok(())
}

#[test]
fn freshness_flags_games_without_an_outlet() -> Result<(), String> {
    let schedule = schedule(&[
        row("2026_16_GB_CHI", 16, "2026-12-20", "13:00", ""),
        row("2026_16_DEN_KC", 16, "2026-12-19", "20:15", ""),
        row("2026_16_MIN_DET", 16, "2026-12-21", "20:15", ""),
        row("2026_15_LA_SF", 15, "2026-12-17", "20:15", ""),
        row("2026_17_CHI_GB", 17, "2027-01-03", "13:00", ""),
        row("2026_18_CHI_DET", 18, "2027-01-10", "13:00", ""),
    ])?;
    let season = schedule.latest_season().ok_or("no season")?;
    let file = season_file(&["2026_16_MIN_DET"])?;
    let report = freshness(&season, &file, &[], date("2026-12-13")?)?;
    // The Sunday afternoon game has the rule, Monday night the file; the
    // Thursday and Saturday games have neither. Week 18 isn't set yet.
    assert_eq!(
        report.games_without_outlet,
        ["2026_15_LA_SF", "2026_16_DEN_KC"]
    );
    Ok(())
}

#[test]
fn the_last_week_counts_once_the_week_before_is_played() -> Result<(), String> {
    let schedule = schedule(&[
        row("2026_17_CHI_GB", 17, "2027-01-03", "13:00", "20-17"),
        row("2026_18_CHI_DET", 18, "2027-01-10", "13:00", ""),
        row("2026_18_GB_MIN", 18, "2027-01-09", "16:30", ""),
    ])?;
    let season = schedule.latest_season().ok_or("no season")?;
    let file = season_file(&["2026_18_GB_MIN"])?;
    let report = freshness(&season, &file, &[], date("2027-01-04")?)?;
    // A Sunday afternoon slot in the last week still needs the file.
    assert_eq!(report.games_without_outlet, ["2026_18_CHI_DET"]);
    Ok(())
}

#[test]
fn out_of_season_nothing_is_reported() -> Result<(), String> {
    let offers = offers(&["2026-01-01"])?;
    let file = season_file(&[])?;
    // Months before the first game.
    let upcoming = schedule(&[row("2026_01_LA_SF", 1, "2026-09-10", "20:20", "")])?;
    let season = upcoming.latest_season().ok_or("no season")?;
    let report = freshness(&season, &file, &offers, date("2026-08-26")?)?;
    assert!(!report.in_season);
    assert!(report.stale_offers.is_empty() && report.games_without_outlet.is_empty());
    // Two weeks before it, fans are planning.
    let report = freshness(&season, &file, &offers, date("2026-08-27")?)?;
    assert!(report.in_season);
    assert_eq!(report.stale_offers.len(), 1);
    assert_eq!(report.games_without_outlet, ["2026_01_LA_SF"]);
    // Every game played.
    let over = schedule(&[row("2026_01_LA_SF", 1, "2026-09-10", "20:20", "20-17")])?;
    let season = over.latest_season().ok_or("no season")?;
    assert!(!freshness(&season, &file, &offers, date("2026-12-13")?)?.in_season);
    Ok(())
}
