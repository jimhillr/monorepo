//! `bear_down standings`: the `/standings` page, every division and both
//! conferences' playoff seeding with the tiebreaker that decides each tie
//! and an in-the-hunt, clinched or eliminated mark beside every team
//! (decision 0018, `issues/section-standings.md`).
//!
//! It is our own computation (the self-hosted seat): the standings and
//! tiebreakers of `bear_down_core::standings` (decision 0005) and the race
//! of `bear_down_core::race`, from the same nflverse games file as the
//! guide. It is static HTML written at build time, so it reads with
//! JavaScript off (WEB-201), adds nothing to the guide's first paint
//! (decision 0018, rule 3) and links nothing off the site. It names its
//! source and how fresh it is (rule 1), and when the games file can't be
//! read it still writes a page that says so instead of failing the build
//! (rule 2).
//!
//! `bear_down standings [--out <path>] [--games <path or URL>]`, run by the
//! release task after `bear_down page --site`, which writes the
//! stylesheet it links.

use std::fmt::Write as _;
use std::time::SystemTime;

use anyhow::{Context, bail};
use bear_down_core::standings::wild_cards;
use bear_down_core::{
    Conference, Date, Game, Kickoff, Procedure, Race, Schedule, Season, Standings, Status, Team,
    Tiebreak,
};

use crate::why::nickname;

/// Where the page is served.
pub const PATH: &str = "/standings";

/// The `standings` subcommand's options.
#[derive(Debug, PartialEq)]
pub struct Args {
    /// Where to write the page.
    out: String,
    /// A local path or an http(s) URL for `games.csv`.
    games: String,
}

pub fn parse_args(args: impl IntoIterator<Item = String>) -> anyhow::Result<Args> {
    let mut parsed = Args {
        out: "standings.html".to_string(),
        games: crate::GAMES_URL.to_string(),
    };
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        let mut value = || args.next().with_context(|| format!("{arg} needs a value"));
        match arg.as_str() {
            "--out" => parsed.out = value()?,
            "--games" => parsed.games = value()?,
            other => bail!(
                "unknown argument {other:?}\nusage: bear_down standings [--out <path>] [--games <path or URL>]"
            ),
        }
    }
    Ok(parsed)
}

/// Writes the page. When the games file can't be read or makes no
/// standings, it writes a page that says so and still succeeds: a missing
/// section never stops the guide shipping (decision 0018, rule 2).
pub fn run(args: &Args) -> anyhow::Result<()> {
    let built_at = crate::rfc3339(SystemTime::now());
    let html = match standings_html(&args.games, &built_at) {
        Ok(html) => html,
        Err(error) => {
            eprintln!("bear_down: standings not built, writing the fallback page: {error:#}");
            unavailable(&built_at)
        }
    };
    std::fs::write(&args.out, html).with_context(|| format!("couldn't write {}", args.out))?;
    eprintln!("bear_down: wrote the standings page to {}", args.out);
    Ok(())
}

fn standings_html(games: &str, built_at: &str) -> anyhow::Result<String> {
    let schedule = Schedule::parse(&crate::read_games(games)?)?;
    let season = schedule.latest_season().context("games.csv has no games")?;
    page(&season, built_at)
}

/// The whole page for `season`, built at `built_at` (RFC 3339 UTC).
pub fn page(season: &Season<'_>, built_at: &str) -> anyhow::Result<String> {
    let standings = Standings::from_season(season)?;
    let race = Race::new(season, &standings);
    let finished = season.regular_season().all(Game::is_played);
    let title = if finished {
        format!("{} final NFL standings", season.year)
    } else {
        format!("{} NFL standings", season.year)
    };
    let mut body = format!(
        "<h1>{title}</h1>\n{}<p><a href=\"#marks\">What the marks mean</a></p>\n",
        freshness(season, built_at)
    );
    for conference in [Conference::Afc, Conference::Nfc] {
        body += &conference_section(season.year, conference, &standings, &race, finished);
    }
    body += LEGEND;
    body += "<p class=\"back\"><a href=\"/\">Back to this week's rooting guide</a></p>\n";
    Ok(shell(
        &title,
        "Every NFL division and both conferences' playoff seeding, with the tiebreaker that decides each tie and who is in the hunt, clinched or eliminated.",
        &body,
    ))
}

/// The page when the standings couldn't be built this time.
pub fn unavailable(built_at: &str) -> String {
    shell(
        "NFL standings",
        "Every NFL division and both conferences' playoff seeding.",
        &format!(
            "<h1>NFL standings</h1>\n<p>We couldn't read this season's results when the site was last built ({}), so the standings aren't here right now. They come back with the next build, within about an hour of the next final on game days.</p>\n<p class=\"back\"><a href=\"/\">Back to this week's rooting guide</a></p>\n",
            utc(built_at)
        ),
    )
}

/// What the marks mean, and what "for sure" rests on.
const LEGEND: &str = "<h2 id=\"marks\">What the marks mean</h2>
<ul>
<li><strong>Clinched division</strong>: no rival can catch them, whatever happens in the games left.</li>
<li><strong>Clinched playoff spot</strong>: in the playoffs for sure, the division still open.</li>
<li><strong>In the hunt</strong>: can still make the playoffs.</li>
<li><strong>Eliminated</strong>: can't make the playoffs in any outcome of the games left.</li>
</ul>
<p>Marks only count what is certain on wins and losses. A team that is in or out only on a tiebreaker stays <strong>In the hunt</strong> until its games are done. Ties are broken with the NFL's steps up to strength of schedule; the steps after that use points, which this page doesn't count.</p>
";

/// Where the standings come from and how fresh they are (rule 1).
fn freshness(season: &Season<'_>, built_at: &str) -> String {
    let through = season
        .regular_season()
        .filter(|game| game.is_played())
        .map(|game| game.gameday)
        .max();
    let next = season
        .regular_season()
        .filter(|game| !game.is_played())
        .min_by_key(|game| (game.gameday, game.gametime));
    let mut text = String::from("<p class=\"source\">");
    match through {
        Some(day) => {
            let _ = write!(text, "Results through the games of {}. ", day_name(day));
        }
        None => text += "No games played yet this season. ",
    }
    let _ = write!(
        text,
        "Worked out by Bear Down from the nflverse schedule and results, built {}.",
        utc(built_at)
    );
    if let Some(game) = next {
        let _ = write!(
            text,
            " The next game kicks off {}; within about an hour of its final, this page has it. If it doesn't by then, the page is behind.",
            kickoff_name(game.gameday, game.gametime)
        );
    }
    text += "</p>\n";
    text
}

/// One conference: its seeding, then its four divisions.
fn conference_section(
    year: u16,
    conference: Conference,
    standings: &Standings,
    race: &Race,
    finished: bool,
) -> String {
    let seeds = 4 + wild_cards(year);
    // Ranking all sixteen teams, not just the seeds, so the page can show
    // who is next in line.
    let mut ties = Vec::new();
    let order = standings.seeds_traced(conference, 12, &mut |_| 0, &mut |tie| ties.push(tie));
    let seeded = &order[..seeds.min(order.len())];
    // Once every game is played, a team still level at the cut is in or
    // out on tiebreakers, which the seeding has settled.
    let status = |team: Team| match race.status(team) {
        Status::InTheHunt if finished && seeded.contains(&team) => Status::ClinchedPlayoffs,
        Status::InTheHunt if finished => Status::Eliminated,
        status => status,
    };
    let mut html = format!("<h2>{conference}</h2>\n<h3>{conference} playoff seeding</h3>\n");
    html += "<div class=\"table-wrap\"><table>\n<thead><tr><th scope=\"col\">Seed</th><th scope=\"col\">Team</th><th scope=\"col\">Record</th><th scope=\"col\">Status</th></tr></thead>\n<tbody>\n";
    for (index, &team) in order.iter().enumerate() {
        let seed = if index < seeds {
            (index + 1).to_string()
        } else {
            "Outside".to_string()
        };
        let _ = writeln!(
            html,
            "<tr><td>{seed}</td><th scope=\"row\">{}</th><td>{}</td><td>{}</td></tr>",
            team_name(team),
            standings.record(team),
            status(team).name(),
        );
    }
    html += "</tbody>\n</table></div>\n";
    let seeding_ties: Vec<&Tiebreak> = ties
        .iter()
        .filter(|tie| tie.procedure == Procedure::WildCard)
        .filter(|tie| tie.group.iter().any(|team| seeded.contains(team)))
        .collect();
    html += &tie_notes(&seeding_ties, standings);
    for division in conference.divisions() {
        let ranking = standings.division_ranking(division, &mut |_| 0);
        let _ = write!(
            html,
            "<h3>{division}</h3>\n<div class=\"table-wrap\"><table>\n<thead><tr><th scope=\"col\">Team</th><th scope=\"col\">Record</th><th scope=\"col\">Division</th><th scope=\"col\">Conference</th><th scope=\"col\">Status</th></tr></thead>\n<tbody>\n"
        );
        for team in ranking {
            let _ = writeln!(
                html,
                "<tr><th scope=\"row\">{}</th><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>",
                team_name(team),
                standings.record(team),
                standings.division_record(team),
                standings.conference_record(team),
                status(team).name(),
            );
        }
        html += "</tbody>\n</table></div>\n";
        let division_ties: Vec<&Tiebreak> = ties
            .iter()
            .filter(|tie| tie.procedure == Procedure::Division)
            .filter(|tie| tie.group.first().map(|team| team.division()) == Some(division))
            .collect();
        html += &tie_notes(&division_ties, standings);
    }
    html
}

/// One sentence per tiebreaker decision, in the order they happened.
fn tie_notes(ties: &[&Tiebreak], standings: &Standings) -> String {
    if ties.is_empty() {
        return String::new();
    }
    let mut html = String::from("<ul class=\"ties\">\n");
    for tie in ties {
        let _ = writeln!(html, "<li>{}</li>", tie_sentence(tie, standings));
    }
    html += "</ul>\n";
    html
}

/// "Tied at 10-5: Steelers ahead of Ravens on head-to-head."
pub fn tie_sentence(tie: &Tiebreak, standings: &Standings) -> String {
    let record = tie
        .group
        .first()
        .map_or_else(String::new, |&team| standings.record(team).to_string());
    let names = |teams: Vec<Team>| {
        crate::why::list(
            &teams
                .into_iter()
                .map(|t| nickname(t).to_string())
                .collect::<Vec<_>>(),
        )
    };
    let kept = names(tie.kept.clone());
    let dropped = names(
        tie.group
            .iter()
            .copied()
            .filter(|&team| tie.dropped(team))
            .collect(),
    );
    match tie.step {
        Some(step) => format!("Tied at {record}: {kept} ahead of {dropped} on {step}."),
        None => format!(
            "Tied at {record}: {} are level on every step up to strength of schedule, so the NFL's points tiebreakers decide. They are listed in our default order until then.",
            names(tie.group.clone())
        ),
    }
}

/// "Chicago Bears".
pub(crate) fn team_name(team: Team) -> String {
    format!("{} {}", crate::banner::city(team), nickname(team))
}

/// "2026-12-14T00:31:00Z" as "Dec 14 at 00:31 UTC".
pub(crate) fn utc(rfc3339: &str) -> String {
    let date = rfc3339.get(..10).and_then(|text| text.parse::<Date>().ok());
    let time = rfc3339.get(11..16);
    match (date, time) {
        (Some(date), Some(time)) => format!("{} at {time} UTC", day_name(date)),
        _ => rfc3339.to_string(),
    }
}

/// "Dec 14".
pub(crate) fn day_name(date: Date) -> String {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let month = MONTHS
        .get(usize::from(date.month).saturating_sub(1))
        .unwrap_or(&"");
    format!("{month} {}", date.day)
}

/// "Dec 14 at 1:00 PM ET", or the day alone when nflverse lists no time.
pub(crate) fn kickoff_name(date: Date, time: Option<Kickoff>) -> String {
    match time {
        Some(time) => {
            let hour = match time.hour % 12 {
                0 => 12,
                hour => hour,
            };
            let half = if time.hour < 12 { "AM" } else { "PM" };
            format!("{} at {hour}:{:02} {half} ET", day_name(date), time.minute)
        }
        None => day_name(date),
    }
}

/// The page around `body`, in the style of the money page.
pub(crate) fn shell(title: &str, description: &str, body: &str) -> String {
    format!(
        "<!DOCTYPE html>
<html lang=\"en-US\">
<head>
<meta charset=\"utf-8\">
<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">
<title>{title} · Bear Down</title>
<meta name=\"description\" content=\"{description}\">
<link rel=\"icon\" href=\"/favicon.svg\" type=\"image/svg+xml\">
<link rel=\"apple-touch-icon\" href=\"/apple-touch-icon.png\">
<link rel=\"stylesheet\" href=\"{}\">
</head>
<body>
<main>
{body}</main>
</body>
</html>
",
        crate::money::STYLESHEET_PATH
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use bear_down_core::GameType;

    /// Every 2002 to 2025 game; see `core/fixtures/README.md`.
    const SEASONS: &str = include_str!("../../core/fixtures/seasons.csv");

    /// `year`'s regular season with weeks from `week` on unplayed.
    fn schedule(year: u16, week: u8) -> Schedule {
        let full = match Schedule::parse(SEASONS) {
            Ok(schedule) => schedule,
            Err(error) => panic!("seasons fixture should parse: {error}"),
        };
        let games: Vec<Game> = full
            .games()
            .iter()
            .filter(|game| game.season == year && game.game_type == GameType::Regular)
            .cloned()
            .map(|mut game| {
                if game.week >= week {
                    game.score = None;
                }
                game
            })
            .collect();
        Schedule::from_games(games)
    }

    fn html(year: u16, week: u8) -> String {
        let schedule = schedule(year, week);
        let Some(season) = schedule.season(year) else {
            panic!("schedule should have {year}");
        };
        match page(&season, "2026-12-14T00:31:07Z") {
            Ok(html) => html,
            Err(error) => panic!("{year} should have a page: {error}"),
        }
    }

    #[test]
    fn shows_every_division_and_both_seedings() {
        let html = html(2024, 15);
        for heading in [
            "<h3>AFC playoff seeding</h3>",
            "<h3>NFC playoff seeding</h3>",
            "<h3>AFC East</h3>",
            "<h3>AFC North</h3>",
            "<h3>AFC South</h3>",
            "<h3>AFC West</h3>",
            "<h3>NFC East</h3>",
            "<h3>NFC North</h3>",
            "<h3>NFC South</h3>",
            "<h3>NFC West</h3>",
        ] {
            assert!(html.contains(heading), "{heading} missing");
        }
        // Every team twice: once in its conference, once in its division.
        for team in Team::all() {
            assert_eq!(
                html.matches(&format!(">{}<", team_name(team))).count(),
                2,
                "{team}"
            );
        }
        for seed in 1..=7 {
            assert!(
                html.contains(&format!("<tr><td>{seed}</td>")),
                "seed {seed}"
            );
        }
        assert_eq!(html.matches("<tr><td>Outside</td>").count(), 18);
    }

    #[test]
    fn names_its_source_and_how_fresh_it_is() {
        let html = html(2024, 15);
        assert!(
            html.contains("Results through the games of Dec 9."),
            "{html}"
        );
        assert!(
            html.contains("from the nflverse schedule and results, built Dec 14 at 00:31 UTC.")
        );
        // The fixture has no kickoff times, so the day alone.
        assert!(html.contains("The next game kicks off Dec 12; within about an hour"));
        let date = Date {
            year: 2024,
            month: 12,
            day: 12,
        };
        let at = |hour, minute| kickoff_name(date, Some(Kickoff { hour, minute }));
        assert_eq!(at(20, 15), "Dec 12 at 8:15 PM ET");
        assert_eq!(at(0, 5), "Dec 12 at 12:05 AM ET");
        assert_eq!(at(12, 0), "Dec 12 at 12:00 PM ET");
    }

    #[test]
    fn a_finished_season_says_final_and_names_no_next_game() {
        let html = html(2024, 19);
        assert!(html.contains("<h1>2024 final NFL standings</h1>"));
        assert!(!html.contains("next game"));
        // 2024: the Lions won the NFC North at 15-2 and took the top seed.
        assert!(html.contains(
            "<tr><td>1</td><th scope=\"row\">Detroit Lions</th><td>15-2</td><td>Clinched division</td></tr>"
        ));
    }

    #[test]
    fn marks_teams_in_the_hunt_clinched_and_eliminated() {
        let html = html(2023, 18);
        for mark in [
            "<td>Clinched division</td>",
            "<td>In the hunt</td>",
            "<td>Eliminated</td>",
        ] {
            assert!(html.contains(mark), "{mark} missing");
        }
    }

    #[test]
    fn says_which_tiebreaker_decides_a_tie() {
        // 2024 final: the Steelers and Ravens both 10-6 going into week 18?
        // Any late season has ties; check the sentence shape.
        let html = html(2023, 19);
        assert!(html.contains("<ul class=\"ties\">"), "no tie notes");
        assert!(html.contains("<li>Tied at "));
        assert!(html.contains(" ahead of "));
    }

    #[test]
    fn tie_sentences_name_the_step_or_the_points_tiebreakers() {
        let team = |abbr| match Team::from_abbr(abbr) {
            Some(team) => team,
            None => panic!("{abbr}"),
        };
        let mut standings = Standings::new();
        standings.add_result(team("PIT"), team("BAL"), bear_down_core::Outcome::HomeWin);
        standings.add_result(team("BAL"), team("CLE"), bear_down_core::Outcome::HomeWin);
        standings.add_result(team("CIN"), team("PIT"), bear_down_core::Outcome::HomeWin);
        let decided = Tiebreak {
            procedure: Procedure::Division,
            step: Some(bear_down_core::Step::HeadToHead),
            group: vec![team("PIT"), team("BAL")],
            kept: vec![team("PIT")],
        };
        assert_eq!(
            tie_sentence(&decided, &standings),
            "Tied at 1-1: Steelers ahead of Ravens on head-to-head."
        );
        let level = Tiebreak {
            step: None,
            kept: vec![team("PIT")],
            ..decided
        };
        assert!(
            tie_sentence(&level, &standings)
                .starts_with("Tied at 1-1: Steelers and Ravens are level on every step")
        );
    }

    #[test]
    fn the_fallback_page_says_why_and_links_home() {
        let html = unavailable("2026-12-14T00:31:07Z");
        assert!(html.contains("We couldn't read this season's results when the site was last built (Dec 14 at 00:31 UTC)"));
        assert!(html.contains("<a href=\"/\">"));
    }

    #[test]
    fn links_nothing_off_the_site_and_needs_no_script() {
        for html in [html(2024, 15), unavailable("2026-12-14T00:31:07Z")] {
            let lower = html.to_lowercase();
            for banned in ["github", "http://", "https://", "<script", "style=", "<img"] {
                assert!(!lower.contains(banned), "{banned:?} on the standings page");
            }
            assert!(html.contains("<link rel=\"stylesheet\" href=\"/pages.css\">"));
        }
    }

    #[test]
    fn a_missing_games_file_still_writes_a_page() {
        let dir = std::env::temp_dir().join(format!("bear-down-standings-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let out = dir.join("standings.html");
        let args = Args {
            out: out.to_string_lossy().into_owned(),
            games: dir.join("no-such-games.csv").to_string_lossy().into_owned(),
        };
        assert!(run(&args).is_ok());
        let written = std::fs::read_to_string(&out).unwrap_or_default();
        assert!(written.contains("We couldn't read this season's results"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn arguments_parse() {
        let parsed = parse_args(["--out", "s.html", "--games", "g.csv"].map(String::from));
        assert_eq!(
            parsed.ok(),
            Some(Args {
                out: "s.html".to_string(),
                games: "g.csv".to_string(),
            })
        );
        assert!(parse_args(["--verbose".to_string()]).is_err());
        assert!(parse_args(["--out".to_string()]).is_err());
    }
}
