//! The `/injuries` page, written from the report in `injuries.rs`: one
//! folded game per game of the week with both teams' injury reports, so the
//! menu's link to `/injuries#<team>` opens the chosen team and its
//! opponent together (decisions 0018 and 0021). Static HTML in the app's
//! look (`chrome.rs`): it reads with script off, and links nothing off the
//! site.

use std::fmt::Write as _;

use bear_down_core::kickoff::{self, moment_label};
use bear_down_core::nav::Place;
use bear_down_core::{Date, Team};

use crate::chrome::Content;
use crate::injuries::{Player, Report, ReportGame, final_report_day};
use crate::prerender::escape;
use crate::standings::kickoff_name;
use crate::static_weeks::{self, Span, Weeks};
use crate::why::nickname;

const DESCRIPTION: &str = "Each NFL team's injury report for this week's games: player, game status, injury and practice.";

/// The injuries page around `body`, with the site's menu (`chrome.rs`).
fn shell(title: &str, description: &str, body: &str) -> String {
    week_shell(crate::injuries::PATH, None, title, description, body)
}

/// [`shell`] at `path`, for the picked `week` ("2026-15").
fn week_shell(
    path: &str,
    week: Option<&str>,
    title: &str,
    description: &str,
    body: &str,
) -> String {
    crate::chrome::week_page(
        path,
        Some(Place::Injuries),
        None,
        week,
        title,
        description,
        body,
    )
}

/// The whole page.
pub fn page(report: &Report, weeks: &Weeks) -> String {
    let content = content(report);
    let body = bar(weeks, None) + &content.body + &fresh_script(&report.built_at);
    shell(&content.title, DESCRIPTION, &body)
}

/// The week bar on this page.
pub fn bar(weeks: &Weeks, picked: Option<u8>) -> String {
    weeks.bar(picked, |week| Place::Injuries.href_in(None, week))
}

/// The page of one `week`, whose own report is `own`: `latest` for the week
/// being played, never another week's reports for any other.
pub fn week_page(latest: &Report, own: &Report, weeks: &Weeks, week: u8, span: Span) -> String {
    let value = weeks.value(week);
    let title = title(week);
    let top = bar(weeks, Some(week)) + &format!("<h1>{title}</h1>\n");
    let reported = own.report_week.is_some();
    let (path, body) = match span {
        Span::Now => return page(latest, weeks),
        // The first reports can be out before the week before is over.
        Span::Ahead if reported => (crate::injuries::PATH.to_string(), games(own, week)),
        Span::Ahead => (
            crate::injuries::PATH.to_string(),
            format!(
                "<p>These reports aren't out yet. A week's first ones come out midweek, before its games.</p>\n<p><a href=\"{}\">See the latest injury reports</a></p>\n",
                crate::injuries::PATH
            ),
        ),
        Span::Past => (
            format!("{}/{value}", crate::injuries::PATH),
            if reported {
                format!(
                    "{}{}<p class=\"source\">Reports from nflverse (CC-BY-4.0), which republishes the league's. Inactives, named 90 minutes before kickoff, aren't here.</p>\n{PAST_READING}",
                    static_weeks::note(&format!("The last reports before the week {week} games.")),
                    game_list(own, week, "had no game that week"),
                )
            } else {
                format!("<p>nflverse has no injury reports for week {week}.</p>\n")
            },
        ),
    };
    week_shell(&path, Some(&value), &title, DESCRIPTION, &(top + &body))
}

fn title(week: u8) -> String {
    format!("Week {week} NFL injury reports")
}

/// Swaps in a newer report than the one built at `built_at` when the live
/// Worker has one (`chrome.rs`).
fn fresh_script(built_at: &str) -> String {
    crate::chrome::newer_script("/api/injuries", built_at)
}

/// The report as the page shows it.
pub fn content(report: &Report) -> Content {
    let Some(week) = report.week else {
        return Content {
            title: "NFL injury reports".to_string(),
            body: format!(
                "<h1>NFL injury reports</h1>\n<p>The {} season is over, so there are no injury reports until next season's first week. Built {}.</p>\n",
                report.season,
                moment_label(&report.built_at)
            ),
        };
    };
    let title = title(week);
    Content {
        body: format!("<h1>{title}</h1>\n{}", games(report, week)),
        title,
    }
}

/// The week's reports as they are now: the notices, the games, and how fresh
/// it all is.
fn games(report: &Report, week: u8) -> String {
    let list = game_list(report, week, "have no game this week, so no report");
    notice(report, week) + &list + &source(report) + READING
}

/// Each game with its reports, then the teams with none, who `are_off`.
fn game_list(report: &Report, week: u8, are_off: &str) -> String {
    let mut body = String::new();
    for game in &report.games {
        body += &game_section(report, game, week);
    }
    if !report.byes.is_empty() {
        let names: Vec<String> = report.byes.iter().map(|abbr| name(abbr)).collect();
        let anchors: String = report
            .byes
            .iter()
            .map(|abbr| format!("<span id=\"{}\"></span>", abbr.to_lowercase()))
            .collect();
        let _ = writeln!(
            body,
            "<h2>On a bye</h2>\n<p>{anchors}{} {are_off}.</p>",
            crate::why::list(&names)
        );
    }
    body
}

/// The page when the reports couldn't be read this time (rule 2).
pub fn unavailable(built_at: &str) -> String {
    shell(
        "NFL injury reports",
        DESCRIPTION,
        &format!(
            "<h1>NFL injury reports</h1>\n<p>We couldn't read this week's injury reports at the last build ({}). They return once we can.</p>\n{}",
            moment_label(built_at),
            // Any report the live Worker has beats none.
            fresh_script("")
        ),
    )
}

/// What the page shows when it isn't this week's reports, or isn't fresh,
/// above the games it changes the meaning of (rule 1).
fn notice(report: &Report, week: u8) -> String {
    let mut text = String::new();
    match report.report_week {
        Some(reported) if reported == week => {}
        Some(reported) => {
            let _ = writeln!(
                text,
                "<p class=\"behind\">Week {week}'s first reports come out midweek (Wednesday for Sunday games); these are the week {reported} reports.</p>"
            );
        }
        None => text += "<p class=\"behind\">No injury reports yet this season.</p>\n",
    }
    if report.behind {
        let _ = writeln!(
            text,
            "<p class=\"behind\"><strong>Not updated since {}.</strong> nflverse normally updates daily in season, so a status may have changed.</p>",
            report
                .updated_at
                .as_deref()
                .map(moment_label)
                .unwrap_or_default()
        );
    }
    text
}

/// Where the reports come from, how old they are, and what they can't see,
/// after the games (rule 1; decision 0021, part 4).
fn source(report: &Report) -> String {
    let mut text = String::from(
        "<p class=\"source\">Reports from nflverse (CC-BY-4.0), which republishes the league's; ",
    );
    match &report.updated_at {
        Some(updated) => {
            let _ = write!(text, "updated {}", moment_label(updated));
        }
        None => text += "we couldn't tell when nflverse last updated them",
    }
    let _ = write!(
        text,
        ", this page was built {}.",
        moment_label(&report.built_at)
    );
    text += " Inactives, named 90 minutes before kickoff, and later changes aren't here.</p>\n";
    text
}

/// One game, closed until opened: both teams' reports under the kickoff.
/// The page is the week's games, one line each, and opens on the game its
/// address names (`/injuries#chi`, by `/pages.js`; browsers that open a
/// closed `<details>` for its fragment do it with script off too), so it
/// is one game long instead of sixteen (decision 0021, part 3). The
/// anchors sit in the closed part, so following one opens it.
fn game_section(report: &Report, game: &ReportGame, week: u8) -> String {
    let (day, time) = game.kickoff;
    let mut html = format!(
        "<details class=\"report-game\"><summary><h2>{} at {}</h2> <span class=\"when\">{}</span></summary>\n<div class=\"report-body\"><span id=\"{}\"></span><span id=\"{}\"></span>\n",
        short(&game.away),
        short(&game.home),
        kickoff_name(&game.id, day, time),
        game.away.to_lowercase(),
        game.home.to_lowercase(),
    );
    let set = !kickoff::day_not_set(&game.id, game.gametime.as_deref());
    for team in [&game.away, &game.home] {
        html += &team_report(
            team,
            report.teams.get(team),
            report,
            week,
            set.then_some(day),
        );
    }
    html += "</div></details>\n";
    html
}

/// One team's report, or a line saying no one is on it and, until its final
/// report is in, the day that comes out. `gameday` is `None` while the league
/// hasn't set it.
fn team_report(
    team: &str,
    players: Option<&Vec<Player>>,
    report: &Report,
    week: u8,
    gameday: Option<Date>,
) -> String {
    let mut html = format!("<h3>{}</h3>\n", name(team));
    let final_in = report.final_reports.iter().any(|reported| reported == team);
    let Some(players) = players.filter(|players| !players.is_empty()) else {
        let reported = report.report_week.unwrap_or(week);
        let yet = if reported == week && !final_in {
            gameday.map_or_else(
                || " yet; its final report isn't out".to_string(),
                |day| {
                    let due = final_report_day(day).to_string();
                    format!(
                        " yet; its final report comes out {}",
                        kickoff::label(&due, None)
                    )
                },
            )
        } else {
            String::new()
        };
        let _ = writeln!(html, "<p>No one on the week {reported} report{yet}.</p>");
        return html;
    };
    let no_status = if final_in { "None" } else { "Not known yet" };
    html += "<div class=\"table-wrap\" tabindex=\"0\"><table>\n<thead><tr><th scope=\"col\">Player</th><th scope=\"col\">Game status</th><th scope=\"col\">Injury</th><th scope=\"col\">Practice</th></tr></thead>\n<tbody>\n";
    for player in players {
        let _ = writeln!(
            html,
            "<tr><th scope=\"row\">{} ({})</th><td>{}</td><td>{}</td><td>{}</td></tr>",
            escape(&player.name),
            escape(&player.position),
            escape(player.status.as_deref().unwrap_or(no_status)),
            escape(&player.injury),
            escape(player.practice.as_deref().unwrap_or("Not listed")),
        );
    }
    html += "</tbody>\n</table></div>\n";
    html
}

/// What the columns mean.
const READING: &str = "<h2 id=\"reading\">Reading a report</h2>
<ul>
<li><strong>Practice</strong>: the last practice of the week, Did not practice, Limited or Full.</li>
<li><strong>Game status</strong>, from the team's final report: <strong>Out</strong>, <strong>Doubtful</strong> (unlikely to play), <strong>Questionable</strong> (uncertain). <strong>None</strong>: expected to play. <strong>Not known yet</strong>: that report wasn't in when this page was built, so we can't say.</li>
<li><strong>Final reports</strong> come two days before a Saturday, Sunday or Monday game, and the day before any other. They show here the next morning, soon after nflverse has them (about 2 AM ET); the line under the games says when this page was built.</li>
<li><strong>Rest (not an injury)</strong>: a planned day off, usually for a veteran.</li>
</ul>
";

/// What the columns mean on a played week's page, where every report is in.
const PAST_READING: &str = "<h2 id=\"reading\">Reading a report</h2>
<ul>
<li><strong>Practice</strong>: the last practice of the week, Did not practice, Limited or Full.</li>
<li><strong>Game status</strong>, from the team's final report: <strong>Out</strong>, <strong>Doubtful</strong> (unlikely to play), <strong>Questionable</strong> (uncertain). <strong>None</strong>: expected to play.</li>
<li><strong>Rest (not an injury)</strong>: a planned day off, usually for a veteran.</li>
</ul>
";

/// "Chicago Bears", or the abbreviation if nflverse uses one we don't know.
fn name(abbr: &str) -> String {
    Team::from_abbr(abbr).map_or_else(|| escape(abbr), crate::standings::team_name)
}

/// "Bears".
fn short(abbr: &str) -> String {
    Team::from_abbr(abbr).map_or_else(|| escape(abbr), |team| nickname(team).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::injuries::tests::{report_at, weeks_at};

    /// The latest page for `report`.
    fn page(report: &Report) -> String {
        super::page(report, &weeks_at(report.week.unwrap_or(19)))
    }

    fn html(week: u8) -> String {
        page(&report_at(
            week,
            Some("2024-12-14T07:00:00Z"),
            "2024-12-14T09:00:00Z",
        ))
    }

    #[test]
    fn shows_both_teams_of_each_game_with_anchors() {
        let html = html(15);
        assert!(html.contains("<h1>Week 15 NFL injury reports</h1>"));
        assert!(html.contains("<details class=\"report-game\"><summary><h2>Bears at Vikings</h2> <span class=\"when\">Mon, Dec 16, time not set</span></summary>\n<div class=\"report-body\"><span id=\"chi\"></span><span id=\"min\"></span>\n"), "{html}");
        // Every game starts closed.
        assert!(!html.contains("<details class=\"report-game\" open"));
        assert!(html.contains("<h3>Chicago Bears</h3>"));
        assert!(html.contains(
            "<tr><th scope=\"row\">Jaylon Johnson (CB)</th><td>Out</td><td>Groin</td><td>Did not practice</td></tr>"
        ));
        assert!(html.contains("<th scope=\"row\">D'Andre Swift (RB)</th>"));
        assert!(html.contains("<td>Toe, turf</td>"));
        // A team with no one listed says so instead of an empty table.
        assert!(html.contains("<h3>Green Bay Packers</h3>\n<p>No one on the week 15 report.</p>"));
        // Every team playing has an anchor for the guide's link.
        assert_eq!(html.matches("<span id=\"").count(), 32);
    }

    #[test]
    fn says_none_only_once_the_final_report_is_in() {
        let status = |mut report: Report, final_in: bool| {
            if !final_in {
                report.final_reports.retain(|team| team != "CHI");
            }
            let html = page(&report);
            let row = html.lines().find(|line| line.contains("Kyler Gordon"));
            row.unwrap_or_default().to_string()
        };
        let report = || report_at(15, Some("2024-12-12T07:00:00Z"), "2024-12-12T09:00:00Z");
        assert!(status(report(), true).contains("<td>None</td>"));
        assert!(status(report(), false).contains("<td>Not known yet</td>"));
        // A team with no one listed is still waiting for its report too.
        assert!(page(&report()).contains("<p>No one on the week 15 report yet"));
        assert!(html(15).contains("<strong>Not known yet</strong>: that report wasn't in"));
    }

    #[test]
    fn names_the_day_a_final_report_comes_out() {
        let line = |report: &Report, team: &str| {
            let html = page(report);
            let after = html.split(&format!("<h3>{team}</h3>\n")).nth(1);
            let line = after.and_then(|after| after.lines().next());
            line.unwrap_or_default().to_string()
        };
        // On Thursday, for a game on Sunday, Dec 15.
        let mut report = report_at(15, Some("2024-12-12T07:00:00Z"), "2024-12-12T09:00:00Z");
        assert_eq!(
            line(&report, "Green Bay Packers"),
            "<p>No one on the week 15 report yet; its final report comes out Fri, Dec 13.</p>"
        );
        // For one on Monday, Dec 16.
        report.teams.remove("CHI");
        report.final_reports.retain(|team| team != "CHI");
        assert_eq!(
            line(&report, "Chicago Bears"),
            "<p>No one on the week 15 report yet; its final report comes out Sat, Dec 14.</p>"
        );
        // Week 18 has no day until the league sets it.
        let mut last = report_at(18, Some("2025-01-01T07:00:00Z"), "2025-01-01T09:00:00Z");
        last.report_week = last.week;
        last.final_reports.clear();
        assert_eq!(
            line(&last, "Green Bay Packers"),
            "<p>No one on the week 18 report yet; its final report isn't out.</p>"
        );
    }

    #[test]
    fn names_its_source_date_and_what_it_cannot_see() {
        let html = html(15);
        assert!(html.contains("Reports from nflverse (CC-BY-4.0)"));
        assert!(html.contains(
            "updated Sat, Dec 14 · 2:00 AM ET, this page was built Sat, Dec 14 · 4:00 AM ET."
        ));
        assert!(html.contains("90 minutes before kickoff"));
        assert!(!html.contains("Not updated since"));
        let behind = page(&report_at(
            15,
            Some("2024-12-10T07:00:00Z"),
            "2024-12-14T09:00:00Z",
        ));
        assert!(behind.contains("<strong>Not updated since Tue, Dec 10 · 2:00 AM ET.</strong>"));
    }

    #[test]
    fn before_this_weeks_reports_says_whose_week_it_shows() {
        let html = page(&report_at(
            16,
            Some("2024-12-17T07:00:00Z"),
            "2024-12-17T09:00:00Z",
        ));
        assert!(html.contains("Week 16's first reports come out midweek"));
        assert!(html.contains("these are the week 15 reports"));
    }

    #[test]
    fn asks_for_a_newer_report_than_its_own() {
        // /newer.js compares with when this page was built.
        assert!(html(15).contains(
            "<script src=\"/newer.js\" data-from=\"/api/injuries\" data-built-at=\"2024-12-14T09:00:00Z\" defer></script>\n</main>"
        ));
        // A page with no report takes any.
        assert!(unavailable("2026-12-14T00:31:07Z").contains("data-built-at=\"\""));
        // What it is handed has no script of its own.
        let report = report_at(15, Some("2024-12-14T07:00:00Z"), "2024-12-14T09:00:00Z");
        let content = content(&report);
        assert_eq!(content.title, "Week 15 NFL injury reports");
        assert!(
            content
                .body
                .starts_with("<h1>Week 15 NFL injury reports</h1>")
        );
        assert!(!content.body.contains("<script"));
    }

    #[test]
    fn a_finished_season_says_so() {
        let html = html(19);
        assert!(html.contains("The 2024 season is over"));
        assert!(!html.contains("<table>"));
    }

    #[test]
    fn links_nothing_off_the_site_and_has_no_inline_script() {
        for html in [html(15), unavailable("2026-12-14T00:31:07Z")] {
            let lower = crate::head::without_own_addresses(&html).to_lowercase();
            for banned in [
                "github", "http://", "https://", "<script>", "style=", "<img", "00-00",
            ] {
                assert!(!lower.contains(banned), "{banned:?} on the injuries page");
            }
            assert!(html.contains("<link rel=\"stylesheet\" href=\"/pages.css\">"));
            assert!(html.contains("<a href=\"/\">"));
        }
    }
}
