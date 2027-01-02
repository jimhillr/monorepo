use bear_down_core::Schedule;

use super::*;

/// Every 2002 to 2025 game; see `core/fixtures/README.md`.
const SEASONS: &str = include_str!("../../../core/fixtures/seasons.csv");

/// The 2024 season as it stood before `week`.
fn before(week: u8) -> anyhow::Result<Matchups> {
    let schedule = Schedule::parse(SEASONS)?.as_of(2024, week)?;
    let season = schedule.season(2024).context("no 2024 season")?;
    Ok(Matchups::new(&season))
}

const BUILT: &str = "2025-01-01T12:00:00Z";

#[test]
fn a_team_page_says_who_it_can_meet_and_how() -> anyhow::Result<()> {
    let matchups = before(18)?;
    let html = team(&matchups, "DEN", BUILT);
    assert!(html.contains("<h1>Who can the Broncos meet in the playoffs?</h1>"));
    assert!(html.contains("<a href=\"/matchups/DEN\" aria-current=\"page\">Matchups</a>"));
    // The game that came: the Broncos, seventh, at the Bills, second.
    let bills = html
        .split("<details class=\"report-game\" id=\"buf\">")
        .nth(1)
        .and_then(|rest| rest.split("</div></details>").next())
        .context("no Bills")?;
    assert!(bills.contains("<h3>Buffalo Bills</h3>"));
    assert!(bills.contains("Broncos No. 7, Bills No. 2 <span class=\"when\">wild card</span>"));
    assert!(
        bills.contains(
            "<li>Wild card round, at the Bills' home. The seeds alone set this game.</li>"
        )
    );
    assert!(bills.contains("<p>One way the season ends on these seeds:</p>"));
    assert!(bills.contains("<li>The Broncos finish 10-7: beat the Chiefs.</li>"));
    // The Chiefs had the bye and the Broncos could only be seventh: the
    // divisional round or never, and each "never" says why.
    let chiefs = html
        .split("id=\"kc\">")
        .nth(1)
        .and_then(|rest| rest.split("</div></details>").next())
        .context("no Chiefs")?;
    assert!(chiefs.contains("<span class=\"when\">Divisional</span>"));
    assert!(chiefs.contains(
        "<li><strong>Wild card round:</strong> can't happen, in none of the 65,536 ways the games left can go.</li>"
    ));
    assert!(chiefs.contains("In the wild card round, the Broncos beat the No. 2 seed."));
    // The other conference: the Super Bowl, with a way for both to get in,
    // or none needed.
    assert!(html.contains("<h2>NFC teams: only in the Super Bowl</h2>"));
    assert!(html.contains("<strong>Can't meet:</strong>"));
    assert!(html.contains("(out of the playoffs)"));
    assert!(html.contains("Every one of the 65,536 ways the games left can go was played"));
    Ok(())
}

#[test]
fn pages_link_nothing_off_the_site_and_need_no_script() -> anyhow::Result<()> {
    let matchups = before(18)?;
    for html in [league(&matchups), team(&matchups, "DEN", BUILT)] {
        assert!(!crate::head::without_own_addresses(&html).contains("http"));
        assert_eq!(html.matches("<script src=").count(), 1);
        assert!(html.contains("<script src=\"/pages.js\"></script>"));
    }
    let league = league(&matchups);
    for abbr in names::ALL {
        assert!(
            league.contains(&format!("<a href=\"/matchups/{abbr}\">")),
            "{abbr}"
        );
    }
    assert!(league.contains("<a href=\"/matchups\" aria-current=\"page\">Matchups</a>"));
    Ok(())
}

#[test]
fn a_team_that_is_out_has_no_one_to_meet() -> anyhow::Result<()> {
    let html = team(&before(18)?, "CHI", BUILT);
    assert!(
        html.contains("<p>The Bears are out of the playoffs, so there is no one left to meet.</p>")
    );
    assert!(!html.contains("<details"));
    Ok(())
}

#[test]
fn the_pages_open_with_four_weeks_left_and_close_after_the_last() -> anyhow::Result<()> {
    assert!(matches!(before(15)?, Matchups::Open(_)));
    let early = before(14)?;
    assert!(matches!(
        early,
        Matchups::Early {
            opens_after_week: 14
        }
    ));
    let html = team(&early, "DET", BUILT);
    assert!(
        html.contains("<p>This opens after week 14, with four weeks of the regular season left.")
    );
    assert!(!html.contains("<details"));
    // After the last week the page follows the playoffs, and points to the
    // field either way.
    assert!(matches!(before(19)?, Matchups::Playoffs(_)));
    for over in [before(19)?, Matchups::Over] {
        let html = team(&over, "DET", BUILT);
        assert!(html.contains("on <a href=\"/standings?team=DET\">Standings</a>"));
    }
    Ok(())
}

#[test]
fn a_missing_file_still_writes_every_page() -> anyhow::Result<()> {
    let site = std::env::temp_dir().join(format!("bear-down-matchups-{}", std::process::id()));
    std::fs::create_dir_all(&site)?;
    let at = |name: &str| site.join(name).to_string_lossy().into_owned();
    let args = ["--site", &at(""), "--games", &at("no-such-file.csv")];
    run(&parse_args(args.map(str::to_string))?)?;
    let league = std::fs::read_to_string(site.join("matchups.html"))?;
    assert!(league.contains("We couldn't read this season's results at the last build."));
    for abbr in names::ALL {
        let page = std::fs::read_to_string(site.join("matchups").join(format!("{abbr}.html")))?;
        assert!(
            page.contains("We couldn't read this season's results"),
            "{abbr}"
        );
    }
    std::fs::remove_dir_all(&site)?;
    assert!(parse_args(["--nope".to_string()]).is_err());
    Ok(())
}
