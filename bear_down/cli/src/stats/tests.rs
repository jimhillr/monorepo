use super::*;
use crate::stats_page::{count, ordinal};

pub const TEAM_CSV: &str = "season,week,team,season_type,game_id,opponent_team,completions,attempts,passing_yards,passing_tds,passing_interceptions,sacks_suffered,sack_yards_lost,carries,rushing_yards,rushing_tds,rushing_fumbles_lost,def_sacks,def_interceptions,fumble_recovery_opp,fumbles_lost_total,penalties,penalty_yards,fg_made,fg_att
2026,1,CHI,REG,2026_01_GB_CHI,GB,20,30,250,2,1,2,-15,25,110,1,0,3,1,1,1,5,40,1,2
2026,1,GB,REG,2026_01_GB_CHI,CHI,22,35,300,1,1,3,-20,20,80,0,0,2,1,0,1,7,60,2,2
2025,18,CHI,REG,2025_18_CHI_DET,DET,1,1,1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0
";

const PLAYER_CSV: &str = "player_id,player_display_name,position,headshot_url,recent_team,season_type,games,completions,attempts,passing_yards,passing_tds,passing_interceptions,carries,rushing_yards,rushing_tds,receptions,targets,receiving_yards,receiving_tds,def_tackles_solo,def_tackle_assists,def_sacks,def_interceptions,fantasy_points_ppr
1,Quarter <Back>,QB,\"https://static.example.invalid/a,b\",CHI,REG,1,20,30,250,2,1,3,12,0,0,0,0,0,0,0,0,0,30.5
2,Edge Rusher,DE,https://static.example.invalid/c,GB,REG,1,0,0,0,0,0,0,0,0,0,0,0,0,4,1,2.5,0,0
";

/// A 2026 schedule where the Bears beat the Packers 24-17 on Sep 13 and
/// the Lions game on Sep 20 is played but not in the stats file.
pub fn schedule() -> Schedule {
    let csv = "game_id,season,game_type,week,gameday,gametime,away_team,away_score,home_team,home_score,location,spread_line,div_game,result
2026_01_GB_CHI,2026,REG,1,2026-09-13,13:00,GB,17,CHI,24,Home,,1,7
2026_02_CHI_DET,2026,REG,2,2026-09-20,13:00,CHI,10,DET,20,Home,,1,10
2026_03_CHI_MIN,2026,REG,3,2026-09-27,13:00,CHI,,MIN,,Home,,1,
";
    match Schedule::parse(csv) {
        Ok(schedule) => schedule,
        Err(error) => panic!("schedule should parse: {error}"),
    }
}

pub fn stats(built_at: &str) -> Stats {
    match build(
        2026,
        built_at,
        Some("2026-09-21T07:00:00Z".to_string()),
        TEAM_CSV,
        PLAYER_CSV,
        Some(&schedule()),
    ) {
        Ok(stats) => stats,
        Err(error) => panic!("stats should build: {error:#}"),
    }
}

#[test]
fn builds_each_teams_season_last_game_and_leaders() {
    let stats = stats("2026-09-21T09:00:00Z");
    assert_eq!(stats.format, "bear-down-stats/1");
    assert_eq!(stats.source.through_week, Some(1));
    // Only this season's games count.
    let chi = &stats.teams["CHI"];
    assert_eq!(chi.games, 1);
    let points = chi.season.iter().find(|row| row.stat == "Points a game");
    assert_eq!(
        points.map(|row| (row.value, row.rank, row.of)),
        Some((24.0, 1, 2))
    );
    let last = chi
        .last_game
        .as_ref()
        .unwrap_or_else(|| panic!("CHI played"));
    assert_eq!(last.result.as_deref(), Some("W 24-17"));
    assert_eq!(
        stats.teams["GB"]
            .last_game
            .as_ref()
            .and_then(|g| g.result.as_deref()),
        Some("L 17-24")
    );
    assert_eq!(chi.leaders["passing"][0].name, "Quarter <Back>");
    assert!(chi.leaders["sacks"].is_empty());
    assert_eq!(stats.league_leaders["sacks"][0].name, "Edge Rusher");
    assert!(!stats.teams.contains_key("NE"));
}

#[test]
fn says_when_nflverse_is_behind_the_results() {
    // A day after the Lions game: not behind yet.
    assert_eq!(stats("2026-09-21T09:00:00Z").behind, None);
    // Two days after, it is.
    let behind = stats("2026-09-22T09:00:00Z").behind;
    assert_eq!(
        behind.as_deref(),
        Some(
            "nflverse hasn't added 1 played game from Sep 20 on yet, so these numbers are behind."
        )
    );
}

#[test]
fn keeps_no_headshot_links_or_fantasy_columns() -> anyhow::Result<()> {
    let json = serde_json::to_string(&stats("2026-09-21T09:00:00Z"))?;
    assert!(!json.contains("example.invalid"), "{json}");
    assert!(!json.contains("fantasy"));
    Ok(())
}

#[test]
fn pages_name_their_source_and_link_nothing_off_the_site() {
    let stats = stats("2026-09-22T09:00:00Z");
    let team = stats_page::team(&stats, "CHI", None);
    assert!(team.contains("<h1>Chicago Bears stats, 2026</h1>"));
    assert!(team.contains(
        "Through week 1. Stats from nflverse (CC-BY-4.0), updated Mon, Sep 21 · 3:00 AM ET, built Tue, Sep 22 · 5:00 AM ET."
    ));
    assert!(team.contains("<strong>nflverse hasn't added 1 played game"));
    assert!(team.contains("<p>Week 1 against the Green Bay Packers, W 24-17.</p>"));
    assert!(team.contains(
        "<th scope=\"row\">Points a game</th><td class=\"ds-num\">24.0</td><td>1st of 2</td>"
    ));
    // Player names are escaped.
    assert!(team.contains("Quarter &lt;Back&gt;"));
    assert!(team.contains("<a href=\"/stats/CHI\" aria-current=\"page\">Stats</a>"));
    assert!(team.contains("<a href=\"/stats\">League leaders and every team</a>"));
    let league = stats_page::league(&stats, None);
    assert!(league.contains("<h2>League leaders</h2>"));
    for team in bear_down_core::names::ALL {
        assert!(
            league.contains(&format!("<a href=\"/stats/{team}\">")),
            "{team}"
        );
    }
    for page in [team, league] {
        assert!(
            !crate::head::without_own_addresses(&page).contains("href=\"http"),
            "{page}"
        );
        assert!(!page.contains("<script>"), "no inline script");
    }
    // A team with no games yet still gets a page.
    assert!(stats_page::team(&stats, "NE", None).contains("no games for this team yet"));
}

#[test]
fn a_missing_file_still_writes_every_page() -> anyhow::Result<()> {
    let site = std::env::temp_dir().join(format!("bear_down_stats_{}", std::process::id()));
    std::fs::create_dir_all(&site)?;
    let args = parse_args(
        [
            "--site",
            site.to_str().unwrap_or("."),
            "--games",
            "/nonexistent/games.csv",
            "--team-stats",
            "/nonexistent/team.csv",
            "--player-stats",
            "/nonexistent/player.csv",
        ]
        .map(str::to_string),
    )?;
    run(&args)?;
    let page = std::fs::read_to_string(site.join("stats/CHI.html"))?;
    assert!(page.contains("We couldn't read this season's stats from nflverse"));
    let json: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(site.join("stats.json"))?)?;
    assert!(json["unavailable"].is_string());
    assert_eq!(std::fs::read_dir(site.join("stats"))?.count(), 32);
    std::fs::remove_dir_all(&site)?;
    Ok(())
}

#[test]
fn reads_dates_and_numbers_as_a_fan_does() {
    assert_eq!(
        http_date("Mon, 14 Dec 2026 01:02:13 GMT").as_deref(),
        Some("2026-12-14T01:02:13Z")
    );
    assert_eq!(http_date("yesterday"), None);
    let day = |year, month, day| days(Date { year, month, day });
    assert_eq!(day(1970, 1, 1), 0);
    assert_eq!(day(2026, 3, 1) - day(2026, 2, 28), 1);
    assert_eq!(day(2024, 3, 1) - day(2024, 2, 28), 2);
    assert_eq!(season_of("2027-01-10T00:00:00Z"), 2026);
    assert_eq!(season_of("2026-09-10T00:00:00Z"), 2026);
    assert_eq!(count(3012.0), "3,012");
    assert_eq!(count(11.5), "11.5");
    assert_eq!(count(1_234_567.0), "1,234,567");
    assert_eq!(count(-219.0), "-219");
    assert_eq!(
        [1, 2, 3, 4, 11, 12, 13, 21, 22, 32].map(ordinal),
        [
            "1st", "2nd", "3rd", "4th", "11th", "12th", "13th", "21st", "22nd", "32nd"
        ]
    );
}

#[test]
fn the_latest_pages_take_newer_stats_between_deploys() {
    let asks = |page: &str, from: &str, built_at: &str| {
        page.contains(&format!(
            "<script src=\"/newer.js\" data-from=\"{from}\" data-built-at=\"{built_at}\" defer></script>"
        ))
    };
    let built_at = "2026-09-22T09:00:00Z";
    let stats = stats(built_at);
    assert!(asks(
        &stats_page::team(&stats, "CHI", None),
        "/api/stats/CHI",
        built_at
    ));
    assert!(asks(
        &stats_page::league(&stats, None),
        "/api/stats",
        built_at
    ));
    // Any stats beat none.
    let none = unavailable(2026, built_at, "no answer");
    assert!(asks(
        &stats_page::team(&none, "CHI", None),
        "/api/stats/CHI",
        ""
    ));
}

#[test]
fn before_the_first_stats_there_is_nothing_to_hand_out() -> anyhow::Result<()> {
    let dir = std::env::temp_dir().join(format!("bear_down_stats_latest_{}", std::process::id()));
    std::fs::create_dir_all(&dir)?;
    let games = dir.join("games.csv");
    let csv = |score: &str| {
        format!(
            "game_id,season,game_type,week,gameday,gametime,away_team,away_score,home_team,home_score,location,spread_line,div_game,result\n2026_01_GB_CHI,2026,REG,1,2026-09-13,13:00,GB,{score},CHI,{score},Home,,1,0\n"
        )
    };
    let args = Args::reading(&games.display().to_string(), Some("/nowhere"), None);
    std::fs::write(&games, csv(""))?;
    assert!(latest(&args, "2026-09-10T07:15:00Z")?.is_empty());
    // Once a game is a day old, missing stats are a failure.
    std::fs::write(&games, csv("20"))?;
    assert!(latest(&args, "2026-09-14T07:15:00Z").is_err());
    std::fs::remove_dir_all(&dir)?;
    Ok(())
}
