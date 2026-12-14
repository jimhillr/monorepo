use super::*;

const TEAM_HEADER: &str = "season,week,team,season_type,game_id,opponent_team,completions,attempts,passing_yards,passing_tds,passing_interceptions,sacks_suffered,sack_yards_lost,carries,rushing_yards,rushing_tds,rushing_fumbles_lost,def_sacks,def_interceptions,fumble_recovery_opp,fumbles_lost_total,penalties,penalty_yards,fg_made,fg_att,fantasy_points";

fn team_csv(rows: &[&str]) -> String {
    let mut text = format!("{TEAM_HEADER}\n");
    for row in rows {
        text += row;
        text += "\n";
    }
    text
}

fn sample() -> Vec<TeamGame> {
    let text = team_csv(&[
        "2026,1,CHI,REG,2026_01_GB_CHI,GB,20,30,250,2,1,2,-15,25,110,1,0,3,1,1,1,5,40,1,2,99",
        "2026,1,GB,REG,2026_01_GB_CHI,CHI,22,35,300,1,1,3,-20,20,80,0,0,2,1,0,1,7,60,2,2,99",
        "2026,2,CHI,REG,2026_02_CHI_DET,DET,18,28,200,1,0,1,-5,30,150,2,0,1,0,0,0,4,30,0,1,99",
        "2026,2,DET,REG,2026_02_CHI_DET,CHI,25,40,280,3,2,1,-8,15,40,0,0,1,0,0,2,6,50,1,1,99",
    ]);
    match parse_team_games(&text) {
        Ok(games) => games,
        Err(error) => panic!("sample should parse: {error}"),
    }
}

#[test]
fn team_lines_are_net_of_sacks_and_add_up() -> Result<(), StatsError> {
    let games = sample();
    assert_eq!(games.len(), 4);
    assert!((games[0].line.passing_yards - 235.0).abs() < 1e-9);
    // A positive sack-yards count comes off too.
    let text = team_csv(&["2026,1,CHI,REG,x,GB,1,1,100,0,0,1,7,0,0,0,0,0,0,0,0,0,0,0,0,0"]);
    assert!((parse_team_games(&text)?[0].line.passing_yards - 93.0).abs() < 1e-9);

    let scores = HashMap::from([
        ("2026_01_GB_CHI".to_string(), ("GB".to_string(), 17, 24)),
        ("2026_02_CHI_DET".to_string(), ("CHI".to_string(), 21, 28)),
    ]);
    let seasons = team_seasons(&games, 2026, &scores);
    let chi = &seasons["CHI"];
    assert_eq!(chi.games, 2);
    assert!((chi.own.yards() - (235.0 + 110.0 + 195.0 + 150.0)).abs() < 1e-9);
    assert!((chi.allowed.yards() - (280.0 + 80.0 + 272.0 + 40.0)).abs() < 1e-9);
    assert_eq!(chi.points, Some((45.0, 45.0)));
    assert!((chi.own.takeaways() - 2.0).abs() < 1e-9);
    assert!((chi.own.giveaways() - 2.0).abs() < 1e-9);
    // Without a score the points are unknown, not zero.
    let seasons = team_seasons(&games, 2026, &HashMap::new());
    assert_eq!(seasons["CHI"].points, None);
    Ok(())
}

#[test]
fn ranks_put_the_best_first_whichever_way_is_better() {
    let seasons = team_seasons(&sample(), 2026, &HashMap::new());
    let by = |label: &str| {
        MEASURES
            .iter()
            .find(|measure| measure.label == label)
            .unwrap_or_else(|| panic!("no measure {label}"))
    };
    // Yards a game: GB 360, CHI 345, DET 312.
    assert_eq!(
        rank(&seasons, "GB", by("Yards a game")).map(|r| r.1),
        Some(1)
    );
    assert_eq!(
        rank(&seasons, "CHI", by("Yards a game")).map(|r| r.1),
        Some(2)
    );
    assert_eq!(
        rank(&seasons, "DET", by("Yards a game")).map(|r| r.1),
        Some(3)
    );
    // Sacks allowed, fewer is better: CHI 3, GB 3, DET 1.
    assert_eq!(
        rank(&seasons, "DET", by("Sacks allowed")).map(|r| r.1),
        Some(1)
    );
    assert_eq!(
        rank(&seasons, "CHI", by("Sacks allowed")).map(|r| r.1),
        Some(2)
    );
    assert_eq!(
        rank(&seasons, "GB", by("Sacks allowed")).map(|r| r.1),
        Some(2)
    );
    assert_eq!(rank(&seasons, "CHI", by("Points a game")), None);
    assert_eq!(rank(&seasons, "NE", by("Sacks")), None);
}

#[test]
fn a_missing_column_is_an_error_not_zeros() {
    let text = "season,week,team\n2026,1,CHI\n";
    assert!(parse_team_games(text).is_err());
    assert!(parse_team_games(&team_csv(&[])).is_err());
}

const PLAYER_HEADER: &str = "player_id,player_display_name,position,headshot_url,recent_team,season_type,games,completions,attempts,passing_yards,passing_tds,passing_interceptions,carries,rushing_yards,rushing_tds,receptions,targets,receiving_yards,receiving_tds,def_tackles_solo,def_tackle_assists,def_sacks,def_interceptions,fantasy_points_ppr";

#[test]
fn leaders_rank_players_and_keep_no_headshots() -> Result<(), StatsError> {
    let text = format!(
        "{PLAYER_HEADER}\n\
         1,Quarter Back,QB,\"https://example.invalid/a,b\",CHI,REG,13,250,380,2900,20,8,40,200,2,0,0,0,0,0,0,0,0,250.5\n\
         2,Running Back,RB,,CHI,REG,13,0,0,0,0,0,200,900,7,30,40,250,1,0,0,0,0,180\n\
         3,Line Backer,LB,,CHI,REG,13,0,0,0,0,0,0,0,0,0,0,0,0,70,30,2.5,1,0\n\
         4,Edge Rusher,DE,,GB,REG,13,0,0,0,0,0,0,0,0,0,0,0,0,30,10,11.5,0,0\n\
         5,Playoff Only,WR,,GB,POST,1,0,0,0,0,0,0,0,0,9,9,900,9,0,0,0,0,0\n"
    );
    let players = parse_player_seasons(&text)?;
    assert_eq!(players.len(), 4);
    let rushing = leaders(&players, Category::Rushing, Some("CHI"), 3);
    assert_eq!(
        rushing.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(),
        ["Running Back", "Quarter Back"]
    );
    let sacks = leaders(&players, Category::Sacks, None, 5);
    assert_eq!(sacks[0].name, "Edge Rusher");
    assert!((sacks[1].tackles - 100.0).abs() < 1e-9);
    assert!(leaders(&players, Category::Receiving, Some("GB"), 3).is_empty());
    // Nothing serialized carries a link or fantasy points.
    let json = serde_json::to_string(&players).map_err(|e| StatsError(e.to_string()))?;
    assert!(!json.contains("http") && !json.contains("fantasy"));
    Ok(())
}

#[test]
fn last_game_is_the_latest_with_its_opponent() {
    let games = sample();
    let (game, opponent) = last_game(&games, "CHI").unwrap_or_else(|| panic!("CHI played"));
    assert_eq!(game.week, 2);
    assert_eq!(opponent.map(|o| o.team.as_str()), Some("DET"));
    assert!(last_game(&games, "NE").is_none());
}
