use anyhow::Context as _;
use bear_down_core::Schedule;

use super::*;
use crate::matchups::{Matchups, league, team};

const SEASONS: &str = include_str!("../../../../core/fixtures/seasons.csv");
const BUILT: &str = "2025-01-15T12:00:00Z";

/// 2024's pages as they stood before `week`, or after the Super Bowl for 23.
fn before(week: u8) -> anyhow::Result<Matchups> {
    let mut schedule = Schedule::parse(SEASONS)?;
    if week < 23 {
        schedule = schedule.as_of(2024, week)?;
    }
    let season = schedule.season(2024).context("no 2024 season")?;
    let matchups = Matchups::new(&season);
    assert!(matches!(matchups, Matchups::Playoffs(_)), "week {week}");
    Ok(matchups)
}

fn card<'a>(html: &'a str, id: &str) -> Option<&'a str> {
    html.split(&format!("id=\"{id}\">"))
        .nth(1)?
        .split("</details>")
        .next()
}

#[test]
fn a_team_in_the_playoffs_sees_who_it_can_meet_and_what_it_takes() -> anyhow::Result<()> {
    let html = team(&before(19)?, "DEN", BUILT);
    assert!(html.contains("<p>The Broncos are the No. 7 seed in the AFC. Next: the Bills in the wild card round, at the Bills' home.</p>"));
    let bills = card(&html, "buf").context("no Bills")?;
    assert!(bills.contains(
        "<li><strong>Wild card round</strong>, at the Bills' home. This game is set.</li>"
    ));
    // The seventh seed is always the worst left, so it gets the first.
    let chiefs = card(&html, "kc").context("no Chiefs")?;
    assert!(chiefs.contains("<span class=\"when\">Divisional</span>"));
    assert!(chiefs.contains("<li><strong>Divisional round</strong>, at the Chiefs' home. It takes this: In the wild card round, the Broncos beat the Bills.</li>"));
    let ravens = card(&html, "bal").context("no Ravens")?;
    assert!(ravens.contains("<li><strong>AFC championship</strong>, at the Ravens' home. It takes this: In the wild card round, the Broncos beat the Bills and the Ravens beat the Steelers. In the divisional round, the Broncos beat the Chiefs and the Ravens win.</li>"), "{ravens}");
    assert!(html.contains("Every other AFC team is out of the playoffs."));
    assert!(html.contains("<p>It would be the Lions, "));
    assert!(html.contains("<a href=\"/standings?team=DEN\">Standings</a>"));
    assert!(!html.contains('%'));
    Ok(())
}

#[test]
fn the_page_follows_each_playoff_round() -> anyhow::Result<()> {
    // After the wild card round: the Broncos are out, the Chiefs get the
    // Texans.
    let divisional = before(20)?;
    let html = team(&divisional, "DEN", BUILT);
    assert!(html.contains("<p>The Broncos are out of the playoffs: they lost to the Bills in the wild card round, 31-7.</p>"));
    assert!(!html.contains("<details"));
    let html = team(&divisional, "KC", BUILT);
    assert!(html.contains("<p>The Chiefs are the No. 1 seed in the AFC with the wild card round off. Next: the Texans in the divisional round, at the Chiefs' home.</p>"));
    assert!(card(&html, "den").is_none());
    let html = team(&divisional, "CHI", BUILT);
    assert!(
        html.contains("<p>The Bears didn't make the playoffs, so there is no one to meet.</p>")
    );
    // Before the Super Bowl, both champions know their game.
    let last = before(22)?;
    let html = team(&last, "PHI", BUILT);
    assert!(
        html.contains("<p>The Eagles won the NFC. Next: the Super Bowl, against the Chiefs.</p>")
    );
    assert!(!html.contains("<h2>"));
    // And after it, the season is over.
    let over = before(23)?;
    assert!(league(&over).contains(
        "<p>The season is over. The Eagles beat the Chiefs in the Super Bowl, 40-22.</p>"
    ));
    let html = team(&over, "KC", BUILT);
    assert!(html.contains("<p>The season is over. The Eagles beat the Chiefs"));
    let html = team(&over, "DEN", BUILT);
    assert!(html.contains("31-7. The season is over."));
    Ok(())
}

#[test]
fn the_first_page_lists_who_is_still_in() -> anyhow::Result<()> {
    let html = league(&before(21)?);
    assert!(html.contains("<li><strong>AFC:</strong> <a href=\"/matchups/KC\">the Chiefs</a> and <a href=\"/matchups/BUF\">the Bills</a>.</li>"));
    assert!(html.contains("<li><strong>NFC:</strong> <a href=\"/matchups/PHI\">the Eagles</a> and <a href=\"/matchups/WAS\">the Commanders</a>.</li>"));
    Ok(())
}

#[test]
fn a_game_moved_to_a_neutral_site_names_no_home() -> anyhow::Result<()> {
    // 2024's Vikings at Rams was moved to Arizona by the fires.
    let html = team(&before(19)?, "MIN", BUILT);
    assert!(html.contains("Next: the Rams in the wild card round, at a neutral site."));
    Ok(())
}

/// Every playoff game since 2002 was listed before its round, in the right
/// round, and at the right home.
#[test]
fn every_real_playoff_game_was_one_the_page_listed() -> anyhow::Result<()> {
    let all = Schedule::parse(SEASONS)?;
    let mut games = 0;
    let mut skipped = Vec::new();
    for season in all.seasons() {
        let Ok(field) = Field::new(&season) else {
            skipped.push(season.year);
            continue;
        };
        let weeks: Vec<u8> = {
            let mut weeks: Vec<u8> = season.playoffs().map(|game| game.week).collect();
            weeks.dedup();
            weeks
        };
        for week in weeks {
            let then = all.as_of(season.year, week)?;
            let then = then.season(season.year).context("the season")?;
            let Some(playoffs) = Playoffs::new(&field, &then) else {
                skipped.push(season.year);
                break;
            };
            for game in season.playoffs().filter(|game| game.week >= week) {
                let team = |abbr: &str| Team::from_abbr(abbr).context("a team");
                let (home, away) = (team(&game.home_team)?, team(&game.away_team)?);
                games += 1;
                let Some(round) = round_index(game.game_type) else {
                    for champion in [home, away] {
                        let side = playoffs.side(champion.conference());
                        assert!(side.alive().contains(&champion), "{}", game.id);
                    }
                    continue;
                };
                let side = playoffs.side(home.conference());
                let seed = |team| side.seed(team).context("a seed");
                let (ours, theirs) = (seed(home)?, seed(away)?);
                let found = side.bracket.meetings(ours, theirs);
                assert!(found.iter().any(|m| m.round == round), "{}", game.id);
                assert!(game.neutral_site || ours < theirs, "{}", game.id);
                if game.week == week {
                    assert_eq!(side.bracket.next(ours), Some((round, vec![theirs])));
                }
            }
        }
    }
    // 2022's teams didn't all play as many games, so it has no answers.
    assert_eq!(skipped, [2022]);
    // Each game once for its own round and once for every round before it.
    assert_eq!(games, 516);
    Ok(())
}
