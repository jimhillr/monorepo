//! The play-by-play link on every game (BEAR-028): on Picks, on Schedule
//! and on the own game of a team that is out.

use super::*;

/// The addresses of the play-by-play links in `html`, each game's own.
fn links(html: &str) -> Vec<String> {
    by_class(html, "game-links")
        .into_iter()
        .map(|row| {
            assert!(text(row).ends_with("Play by play"), "{row}");
            let at = row.rfind("<a").unwrap_or_else(|| panic!("no link: {row}"));
            attr(&row[at..], "href").unwrap_or_default().to_string()
        })
        .collect()
}

#[test]
fn every_game_links_to_its_play_by_play() {
    let json = sample();
    let games = json["games"].as_array().map_or(0, Vec::len);
    assert!(games > 0);

    let html = guide(&json, Arm::A, BEFORE_THE_WEEK, None).html();
    assert_eq!(links(&html).len(), games);
    let sea = card(&html, "2026_12_SEA_SF");
    let home = "https://www.49ers.com/game-day/2026/reg-week12/seahawks-at-49ers/";
    assert_eq!(links(sea), [home]);
    assert!(sea.contains("aria-label=\"Play by play, Seahawks at 49ers\""));

    let html = schedule(&json, BEFORE_THE_WEEK);
    assert_eq!(links(&html).len(), games);
    // Finished games keep theirs, inside what opens.
    let html = schedule(&partly_played(), BEFORE_THE_WEEK);
    assert_eq!(links(&html).len(), games);
}

/// A fan of the visitors gets the visitors' site.
#[test]
fn a_teams_own_game_links_to_its_own_play_by_play() {
    let mut json = sample();
    json["team"] = "SEA".into();
    let html = guide(&json, Arm::A, BEFORE_THE_WEEK, None).html();
    let own = "https://www.seahawks.com/game-day/2026/reg-week12/seahawks-at-49ers/play-by-play";
    assert_eq!(links(card(&html, "2026_12_SEA_SF")), [own]);

    json["focus"]["odds"]["playoffs"] = 0.0.into();
    json["focus"]["odds"]["champion"] = 0.0.into();
    json["banner"] = Value::Null;
    let html = guide(&json, Arm::A, BEFORE_THE_WEEK, None).html();
    assert_eq!(links(&html), [own]);
}

/// The best free way to listen (BEAR-029), before the play by play, until
/// the game is over.
#[test]
fn every_game_not_over_links_to_a_free_way_to_listen() {
    let listen = |html: &str| -> Vec<(String, String)> {
        by_class(html, "listen-link")
            .into_iter()
            .map(|link| {
                let url = attr(link, "href").unwrap_or_default().to_string();
                (text(link), url)
            })
            .collect()
    };
    let json = sample();
    let timed = json["games"].as_array().map_or(0, |games| {
        games
            .iter()
            .filter(|game| game["gametime"].is_string())
            .count()
    });
    assert!(timed > 0);
    let picks = guide(&json, Arm::A, BEFORE_THE_WEEK, None).html();
    assert!(listen(&picks).len() >= timed);
    let week = schedule(&json, BEFORE_THE_WEEK);
    assert_eq!(listen(&week).len(), listen(&picks).len());
    for (label, url) in listen(&picks) {
        assert!(label.starts_with("Listen free"), "{label}");
        assert!(url.starts_with("https://"), "{url}");
    }
    // Finished games have nothing left to hear.
    let some = schedule(&partly_played(), BEFORE_THE_WEEK);
    assert!(listen(&some).len() < listen(&week).len());
}
