//! The stats pages, written from `stats.json` (`stats.rs`): `/stats`, the
//! league leaders with a link to every team, and `/stats/<team>`, that
//! team's season against the league, its last game and its leaders.
//!
//! Static HTML in the app's look (`chrome.rs`): it reads with JavaScript
//! off (WEB-201), adds nothing to the guide's first paint (decision 0018,
//! rule 3) and links nothing off the site.

use std::fmt::Write as _;

use bear_down_core::kickoff::moment_label;
use bear_down_core::names::{self, name, nickname};
use bear_down_core::nav::{Place, keep_team};
use bear_down_core::stats::{Category, Line, PlayerSeason};

use crate::chrome::{Content, newer_script};
use crate::prerender::escape;
use crate::static_weeks::Weeks;
use crate::stats::{LastGame, Ranked, Stats, TeamStats};

pub const DESCRIPTION: &str = "Every NFL team's season stats against the league, its last game and its leaders in passing, rushing, receiving and defense.";

/// `/stats`: the league leaders and every team, under the bar of `weeks`.
pub fn league(stats: &Stats, weeks: Option<&Weeks>) -> String {
    latest_league(stats, &latest_bar(weeks, None), None)
}

/// The bar of `weeks` on `team`'s page, or the league's, with the week being
/// played picked.
fn latest_bar(weeks: Option<&Weeks>, team: Option<&str>) -> String {
    weeks.map_or_else(String::new, |weeks| bar(weeks, None, team))
}

/// The week bar on `team`'s page, or the league's.
pub fn bar(weeks: &Weeks, picked: Option<u8>, team: Option<&str>) -> String {
    weeks.bar(picked, |week| Place::Stats.href_in(team, week))
}

/// What the league's page says, for the picked `week` ("2026-17") if any.
fn league_content(stats: &Stats, week: Option<&str>) -> Content {
    let title = format!("{} NFL stats", stats.season);
    let mut body = format!("<h1>{title}</h1>\n{}", source(stats));
    if stats.unavailable.is_none() {
        body += "<h2>League leaders</h2>\n";
        for category in Category::ALL {
            body += &board(stats.league_leaders.get(key(category)), category, true);
        }
    }
    body += &pick_a_team(week);
    Content { title, body }
}

/// The league's page under `top`, for the picked `week` ("2026-17") if any.
pub fn latest_league(stats: &Stats, top: &str, week: Option<&str>) -> String {
    let content = league_content(stats, week);
    crate::chrome::week_page(
        crate::stats::PATH,
        Some(Place::Stats),
        None,
        week,
        &content.title,
        DESCRIPTION,
        &format!("{top}{}{}", content.body, newer(stats, None)),
    )
}

/// The script that takes stats newer than these from the live Worker
/// (`live/src/pages.rs`), for `team`'s page or the league's. Any it has beat
/// none.
fn newer(stats: &Stats, team: Option<&str>) -> String {
    let built_at = match stats.unavailable {
        Some(_) => "",
        None => &stats.built_at,
    };
    newer_script(&format!("/api{}", Place::Stats.href(team)), built_at)
}

/// What the live Worker hands `/stats` and every `/stats/<team>`, by team;
/// `None` is the league's. Each ends with the bar of `weeks`.
pub fn contents(stats: &Stats, weeks: &Weeks) -> Vec<(Option<&'static str>, Content)> {
    std::iter::once(None)
        .chain(names::ALL.into_iter().map(Some))
        .map(|team| {
            let mut content = match team {
                Some(team) => team_content(stats, team, None),
                None => league_content(stats, None),
            };
            content.body += &bar(weeks, None, team);
            (team, content)
        })
        .collect()
}

/// A link to every team's page for the picked `week`.
pub fn pick_a_team(week: Option<&str>) -> String {
    let mut html = String::from("<h2>Pick a team</h2>\n<ul class=\"team-links\">\n");
    for team in names::ALL {
        let _ = writeln!(
            html,
            "<li><a href=\"{}\">{}</a></li>",
            Place::Stats.href_in(Some(team), week),
            escape(name(team))
        );
    }
    html + "</ul>\n"
}

/// `/stats/<team>`: one team's section, under the bar of `weeks`.
pub fn team(stats: &Stats, team: &str, weeks: Option<&Weeks>) -> String {
    latest_team(stats, team, &latest_bar(weeks, Some(team)), None)
}

/// What `team`'s page says, for the picked `week` ("2026-17") if any.
fn team_content(stats: &Stats, team: &str, week: Option<&str>) -> Content {
    let full = escape(name(team));
    let title = format!("{full} stats, {}", stats.season);
    let mut body = format!("<h1>{title}</h1>\n{}", source(stats));
    match stats.teams.get(team) {
        Some(numbers) => body += &team_sections(numbers, team),
        None if stats.unavailable.is_none() => {
            body += "<p>The stats file has no games for this team yet.</p>\n";
        }
        None => {}
    }
    let _ = writeln!(
        body,
        "<p><a href=\"{}\">League leaders and every team</a></p>",
        league_href(team, week)
    );
    Content { title, body }
}

/// `team`'s page under `top`, for the picked `week` ("2026-17") if any.
pub fn latest_team(stats: &Stats, team: &str, top: &str, week: Option<&str>) -> String {
    let content = team_content(stats, team, week);
    crate::chrome::week_page(
        &Place::Stats.href(Some(team)),
        Some(Place::Stats),
        Some(team),
        week,
        &content.title,
        &format!(
            "The {} season so far against the league, their last game and their leaders.",
            escape(nickname(team))
        ),
        &format!("{top}{}{}", content.body, newer(stats, Some(team))),
    )
}

/// The league's page for the picked `week`, keeping `team`.
pub fn league_href(team: &str, week: Option<&str>) -> String {
    keep_team(&Place::Stats.href_in(None, week), Some(team))
}

fn team_sections(numbers: &TeamStats, team: &str) -> String {
    let mut html = season_table("Season", numbers.games, &numbers.season, team);
    if let Some(game) = &numbers.last_game {
        html += &game_table("Last game", game, team);
    }
    html += "<h2>Leaders</h2>\n";
    for category in Category::ALL {
        html += &board(numbers.leaders.get(key(category)), category, false);
    }
    html
}

/// `team`'s `rows` after `games` games, under `heading`.
pub fn season_table(heading: &str, games: u32, rows: &[Ranked], team: &str) -> String {
    let nick = escape(nickname(team));
    let mut html = format!(
        "<h2>{heading}</h2>\n<p>After {} regular-season {}. Rank is out of the league's teams, 1st is best.</p>\n<div class=\"table-wrap\" tabindex=\"0\"><table>\n<thead><tr><th scope=\"col\">Stat</th><th scope=\"col\">{nick}</th><th scope=\"col\">League rank</th></tr></thead>\n<tbody>\n",
        games,
        if games == 1 { "game" } else { "games" },
    );
    for row in rows {
        let value = if row.stat.ends_with("a game") {
            format!("{:.1}", row.value)
        } else {
            signed_count(row.value, row.stat == "Turnover margin")
        };
        let _ = writeln!(
            html,
            "<tr><th scope=\"row\">{}</th><td class=\"ds-num\">{value}</td><td>{} of {}</td></tr>",
            row.stat,
            ordinal(row.rank),
            row.of
        );
    }
    html += "</tbody>\n</table></div>\n";
    html
}

/// How one side of the last game reads in one row.
type Cell = fn(&Line) -> String;

/// One game under `heading`, `team`'s side beside its opponent's.
pub fn game_table(heading: &str, game: &LastGame, team: &str) -> String {
    let nick = escape(nickname(team));
    let them = escape(nickname(&game.opponent));
    let when = if game.season_type == "POST" {
        "Playoffs".to_string()
    } else {
        format!("Week {}", game.week)
    };
    let result = game
        .result
        .as_ref()
        .map_or_else(String::new, |result| format!(", {result}"));
    let mut html = format!(
        "<h2>{heading}</h2>\n<p>{when} against the {}{result}.</p>\n<div class=\"table-wrap\" tabindex=\"0\"><table>\n<thead><tr><th scope=\"col\">Stat</th><th scope=\"col\">{nick}</th><th scope=\"col\">{them}</th></tr></thead>\n<tbody>\n",
        escape(name(&game.opponent))
    );
    let rows: [(&str, Cell); 7] = [
        ("Total yards", |l| count(l.yards())),
        ("Passing", |l| {
            format!(
                "{}-{}, {} yards",
                count(l.completions),
                count(l.attempts),
                count(l.passing_yards)
            )
        }),
        ("Rushing", |l| {
            format!(
                "{} carries, {} yards",
                count(l.carries),
                count(l.rushing_yards)
            )
        }),
        ("Turnovers", |l| count(l.giveaways())),
        ("Sacks", |l| count(l.sacks)),
        ("Penalties", |l| {
            format!(
                "{} for {} yards",
                count(l.penalties),
                count(l.penalty_yards)
            )
        }),
        ("Field goals", |l| {
            format!(
                "{} of {}",
                count(l.field_goals_made),
                count(l.field_goals_tried)
            )
        }),
    ];
    for (label, cell) in rows {
        let other = game
            .opponent_line
            .as_ref()
            .map_or_else(|| "Not in the file".to_string(), cell);
        let _ = writeln!(
            html,
            "<tr><th scope=\"row\">{label}</th><td>{}</td><td>{other}</td></tr>",
            cell(&game.own)
        );
    }
    html += "</tbody>\n</table></div>\n";
    html
}

/// One leader board as a table; `league` adds the team column.
fn board(players: Option<&Vec<PlayerSeason>>, category: Category, league: bool) -> String {
    let mut html = format!("<h3>{}</h3>\n", category.name());
    let players = players.map_or(&[][..], Vec::as_slice);
    if players.is_empty() {
        html += "<p>Nobody yet.</p>\n";
        return html;
    }
    let columns: &[&str] = match category {
        Category::Passing => &["Comp-Att", "Yards", "TD", "INT"],
        Category::Rushing => &["Carries", "Yards", "Avg", "TD"],
        Category::Receiving => &["Catches", "Yards", "TD"],
        Category::Tackles => &["Tackles"],
        Category::Sacks => &["Sacks"],
        Category::Interceptions => &["INT"],
    };
    html += "<div class=\"table-wrap\" tabindex=\"0\"><table>\n<thead><tr><th scope=\"col\">Player</th>";
    if league {
        html += "<th scope=\"col\">Team</th>";
    }
    for column in columns {
        let _ = write!(html, "<th scope=\"col\">{column}</th>");
    }
    html += "</tr></thead>\n<tbody>\n";
    for player in players {
        let _ = write!(
            html,
            "<tr><th scope=\"row\">{} <span class=\"position\">{}</span></th>",
            escape(&player.name),
            escape(&player.position)
        );
        if league {
            let _ = write!(html, "<td>{}</td>", escape(nickname(&player.team)));
        }
        let cells = match category {
            Category::Passing => vec![
                format!("{}-{}", count(player.completions), count(player.attempts)),
                count(player.passing_yards),
                count(player.passing_tds),
                count(player.interceptions_thrown),
            ],
            Category::Rushing => vec![
                count(player.carries),
                count(player.rushing_yards),
                if player.carries > 0.0 {
                    format!("{:.1}", player.rushing_yards / player.carries)
                } else {
                    "0.0".to_string()
                },
                count(player.rushing_tds),
            ],
            Category::Receiving => vec![
                count(player.receptions),
                count(player.receiving_yards),
                count(player.receiving_tds),
            ],
            Category::Tackles => vec![count(player.tackles)],
            Category::Sacks => vec![count(player.sacks)],
            Category::Interceptions => vec![count(player.interceptions)],
        };
        for cell in cells {
            let _ = write!(html, "<td class=\"ds-num\">{cell}</td>");
        }
        html += "</tr>\n";
    }
    html += "</tbody>\n</table></div>\n";
    html
}

/// Where the numbers come from and how fresh they are (rule 1).
fn source(stats: &Stats) -> String {
    let built = moment_label(&stats.built_at);
    if stats.unavailable.is_some() {
        return format!(
            "<p class=\"source\">We couldn't read this season's stats from nflverse when the site was last built ({built}), so they aren't here right now. They come back with the next build.</p>\n"
        );
    }
    let mut text = String::from("<p class=\"source\">");
    if let Some(week) = stats.source.through_week {
        let _ = write!(text, "Through week {week}. ");
    }
    text += "Stats from nflverse (CC-BY-4.0)";
    if let Some(updated) = &stats.source.updated {
        let _ = write!(text, ", updated {}", moment_label(updated));
    }
    let _ = write!(
        text,
        ", built {built}. nflverse adds games overnight after game days and the league's stat corrections by Thursday; this page has them the next morning."
    );
    if let Some(behind) = &stats.behind {
        let _ = write!(text, " <strong>{}</strong>", escape(behind));
    }
    text += "</p>\n";
    text
}

/// The port's name for a category: "passing".
fn key(category: Category) -> &'static str {
    match category {
        Category::Passing => "passing",
        Category::Rushing => "rushing",
        Category::Receiving => "receiving",
        Category::Tackles => "tackles",
        Category::Sacks => "sacks",
        Category::Interceptions => "interceptions",
    }
}

/// A count as a fan reads it: "3,012", "11.5" for half sacks.
pub fn count(value: f64) -> String {
    signed_count(value, false)
}

fn signed_count(value: f64, signed: bool) -> String {
    let sign = if value < 0.0 {
        "-"
    } else if signed && value > 0.0 {
        "+"
    } else {
        ""
    };
    let magnitude = value.abs();
    let whole = magnitude.trunc();
    let mut digits = format!("{whole:.0}");
    let mut grouped = String::new();
    while digits.len() > 3 {
        let tail = digits.split_off(digits.len() - 3);
        grouped = format!(",{tail}{grouped}");
    }
    let fraction = if (magnitude - whole).abs() > 1e-9 {
        format!("{:.1}", magnitude - whole)
            .trim_start_matches('0')
            .to_string()
    } else {
        String::new()
    };
    format!("{sign}{digits}{grouped}{fraction}")
}

/// "1st", "2nd", "11th", "23rd".
pub fn ordinal(rank: usize) -> String {
    let suffix = match (rank % 10, rank % 100) {
        (_, 11..=13) => "th",
        (1, _) => "st",
        (2, _) => "nd",
        (3, _) => "rd",
        _ => "th",
    };
    format!("{rank}{suffix}")
}
