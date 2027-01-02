use bear_down_core::Schedule;

use super::*;

/// The Bears' page with its scripts, built at `built_at` with the 2024
/// season as it stood before `week`.
fn built(week: u8, built_at: &str) -> anyhow::Result<String> {
    let csv = include_str!("../../../core/fixtures/seasons.csv");
    let schedule = Schedule::parse(csv)?.as_of(2024, week)?;
    let season = schedule.season(2024).context("no 2024 season")?;
    let pages = contents(&Matchups::new(&season), Some(&season), built_at);
    let (team, content) = pages
        .iter()
        .find(|(team, _)| *team == Some("CHI"))
        .context("no Bears")?;
    Ok(shell(*team, content, &scripts(*team, content, built_at)))
}

#[test]
fn a_page_takes_newer_matchups_and_says_when_a_final_is_missing() -> anyhow::Result<()> {
    let html = built(18, "2025-01-01T12:00:00Z")?;
    assert!(html.contains(
        "<script src=\"/newer.js\" data-from=\"/api/matchups/CHI\" data-built-at=\"2025-01-01T12:00:00Z\" defer></script>"
    ));
    // Week 18 opens on Saturday, Jan 4; the fixture has no kickoff time, so
    // its final is late four hours after that day ends, and a page built
    // before that only says so then.
    assert!(html.contains("data-stale-after=\"2025-01-05T08:59:00Z\" hidden>"));
    assert!(html.contains("so these matchups may be missing its result"));
    assert!(html.contains("<script src=\"/stale.js\" defer></script>"));
    Ok(())
}

#[test]
fn a_page_with_no_answers_yet_has_no_final_to_miss() -> anyhow::Result<()> {
    let html = built(5, "2024-10-01T12:00:00Z")?;
    assert!(html.contains("data-from=\"/api/matchups/CHI\""));
    assert!(!html.contains("data-stale-after") && !html.contains("/stale.js"));
    Ok(())
}
