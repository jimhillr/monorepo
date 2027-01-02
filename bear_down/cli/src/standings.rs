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
//! (rule 2). Between deploys the page takes the standings the live Worker
//! read after the last final (`compute/standings.rs`,
//! `live/src/standings.rs`).
//!
//! Every regular-season week has a page beside it (`/standings/2026-15`,
//! BEAR-025, `static_weeks.rs`): a played week's shows the standings as they
//! stood after it, and any other's the latest.
//!
//! `bear_down standings [--out <path>] [--games <path or URL>]`, run by the
//! release task after `bear_down page --site`, which writes the
//! stylesheet it links.

use std::fmt::Write as _;
use std::path::Path;
use std::time::SystemTime;

use anyhow::{Context, bail};
use bear_down_core::kickoff::{self, moment_label};
use bear_down_core::nav::Place;
use bear_down_core::picture::Results;
use bear_down_core::standings::wild_cards;
use bear_down_core::{
    Conference, Date, Game, Kickoff, Procedure, Race, Schedule, Season, Standings, Status, Team,
    Tiebreak,
};

use crate::chrome::{Content, newer_script};
use crate::clinch::Marks;
use crate::static_weeks::{self, Span, Weeks};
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
    /// Where to write `results.json`, the season's finals for the
    /// page's playoff picture if the scores hold (`bear_down_core::picture`),
    /// if anywhere.
    results: Option<String>,
}

pub fn parse_args(args: impl IntoIterator<Item = String>) -> anyhow::Result<Args> {
    let mut parsed = Args {
        out: "standings.html".to_string(),
        games: crate::GAMES_URL.to_string(),
        results: None,
    };
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        let mut value = || args.next().with_context(|| format!("{arg} needs a value"));
        match arg.as_str() {
            "--out" => parsed.out = value()?,
            "--games" => parsed.games = value()?,
            "--results" => parsed.results = Some(value()?),
            other => bail!(
                "unknown argument {other:?}\nusage: bear_down standings [--out <path>] [--games <path or URL>] [--results <path>]"
            ),
        }
    }
    Ok(parsed)
}

/// Writes the page. When the games file can't be read or makes no
/// standings, it writes a page that says so and still succeeds: a missing
/// section never stops the guide shipping (decision 0018, rule 2). With
/// `--results` it also writes `results.json` from the same games; without
/// games it writes none, and the page shows no live playoff picture.
pub fn run(args: &Args) -> anyhow::Result<()> {
    let built_at = crate::rfc3339(SystemTime::now());
    let schedule = read_schedule(&args.games);
    let html = match schedule
        .as_ref()
        .map_err(|e| anyhow::anyhow!("{e:#}"))
        .and_then(|s| {
            let season = s.latest_season().context("games.csv has no games")?;
            page(&season, &built_at)
        }) {
        Ok(html) => html,
        Err(error) => {
            eprintln!("bear_down: standings not built, writing the fallback page: {error:#}");
            unavailable(&built_at)
        }
    };
    std::fs::write(&args.out, html).with_context(|| format!("couldn't write {}", args.out))?;
    eprintln!("bear_down: wrote the standings page to {}", args.out);
    if let Ok(schedule) = &schedule {
        write_weeks(
            &Path::new(&args.out).with_extension(""),
            schedule,
            &built_at,
        )?;
    }
    if let Some(out) = &args.results {
        match schedule.ok().as_ref().and_then(Schedule::latest_season) {
            Some(season) => {
                let results = Results::from_season(&season, &built_at);
                std::fs::write(out, serde_json::to_string(&results)?)
                    .with_context(|| format!("couldn't write {out}"))?;
                eprintln!("bear_down: wrote {} finals to {out}", results.games.len());
            }
            None => eprintln!("bear_down: no results to write to {out}"),
        }
    }
    Ok(())
}

/// Writes the page of every regular-season week into `dir`, as
/// `2026-15.html`. One that can't be worked out says so, as the page itself
/// does.
fn write_weeks(dir: &Path, schedule: &Schedule, built_at: &str) -> anyhow::Result<()> {
    let Some(season) = schedule.latest_season() else {
        return Ok(());
    };
    let weeks = Weeks::of(&season);
    crate::archive::on_every_core(weeks.pages().collect(), |(week, span)| {
        let html = week_page(schedule, &season, &weeks, week, span, built_at).unwrap_or_else(|e| {
            eprintln!("bear_down: no standings for week {week}: {e:#}");
            unavailable(built_at)
        });
        static_weeks::write(&dir.join(format!("{}.html", weeks.value(week))), &html)
    })
}

fn read_schedule(games: &str) -> anyhow::Result<Schedule> {
    crate::schedule::parse(&crate::read_games(games)?)
}

/// The whole page for `season`, built at `built_at` (RFC 3339 UTC), with
/// the scripts that show its "not updated since" note and take newer
/// standings from the live Worker.
pub fn page(season: &Season<'_>, built_at: &str) -> anyhow::Result<String> {
    latest(season, &bar(&Weeks::of(season), None), None, built_at)
}

/// The latest standings under `top`, on the page of `week` ("2026-17") if it
/// is one's.
fn latest(
    season: &Season<'_>,
    top: &str,
    week: Option<&str>,
    built_at: &str,
) -> anyhow::Result<String> {
    let Content { title, body } = content(season, built_at)?;
    let mut body = format!("{top}{body}");
    if body.contains("data-stale-after") {
        body += &stale_script();
    }
    body += &newer_script(NEWER, built_at);
    Ok(week_shell(PATH, week, &title, DESCRIPTION, &body))
}

/// The page of one `week`: the standings after it once it is over, or the
/// latest.
fn week_page(
    schedule: &Schedule,
    season: &Season<'_>,
    weeks: &Weeks,
    week: u8,
    span: Span,
    built_at: &str,
) -> anyhow::Result<String> {
    let value = weeks.value(week);
    match span {
        Span::Now => latest(season, &bar(weeks, None), None, built_at),
        Span::Ahead => {
            let top = bar(weeks, Some(week)) + &static_weeks::ahead_note(week, "standings");
            latest(season, &top, Some(&value), built_at)
        }
        Span::Past => {
            let after = week.saturating_add(1);
            // Nothing is left to unplay after the last week.
            let then = match season.week(after) {
                Some(_) => schedule.as_of(season.year, after)?,
                None => schedule.clone(),
            };
            let then = then.season(season.year).context("the season is gone")?;
            let Content { title, body } = content_after(&then, week)?;
            Ok(week_shell(
                &format!("{PATH}/{value}"),
                Some(&value),
                &title,
                DESCRIPTION,
                &(bar(weeks, Some(week)) + &body),
            ))
        }
    }
}

/// The week bar on this page.
pub fn bar(weeks: &Weeks, picked: Option<u8>) -> String {
    weeks.bar(picked, |week| Place::Standings.href_in(None, week))
}

const DESCRIPTION: &str = "Every NFL division and both conferences' playoff seeding, with the tiebreaker that decides each tie and who is in the hunt, clinched or eliminated.";

/// Where the live Worker answers newer standings (`live/src/standings.rs`).
const NEWER: &str = "/api/standings";

/// What the page says for `season`, as of `built_at` (RFC 3339 UTC).
pub fn content(season: &Season<'_>, built_at: &str) -> anyhow::Result<Content> {
    let title = if is_over(season) {
        format!("{} final NFL standings", season.year)
    } else {
        format!("{} NFL standings", season.year)
    };
    tables(season, title, &freshness(season, built_at))
}

/// What the page says for `season` as it stood after `week`. It names no
/// build time: it doesn't change.
fn content_after(season: &Season<'_>, week: u8) -> anyhow::Result<Content> {
    let title = format!("{} NFL standings after week {week}", season.year);
    let source = format!(
        "<p class=\"source\">{}.</p>\n",
        source_words(season).unwrap_or_else(|| "From the nflverse schedule".to_string())
    );
    tables(season, title, &source)
}

/// Whether every regular-season game has been played.
fn is_over(season: &Season<'_>) -> bool {
    season.regular_season().all(Game::is_played)
}

/// Both conferences' tables under `title`, then `source` and what the marks
/// mean.
fn tables(season: &Season<'_>, title: String, source: &str) -> anyhow::Result<Content> {
    let standings = Standings::from_season(season)?;
    let race = Race::new(season, &standings);
    let marks = Marks::new(season);
    let finished = is_over(season);
    let mut body = format!("<h1>{title}</h1>\n");
    for conference in [Conference::Afc, Conference::Nfc] {
        body += &conference_section(
            season.year,
            conference,
            &standings,
            &race,
            marks.as_ref(),
            finished,
        );
    }
    body += source;
    body += LEGEND;
    Ok(Content { title, body })
}

/// The page when the standings couldn't be built this time.
pub fn unavailable(built_at: &str) -> String {
    shell(
        "NFL standings",
        "Every NFL division and both conferences' playoff seeding.",
        &format!(
            "<h1>NFL standings</h1>\n<p>We couldn't read this season's results at the last build ({}). The standings return with the next build, within about an hour of the next final on game days.</p>\n<script src=\"{STALE_SCRIPT}\" defer></script>\n{}",
            moment_label(built_at),
            // Any standings the live Worker has beat none.
            newer_script(NEWER, "")
        ),
    )
}

/// What the marks mean, and what "for sure" rests on.
const LEGEND: &str = "<h2 id=\"marks\">What marks mean</h2>
<ul>
<li><strong>Clinched No. 1 seed</strong>: first in the conference, whatever happens.</li>
<li><strong>Clinched division</strong>: no rival can catch them.</li>
<li><strong>Clinched playoff spot</strong>: in, the division still open.</li>
<li><strong>In the hunt</strong>: can still make the playoffs.</li>
<li><strong>Eliminated</strong>: out, whatever happens.</li>
<li><strong>Magic number</strong>: that many of the team's wins plus the rival's losses, in any mix, clinch it. It includes 1 for finishing level, counted for the rival until the team is sure to win that tie. Beating the rival is a win and a loss, and can settle the tie too, so it takes 2 or 3 off. With more than one rival, every number has to reach zero.</li>
</ul>
<p class=\"source\">Marks and magic numbers come from results and tiebreakers, never from odds. A tie that rests on strength of victory or strength of schedule is settled once no games left can change it. One that rests on points stays open until the last game. Ties in the tables use the NFL's steps up to strength of schedule, not the points steps.</p>
";

/// "Worked out by Bear Down from nflverse results through Dec 21", or
/// `None` before the first game.
fn source_words(season: &Season<'_>) -> Option<String> {
    let through = season
        .regular_season()
        .filter(|game| game.is_played())
        .map(|game| game.gameday)
        .max()?;
    Some(format!(
        "Worked out by Bear Down from nflverse results through {}",
        day_name(through)
    ))
}

/// Where the standings come from and how fresh they are (rule 1).
fn freshness(season: &Season<'_>, built_at: &str) -> String {
    let next = season
        .regular_season()
        .filter(|game| !game.is_played())
        .min_by_key(|game| (game.gameday, game.gametime));
    let mut text = String::from("<p class=\"source\">");
    text += &source_words(season)
        .unwrap_or_else(|| "No games played yet; from the nflverse schedule".to_string());
    let _ = write!(text, "; built {}.", moment_label(built_at));
    if let Some(game) = next {
        let _ = write!(
            text,
            " Next game: {}. No final here an hour after it ends means the page is behind.",
            kickoff_name(&game.id, game.gameday, game.gametime)
        );
    }
    text += "</p>\n";
    if let Some(game) = next {
        text += &behind_note(game, built_at, "standings");
    }
    text
}

/// How long after the next kickoff the page counts as behind: about three
/// and a half hours of game, then the hour the page allows for its final.
const STALE_AFTER_KICKOFF_MS: f64 = 4.0 * 3_600_000.0;

/// When the page counts as behind: `next`'s kickoff plus about four hours
/// (RFC 3339 UTC). nflverse lists some games without a time; those count
/// from the end of their day.
pub fn stale_after(next: &Game) -> Option<String> {
    let time = next
        .gametime
        .map_or_else(|| "23:59".to_string(), |time| time.to_string());
    let kickoff = kickoff::kickoff_ms(&next.gameday.to_string(), Some(&time))?;
    // A kickoff after 1970 and before the year 584 million fits a u64.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let ms = (kickoff + STALE_AFTER_KICKOFF_MS).max(0.0) as u64;
    Some(crate::rfc3339(
        SystemTime::UNIX_EPOCH + std::time::Duration::from_millis(ms),
    ))
}

/// The "not updated since" note (rule 1), for once `next`'s final should
/// be on the page. A page built after that time (nflverse was behind) shows
/// it from the start, so it reads with JavaScript off; otherwise it starts
/// hidden and `/stale.js` (same origin, for the CSP's `script-src 'self'`)
/// shows it when the fan's clock passes `data-stale-after`. With script
/// off, the sentence above still names the kickoff to compare with. `what`
/// names what may be missing the result: "standings".
pub fn behind_note(next: &Game, built_at: &str, what: &str) -> String {
    let Some(after) = stale_after(next) else {
        return String::new();
    };
    // Both are RFC 3339 UTC with the same shape, so they sort as text.
    let hidden = if built_at < after.as_str() {
        " hidden"
    } else {
        ""
    };
    format!(
        "<p class=\"behind\" data-stale-after=\"{after}\"{hidden}><strong>Not updated since {}.</strong> The game that kicked off {} should be here by now, so these {what} may be missing its result.</p>\n",
        moment_label(built_at),
        kickoff_name(&next.id, next.gameday, next.gametime),
    )
}

/// Shows a note marked `data-stale-after` once its time has passed
/// (`web/public/stale.js`).
const STALE_SCRIPT: &str = "/stale.js";

/// The tag for [`STALE_SCRIPT`], last on a page with such a note.
pub fn stale_script() -> String {
    format!("<script src=\"{STALE_SCRIPT}\" defer></script>\n")
}

/// One conference: its seeding, then its four divisions.
fn conference_section(
    year: u16,
    conference: Conference,
    standings: &Standings,
    race: &Race,
    marks: Option<&Marks>,
    finished: bool,
) -> String {
    let seeds = 4 + wild_cards(year);
    // Ranking all sixteen teams, not just the seeds, so the page can show
    // who is next in line.
    let mut ties = Vec::new();
    let order = standings.seeds_traced(conference, 12, &mut |_| 0, &mut |tie| ties.push(tie));
    let seeded = &order[..seeds.min(order.len())];
    // Once every game is played the seeding has settled every tie.
    let status = |team: Team| match (marks, race.status(team)) {
        _ if finished && order.first() == Some(&team) => "Clinched No. 1 seed",
        (_, Status::InTheHunt) if finished && seeded.contains(&team) => {
            Status::ClinchedPlayoffs.name()
        }
        (_, Status::InTheHunt) if finished => Status::Eliminated.name(),
        (Some(marks), _) => marks.name(team),
        (None, status) => status.name(),
    };
    let mut html = format!("<h2>{conference}</h2>\n<h3>{conference} playoff seeding</h3>\n");
    html += "<div class=\"table-wrap\" tabindex=\"0\"><table>\n<thead><tr><th scope=\"col\">Seed</th><th scope=\"col\">Team</th><th scope=\"col\">Record</th><th scope=\"col\">Status</th></tr></thead>\n<tbody>\n";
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
            status(team),
        );
    }
    html += "</tbody>\n</table></div>\n";
    if let Some(marks) = marks {
        html += &magic_line("Playoff magic numbers", marks.playoff_line(seeded));
        let top = order.first().and_then(|&team| marks.top_seed_line(team));
        html += &magic_line("No. 1 seed magic number", top);
    }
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
            "<h3>{division}</h3>\n<div class=\"table-wrap\" tabindex=\"0\"><table>\n<thead><tr><th scope=\"col\">Team</th><th scope=\"col\">Record</th><th scope=\"col\">Division</th><th scope=\"col\">Conference</th><th scope=\"col\">Status</th></tr></thead>\n<tbody>\n"
        );
        let leader = ranking.first().copied();
        for team in ranking {
            let _ = writeln!(
                html,
                "<tr><th scope=\"row\">{}</th><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>",
                team_name(team),
                standings.record(team),
                standings.division_record(team),
                standings.conference_record(team),
                status(team),
            );
        }
        html += "</tbody>\n</table></div>\n";
        let magic = leader.and_then(|team| marks?.division_line(team));
        html += &magic_line("Magic number", magic);
        let division_ties: Vec<&Tiebreak> = ties
            .iter()
            .filter(|tie| tie.procedure == Procedure::Division)
            .filter(|tie| tie.group.first().map(|team| team.division()) == Some(division))
            .collect();
        html += &tie_notes(&division_ties, standings);
    }
    html
}

/// "Magic number, Bears: 3 vs. Lions and 2 vs. Vikings, or 2 Bears wins.", or nothing.
fn magic_line(name: &str, line: Option<String>) -> String {
    line.map_or_else(String::new, |line| {
        format!("<p class=\"magic\"><strong>{name}</strong> · {line}</p>\n")
    })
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

/// "Mon, Dec 14 · 1:00 PM ET", or "time not set" when nflverse lists none.
pub(crate) fn kickoff_name(id: &str, date: Date, time: Option<Kickoff>) -> String {
    kickoff::game_label(
        id,
        &date.to_string(),
        time.map(|time| time.to_string()).as_deref(),
    )
}

/// The standings page around `body`, with the site's menu (`chrome.rs`).
fn shell(title: &str, description: &str, body: &str) -> String {
    week_shell(PATH, None, title, description, body)
}

/// [`shell`] at `path`, for the picked `week` ("2026-15").
fn week_shell(
    path: &str,
    week: Option<&str>,
    title: &str,
    description: &str,
    body: &str,
) -> String {
    let place = Some(Place::Standings);
    crate::chrome::week_page(path, place, None, week, title, description, body)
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

    /// The page for 2024 before week 15, which several tests read: with four
    /// games left its magic numbers take the longest to work out.
    fn four_games_left() -> &'static str {
        static PAGE: std::sync::OnceLock<String> = std::sync::OnceLock::new();
        PAGE.get_or_init(|| html(2024, 15))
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
        let html = four_games_left();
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
        let html = four_games_left();
        assert!(
            html.contains("Worked out by Bear Down from nflverse results through Dec 9; built Sun, Dec 13 · 7:31 PM ET."),
            "{html}"
        );
        // The fixture has no kickoff times.
        assert!(
            html.contains(
                "Next game: Thu, Dec 12, time not set. No final here an hour after it ends"
            )
        );
        let date = Date {
            year: 2024,
            month: 12,
            day: 12,
        };
        let at =
            |hour, minute| kickoff_name("2026_14_CHI_GB", date, Some(Kickoff { hour, minute }));
        assert_eq!(at(20, 15), "Thu, Dec 12 · 8:15 PM ET");
        assert_eq!(at(0, 5), "Thu, Dec 12 · 12:05 AM ET");
        assert_eq!(at(12, 0), "Thu, Dec 12 · 12:00 PM ET");
    }

    #[test]
    fn says_when_it_is_behind_once_the_next_final_is_due() {
        // Built Dec 14, 2026, long after the fixture's next game (Dec 12,
        // 2024, no time, so it counts from the end of that day ET): the
        // build itself is behind, so the note shows with script off.
        let late = four_games_left();
        assert!(late.contains(
            "<p class=\"behind\" data-stale-after=\"2024-12-13T08:59:00Z\"><strong>Not updated since Sun, Dec 13 · 7:31 PM ET.</strong>"
        ), "{late}");
        assert!(late.contains("<script src=\"/stale.js\" defer></script>"));
        // Built before the time: hidden until /stale.js shows it.
        let schedule = schedule(2024, 15);
        let Some(season) = schedule.season(2024) else {
            panic!("schedule should have 2024");
        };
        let early = page(&season, "2024-12-10T12:00:00Z").unwrap_or_default();
        assert!(early.contains("data-stale-after=\"2024-12-13T08:59:00Z\" hidden>"));
        // A finished season has no next game, so nothing to be behind on.
        let finished = html(2024, 19);
        assert!(!finished.contains("data-stale-after"));
        assert!(!finished.contains("stale.js"));
    }

    #[test]
    fn stale_after_is_four_hours_after_kickoff_in_eastern_time() {
        let game = |month, day, time: Option<Kickoff>| Game {
            gameday: Date {
                year: 2026,
                month,
                day,
            },
            gametime: time,
            ..first_game()
        };
        // 1:00 PM EST is 18:00 UTC; four hours on.
        let sunday = game(
            12,
            20,
            Some(Kickoff {
                hour: 13,
                minute: 0,
            }),
        );
        assert_eq!(
            stale_after(&sunday).as_deref(),
            Some("2026-12-20T22:00:00Z")
        );
        // 8:20 PM EDT on Oct 4 is 00:20 UTC the next day.
        let night = game(
            10,
            4,
            Some(Kickoff {
                hour: 20,
                minute: 20,
            }),
        );
        assert_eq!(stale_after(&night).as_deref(), Some("2026-10-05T04:20:00Z"));
    }

    /// Any game of the fixture, to fill the fields a test doesn't set.
    fn first_game() -> Game {
        match schedule(2024, 1).games().first() {
            Some(game) => game.clone(),
            None => panic!("the fixture has games"),
        }
    }

    /// The page of `picked` in 2024 before `week`.
    fn week_html(week: u8, picked: u8) -> String {
        let schedule = schedule(2024, week);
        let season = schedule.season(2024).unwrap_or_else(|| panic!("2024"));
        let weeks = Weeks::of(&season);
        let span = weeks.pages().find(|(number, _)| *number == picked);
        let (_, span) = span.unwrap_or_else(|| panic!("week {picked} has a page"));
        week_page(
            &schedule,
            &season,
            &weeks,
            picked,
            span,
            "2026-12-14T00:31:07Z",
        )
        .unwrap_or_else(|error| panic!("{error:#}"))
    }

    #[test]
    fn a_played_week_shows_the_standings_as_they_stood_after_it() {
        let html = week_html(18, 16);
        assert!(html.contains("<h1>2024 NFL standings after week 16</h1>"));
        assert!(html.contains("selected>Week 16</option>"));
        // The same tables as the page had before week 17.
        let tables = |html: &str| {
            let start = html.find("</h1>").unwrap_or_default();
            let end = html.find("<p class=\"source\">").unwrap_or_default();
            html[start..end].to_string()
        };
        let then = self::html(2024, 17);
        assert_eq!(tables(&html), tables(&then));
        assert_ne!(tables(&html), tables(&self::html(2024, 18)));
        // It doesn't change, so nothing says when it was built or asks for
        // anything newer.
        assert!(html.contains("nflverse results through Dec 23.</p>"));
        assert!(!html.contains("built "));
        assert!(!html.contains("/newer.js"));
        assert!(week_html(19, 18).contains("<h1>2024 NFL standings after week 18</h1>"));
    }

    #[test]
    fn a_week_to_come_shows_the_latest_and_says_so() {
        let html = week_html(17, 18);
        assert!(html.contains("<h1>2024 NFL standings</h1>"));
        assert!(html.contains("Week 18 is still to come. These are the standings so far."));
        assert!(html.contains("selected>Week 18</option>"));
        assert!(html.contains("/newer.js"));
        // The week being played is the page without a week.
        assert_eq!(week_html(17, 17), self::html(2024, 17));
    }

    #[test]
    fn a_finished_season_says_final_and_names_no_next_game() {
        let html = html(2024, 19);
        assert!(html.contains("<h1>2024 final NFL standings</h1>"));
        assert!(!html.contains("Next game"));
        // 2024: the Lions won the NFC North at 15-2 and took the top seed.
        assert!(html.contains(
            "<tr><td>1</td><th scope=\"row\">Detroit Lions</th><td>15-2</td><td>Clinched No. 1 seed</td></tr>"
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
    fn marks_and_magic_numbers_count_tiebreakers() {
        // Through December 25, 2026, once the Bears beat the Packers.
        let csv = include_str!("../../core/fixtures/season-2026-week-15.csv").replace(
            "2026_16_GB_CHI,2026,REG,16,2026-12-25,GB,,CHI,,Home,,",
            "2026_16_GB_CHI,2026,REG,16,2026-12-25,GB,19,CHI,21,Home,2,",
        );
        let schedule = match Schedule::parse(&csv) {
            Ok(schedule) => schedule,
            Err(error) => panic!("the week 15 fixture should parse: {error}"),
        };
        let html = schedule
            .season(2026)
            .and_then(|season| page(&season, "2026-12-26T00:31:07Z").ok())
            .unwrap_or_default();
        assert!(html.contains("<td>12-3</td><td>Clinched playoff spot</td>"));
        for line in [
            "<strong>Magic number</strong> · Bears: 3 vs. Lions and 2 vs. Vikings, or 2 Bears wins.",
            "<strong>No. 1 seed magic number</strong> · 49ers: ",
            "<strong>Playoff magic numbers</strong> · ",
        ] {
            assert!(html.contains(line), "{line} missing");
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
        assert!(html.contains(
            "We couldn't read this season's results at the last build (Sun, Dec 13 · 7:31 PM ET)"
        ));
        assert!(html.contains("<a href=\"/\">"));
    }

    #[test]
    fn links_nothing_off_the_site_and_needs_no_script() {
        for html in [
            four_games_left().to_string(),
            unavailable("2026-12-14T00:31:07Z"),
        ] {
            let lower = crate::head::without_own_addresses(&html).to_lowercase();
            for banned in [
                "github", "http://", "https://", "<script>", "style=", "<img",
            ] {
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
            results: Some(dir.join("results.json").to_string_lossy().into_owned()),
        };
        assert!(run(&args).is_ok());
        let written = std::fs::read_to_string(&out).unwrap_or_default();
        assert!(written.contains("We couldn't read this season's results"));
        assert!(!dir.join("results.json").exists(), "no games, no results");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn arguments_parse() {
        let parsed = parse_args(
            ["--out", "s.html", "--games", "g.csv", "--results", "r.json"].map(String::from),
        );
        assert_eq!(
            parsed.ok(),
            Some(Args {
                out: "s.html".to_string(),
                games: "g.csv".to_string(),
                results: Some("r.json".to_string()),
            })
        );
        assert!(parse_args(["--verbose".to_string()]).is_err());
        assert!(parse_args(["--out".to_string()]).is_err());
    }
}
