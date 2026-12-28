//! `bear_down injuries`: the `/injuries` page and `injuries.json`, each team's
//! injury report for this week's games (decision 0018,
//! `docs/requirements.md` BEAR-020).
//!
//! The source is the open-data seat: nflverse's `injuries` release
//! (CC-BY-4.0), which republishes the league's weekly injury reports and
//! updates daily in season. The build reads it once into `injuries.json`,
//! a small file of our own (`docs/injuries-json.md`) that keeps only what a
//! fan reads (rule 4: no player ids or headshot links), and the page is
//! written from that file. A missing or late file never fails the build
//! (rule 2): the page says so and the guide ships. The page names its
//! source and how old it is, and says when nflverse is behind (rule 1). It
//! is static HTML that reads with script off, so it adds nothing to the guide's first
//! paint (rule 3).
//!
//! A deploy writes the page, and every morning in season the live Worker
//! asks the odds Container for a newer one (`compute/injuries.rs`), which
//! the page picks up without a deploy (`docs/injuries-json.md`, "Every
//! morning").
//!
//! Every regular-season week has a page beside it (`/injuries/2026-15`,
//! BEAR-025, `static_weeks.rs`) with that week's own reports only: a played
//! week's last ones, and none until the first is out for one still to come.
//!
//! `bear_down injuries [--out <path>] [--json <path>] [--games <path or URL>]
//! [--injuries <path or URL>]`, run by the release task after
//! `bear_down page --site`, which writes the stylesheet it links.

use std::collections::BTreeMap;
use std::path::Path;
use std::time::SystemTime;

use anyhow::{Context, bail};
use bear_down_core::kickoff;
use bear_down_core::watch::{Weekday, add_days, weekday};
use bear_down_core::{Date, Game, Schedule, Season};
use serde::Serialize;

use crate::download;
use crate::static_weeks::{self, Span, Weeks};

/// Where the page is served.
pub const PATH: &str = "/injuries";

/// The file's format, for readers to check.
pub const FORMAT: &str = "bear-down-injuries/1";

/// nflverse's injury reports for `season`.
fn injuries_url(season: u16) -> String {
    format!(
        "https://github.com/nflverse/nflverse-data/releases/download/injuries/injuries_{season}.csv"
    )
}

/// nflverse updates the file every day in season; past this many hours the
/// page and the file say it is behind. Three days leaves room for a quiet
/// Monday and Tuesday after a Sunday update.
pub const BEHIND_AFTER_HOURS: i64 = 72;

/// The `injuries` subcommand's options.
#[derive(Debug, PartialEq)]
pub struct Args {
    /// Where to write the page.
    out: String,
    /// Where to write `injuries.json`.
    json: String,
    /// A local path or an http(s) URL for `games.csv`.
    games: String,
    /// A local path or an http(s) URL for nflverse's injuries file; the
    /// season's release file when `None`.
    injuries: Option<String>,
}

pub fn parse_args(args: impl IntoIterator<Item = String>) -> anyhow::Result<Args> {
    let mut parsed = Args {
        out: "injuries.html".to_string(),
        json: "injuries.json".to_string(),
        games: crate::GAMES_URL.to_string(),
        injuries: None,
    };
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        let mut value = || args.next().with_context(|| format!("{arg} needs a value"));
        match arg.as_str() {
            "--out" => parsed.out = value()?,
            "--json" => parsed.json = value()?,
            "--games" => parsed.games = value()?,
            "--injuries" => parsed.injuries = Some(value()?),
            other => bail!(
                "unknown argument {other:?}\nusage: bear_down injuries [--out <path>] [--json <path>] [--games <path or URL>] [--injuries <path or URL>]"
            ),
        }
    }
    Ok(parsed)
}

/// The whole file, and everything the page shows.
#[derive(Debug, Serialize, PartialEq)]
pub struct Report {
    pub format: &'static str,
    pub season: u16,
    /// The week whose games the page lists, or `None` once the season is
    /// over.
    pub week: Option<u8>,
    /// The week of the reports shown: `week`, or the last week reported
    /// before its first report is out.
    pub report_week: Option<u8>,
    /// When nflverse last updated its file (RFC 3339 UTC), if known.
    pub updated_at: Option<String>,
    /// When the build wrote this (RFC 3339 UTC).
    pub built_at: String,
    /// Whether nflverse's file is older than `BEHIND_AFTER_HOURS` in season.
    pub behind: bool,
    pub source: &'static str,
    pub license: &'static str,
    /// This week's games in kickoff order, as nflverse ids.
    pub games: Vec<ReportGame>,
    /// Teams with no game this week.
    pub byes: Vec<String>,
    /// The playing teams whose final report is in `teams`: only then does a
    /// player with no status count as expected to play.
    pub final_reports: Vec<String>,
    /// Each team's players on the report, keyed by nflverse abbreviation.
    pub teams: BTreeMap<String, Vec<Player>>,
}

/// One game of the week.
#[derive(Debug, Serialize, PartialEq)]
pub struct ReportGame {
    pub id: String,
    pub away: String,
    pub home: String,
    /// `YYYY-MM-DD`.
    pub gameday: String,
    /// `HH:MM` US Eastern, if nflverse lists one.
    pub gametime: Option<String>,
    #[serde(skip)]
    pub kickoff: (bear_down_core::Date, Option<bear_down_core::Kickoff>),
}

/// One player on a team's report.
#[derive(Debug, Serialize, PartialEq, Clone)]
pub struct Player {
    pub name: String,
    pub position: String,
    /// "Knee", "Knee, ankle", or "Rest (not an injury)".
    pub injury: String,
    /// The last practice of the week, in plain words.
    pub practice: Option<String>,
    /// "Out", "Doubtful" or "Questionable" once the final report is out;
    /// `None` until then, or when the player is expected to play
    /// (`Report::final_reports` tells which).
    pub status: Option<String>,
}

impl Args {
    /// What the odds Container reads (`compute/injuries.rs`), which writes
    /// no files: `games.csv`, and the season's release file when `injuries`
    /// is `None`.
    pub fn reading(games: &str, injuries: Option<&str>) -> Self {
        Args {
            out: String::new(),
            json: String::new(),
            games: games.to_string(),
            injuries: injuries.map(str::to_string),
        }
    }
}

/// The files the reports are made from.
pub struct Files {
    schedule: Schedule,
    csv: String,
    /// When nflverse last changed its injuries file, if known.
    updated_at: Option<String>,
}

impl Files {
    /// The files `args` names, read now.
    pub fn read(args: &Args) -> anyhow::Result<Self> {
        let read = || {
            let schedule = crate::schedule::parse(&crate::read_games(&args.games)?)?;
            let year = schedule
                .latest_season()
                .context("games.csv has no games")?
                .year;
            let source = args.injuries.clone().unwrap_or_else(|| injuries_url(year));
            let (csv, updated_at) = read_injuries(&source)?;
            anyhow::Ok(Self {
                schedule,
                csv,
                updated_at,
            })
        };
        read().context("couldn't read this week's injury reports")
    }

    fn season(&self) -> anyhow::Result<Season<'_>> {
        self.schedule
            .latest_season()
            .context("games.csv has no games")
    }

    /// This week's report, with the season's weeks for the page's bar.
    pub fn latest(&self, built_at: &str) -> anyhow::Result<(Report, Weeks)> {
        let season = self.season()?;
        let report = report(&season, &self.csv, self.updated_at.clone(), built_at)?;
        Ok((report, Weeks::of(&season)))
    }
}

/// Writes the page and the file. When the games or injuries can't be read,
/// it writes a page that says so and still succeeds (rule 2).
pub fn run(args: &Args) -> anyhow::Result<()> {
    let built_at = crate::rfc3339(SystemTime::now());
    let files = Files::read(args);
    let report = match &files {
        Ok(files) => files.latest(&built_at),
        Err(error) => Err(anyhow::anyhow!("{error:#}")),
    };
    let html = match &report {
        Ok((report, weeks)) => crate::injuries_page::page(report, weeks),
        Err(error) => {
            eprintln!("bear_down: injuries not built, writing the fallback page: {error:#}");
            crate::injuries_page::unavailable(&built_at)
        }
    };
    std::fs::write(&args.out, html).with_context(|| format!("couldn't write {}", args.out))?;
    if let (Ok(files), Ok((report, weeks))) = (&files, &report) {
        write_weeks(
            &Path::new(&args.out).with_extension(""),
            files,
            report,
            weeks,
        )?;
        let json = serde_json::to_string(report)?;
        std::fs::write(&args.json, json)
            .with_context(|| format!("couldn't write {}", args.json))?;
    } else {
        // An old file would say it is fresh; a missing one fails the eval.
        let _ = std::fs::remove_file(&args.json);
    }
    eprintln!("bear_down: wrote the injuries page to {}", args.out);
    Ok(())
}

/// Writes the page of every regular-season week into `dir`, as
/// `2026-15.html`: `latest` for the week being played, and that week's own
/// reports for any other.
fn write_weeks(dir: &Path, files: &Files, latest: &Report, weeks: &Weeks) -> anyhow::Result<()> {
    let season = files.season()?;
    let rows = parse(&files.csv, season.year)?;
    for (week, span) in weeks.pages() {
        let reported = rows.iter().any(|row| row.week == week).then_some(week);
        let mut own = report_of(
            &season,
            &rows,
            (Some(week), reported),
            files.updated_at.clone(),
            &latest.built_at,
        );
        if span == Span::Past {
            // Every report is in once the games are over.
            own.final_reports = (own.games.iter())
                .flat_map(|game| [game.away.clone(), game.home.clone()])
                .collect();
        }
        let html = crate::injuries_page::week_page(latest, &own, weeks, week, span);
        static_weeks::write(&dir.join(format!("{}.html", weeks.value(week))), &html)?;
    }
    Ok(())
}

/// The file's text and when nflverse last changed it (from the response's
/// `Last-Modified`, or the local file's modified time).
fn read_injuries(source: &str) -> anyhow::Result<(String, Option<String>)> {
    if download::is_url(source) {
        let answer = download::get(source)?;
        let updated = answer.last_modified.as_deref().and_then(http_date);
        Ok((answer.text, updated))
    } else {
        let text =
            std::fs::read_to_string(source).with_context(|| format!("couldn't read {source}"))?;
        let updated = std::fs::metadata(source)
            .and_then(|meta| meta.modified())
            .ok()
            .map(crate::rfc3339);
        Ok((text, updated))
    }
}

/// "Sun, 13 Dec 2026 17:01:13 GMT" as "2026-12-13T17:01:13Z".
pub fn http_date(text: &str) -> Option<String> {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let mut parts = text.split_whitespace().skip(1);
    let day: u32 = parts.next()?.parse().ok()?;
    let month_name = parts.next()?;
    let month = MONTHS.iter().position(|m| *m == month_name)? + 1;
    let year: u32 = parts.next()?.parse().ok()?;
    let time = parts.next()?;
    (time.len() == 8 && parts.next() == Some("GMT"))
        .then(|| format!("{year:04}-{month:02}-{day:02}T{time}Z"))
}

/// Seconds since 1970 for an RFC 3339 UTC time to the second.
fn epoch_seconds(rfc3339: &str) -> Option<i64> {
    let year = rfc3339.get(..4)?.parse().ok()?;
    let month = rfc3339.get(5..7)?.parse().ok()?;
    let day = rfc3339.get(8..10)?.parse().ok()?;
    let hour: i64 = rfc3339.get(11..13)?.parse().ok()?;
    let minute: i64 = rfc3339.get(14..16)?.parse().ok()?;
    let second: i64 = rfc3339.get(17..19)?.parse().ok()?;
    let days = bear_down_core::kickoff::days_from_civil(year, month, day);
    Some(days * 86_400 + hour * 3600 + minute * 60 + second)
}

/// The report for `season`'s current week from nflverse's `csv`.
pub fn report(
    season: &Season<'_>,
    csv: &str,
    updated_at: Option<String>,
    built_at: &str,
) -> anyhow::Result<Report> {
    let rows = parse(csv, season.year)?;
    // The current week: the week of the next game still to be played.
    let week = season
        .games()
        .iter()
        .filter(|game| !game.is_played())
        .min_by_key(|game| (game.gameday, game.gametime))
        .map(|game| game.week);
    let report_week = week.and_then(|week| {
        rows.iter()
            .map(|row| row.week)
            .filter(|&reported| reported <= week)
            .max()
    });
    Ok(report_of(
        season,
        &rows,
        (week, report_week),
        updated_at,
        built_at,
    ))
}

/// The report for the games of `week`, from the `rows` of `report_week`.
fn report_of(
    season: &Season<'_>,
    rows: &[Row],
    (week, report_week): (Option<u8>, Option<u8>),
    updated_at: Option<String>,
    built_at: &str,
) -> Report {
    let mut games: Vec<&Game> = season
        .games()
        .iter()
        .filter(|game| Some(game.week) == week)
        .collect();
    games.sort_by_key(|game| (game.gameday, game.gametime, game.id.clone()));
    let playing: Vec<&str> = games
        .iter()
        .flat_map(|game| [game.away_team.as_str(), game.home_team.as_str()])
        .collect();
    // Byes only in the regular season: in the playoffs most teams are out.
    let regular = games
        .iter()
        .all(|game| game.game_type == bear_down_core::GameType::Regular);
    let byes = if week.is_some() && regular {
        bear_down_core::Team::all()
            .map(|team| team.to_string())
            .filter(|team| !playing.contains(&team.as_str()))
            .collect()
    } else {
        Vec::new()
    };
    let mut teams: BTreeMap<String, Vec<Player>> = BTreeMap::new();
    for row in rows
        .iter()
        .filter(|row| Some(row.week) == report_week && playing.contains(&row.team.as_str()))
    {
        teams
            .entry(row.team.clone())
            .or_default()
            .push(row.player.clone());
    }
    for players in teams.values_mut() {
        players.sort_by_key(|player| (status_rank(player.status.as_deref()), player.name.clone()));
    }
    let final_reports = games
        .iter()
        .flat_map(|game| [(&game.away_team, game), (&game.home_team, game)])
        .filter(|(team, game)| {
            // Last week's reports are all final.
            report_week != week
                || teams
                    .get(*team)
                    .is_some_and(|players| players.iter().any(|player| player.status.is_some()))
                || final_report_read(game.gameday, updated_at.as_deref())
        })
        .map(|(team, _)| team.clone())
        .collect();
    let behind = week.is_some()
        && match updated_at.as_deref().and_then(epoch_seconds) {
            Some(updated) => {
                epoch_seconds(built_at).unwrap_or(updated) - updated > BEHIND_AFTER_HOURS * 3600
            }
            None => false,
        };
    Report {
        format: FORMAT,
        season: season.year,
        week,
        report_week,
        updated_at,
        built_at: built_at.to_string(),
        behind,
        source: "nflverse injuries",
        license: "CC-BY-4.0",
        games: games
            .into_iter()
            .map(|game| ReportGame {
                id: game.id.clone(),
                away: game.away_team.clone(),
                home: game.home_team.clone(),
                gameday: game.gameday.to_string(),
                gametime: game
                    .gametime
                    .map(|time| format!("{:02}:{:02}", time.hour, time.minute)),
                kickoff: (game.gameday, game.gametime),
            })
            .collect(),
        byes,
        final_reports,
        teams,
    }
}

/// The day the league wants both teams' final reports for a game on
/// `gameday`: two days before a Saturday, Sunday or Monday game, and the day
/// before any other.
pub fn final_report_day(gameday: Date) -> Date {
    let days = match weekday(gameday) {
        Weekday::Saturday | Weekday::Sunday | Weekday::Monday => 2,
        _ => 1,
    };
    add_days(gameday, -days)
}

/// Whether nflverse's file, last changed at `updated_at`, is late enough to
/// hold the final reports for a game on `gameday`. nflverse doesn't mark
/// them, and about one in fifty gives nobody a status, so this goes by
/// [`final_report_day`]. It counts them from the end of that day, US
/// Eastern, so a file read too early never says "expected to play".
fn final_report_read(gameday: Date, updated_at: Option<&str>) -> bool {
    let day_after = add_days(final_report_day(gameday), 1);
    let counts_from = kickoff::kickoff_ms(&day_after.to_string(), Some("00:00"));
    match (updated_at.and_then(kickoff::rfc3339_ms), counts_from) {
        (Some(updated), Some(from)) => updated >= from,
        _ => false,
    }
}

/// Out first, then Doubtful, Questionable and players with no game status.
fn status_rank(status: Option<&str>) -> u8 {
    match status {
        Some("Out") => 0,
        Some("Doubtful") => 1,
        Some("Questionable") => 2,
        Some(_) => 3,
        None => 4,
    }
}

/// One row of nflverse's file, with only the fields a fan reads.
struct Row {
    team: String,
    week: u8,
    player: Player,
}

/// The rows for `season`, keeping only what a fan reads (rule 4).
fn parse(csv: &str, season: u16) -> anyhow::Result<Vec<Row>> {
    let mut reader = csv::Reader::from_reader(csv.as_bytes());
    let headers = reader.headers()?.clone();
    let column = |name: &str| {
        headers
            .iter()
            .position(|header| header == name)
            .with_context(|| format!("the injuries file has no {name} column"))
    };
    let [
        season_at,
        team_at,
        week_at,
        position_at,
        name_at,
        report_injury,
        report_injury_2,
        status_at,
        practice_injury,
        practice_injury_2,
        practice_at,
    ] = [
        "season",
        "team",
        "week",
        "position",
        "full_name",
        "report_primary_injury",
        "report_secondary_injury",
        "report_status",
        "practice_primary_injury",
        "practice_secondary_injury",
        "practice_status",
    ]
    .map(column);
    let (season_at, team_at, week_at, position_at, name_at, status_at, practice_at) = (
        season_at?,
        team_at?,
        week_at?,
        position_at?,
        name_at?,
        status_at?,
        practice_at?,
    );
    let (report_injury, report_injury_2, practice_injury, practice_injury_2) = (
        report_injury?,
        report_injury_2?,
        practice_injury?,
        practice_injury_2?,
    );
    let mut rows = Vec::new();
    for record in reader.records() {
        let record = record?;
        let field = |at: usize| record.get(at).unwrap_or_default().trim();
        if field(season_at).parse::<u16>().ok() != Some(season) {
            continue;
        }
        let Ok(week) = field(week_at).parse::<u8>() else {
            continue;
        };
        let injury = if field(report_injury).is_empty() {
            injury_words(field(practice_injury), field(practice_injury_2))
        } else {
            injury_words(field(report_injury), field(report_injury_2))
        };
        rows.push(Row {
            team: field(team_at).to_string(),
            week,
            player: Player {
                name: field(name_at).to_string(),
                position: field(position_at).to_string(),
                injury,
                practice: practice_words(field(practice_at)),
                status: Some(field(status_at))
                    .filter(|status| !status.is_empty())
                    .map(str::to_string),
            },
        });
    }
    Ok(rows)
}

/// "Knee" and "Ankle" as "Knee, ankle"; a rest day as "Rest (not an injury)".
fn injury_words(primary: &str, secondary: &str) -> String {
    let words = |text: &str| {
        if text.to_lowercase().starts_with("not injury related") {
            "Rest (not an injury)".to_string()
        } else {
            text.to_string()
        }
    };
    match (primary.is_empty(), secondary.is_empty()) {
        (true, true) => "Not given".to_string(),
        (false, true) => words(primary),
        (true, false) => words(secondary),
        (false, false) => format!("{}, {}", words(primary), secondary.to_lowercase()),
    }
}

/// nflverse's practice status in plain words.
fn practice_words(status: &str) -> Option<String> {
    let lower = status.to_lowercase();
    let words = if lower.starts_with("did not") {
        "Did not practice"
    } else if lower.starts_with("limited") {
        "Limited"
    } else if lower.starts_with("full") {
        "Full"
    } else if lower.is_empty() {
        return None;
    } else {
        status
    };
    Some(words.to_string())
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use bear_down_core::GameType;
    use bear_down_core::Schedule;

    /// Every 2002 to 2025 game; see `core/fixtures/README.md`.
    const SEASONS: &str = include_str!("../../core/fixtures/seasons.csv");

    /// A few rows in nflverse's format; see `fixtures/injuries.csv`.
    pub const INJURIES: &str = include_str!("../fixtures/injuries.csv");

    /// 2024's regular season with weeks from `week` on unplayed.
    pub fn schedule(week: u8) -> Schedule {
        let full = match Schedule::parse(SEASONS) {
            Ok(schedule) => schedule,
            Err(error) => panic!("seasons fixture should parse: {error}"),
        };
        let games: Vec<Game> = full
            .games()
            .iter()
            .filter(|game| game.season == 2024 && game.game_type == GameType::Regular)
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

    pub fn report_at(week: u8, updated_at: Option<&str>, built_at: &str) -> Report {
        let schedule = schedule(week);
        let Some(season) = schedule.season(2024) else {
            panic!("schedule should have 2024");
        };
        match report(&season, INJURIES, updated_at.map(str::to_string), built_at) {
            Ok(report) => report,
            Err(error) => panic!("report: {error}"),
        }
    }

    /// The weeks of [`schedule`].
    pub fn weeks_at(week: u8) -> Weeks {
        let schedule = schedule(week);
        let season = schedule.season(2024);
        Weeks::of(&season.unwrap_or_else(|| panic!("2024 is there")))
    }

    /// Every page `bear_down injuries` writes for a week, by its name, in
    /// the week before week 16.
    fn week_pages() -> BTreeMap<u8, String> {
        let files = Files {
            schedule: schedule(16),
            csv: INJURIES.to_string(),
            updated_at: Some("2024-12-17T07:00:00Z".to_string()),
        };
        let dir = std::env::temp_dir().join(format!("bear_down_injuries_{}", std::process::id()));
        let written = || {
            let (latest, weeks) = files.latest("2024-12-17T09:00:00Z")?;
            write_weeks(&dir, &files, &latest, &weeks)?;
            let pages = (weeks.pages())
                .map(|(week, _)| {
                    let path = dir.join(format!("{}.html", weeks.value(week)));
                    Ok((week, std::fs::read_to_string(path)?))
                })
                .collect::<anyhow::Result<_>>()?;
            std::fs::remove_dir_all(&dir)?;
            anyhow::Ok(pages)
        };
        written().unwrap_or_else(|error| panic!("the pages should be written: {error:#}"))
    }

    #[test]
    fn a_weeks_page_shows_only_that_weeks_reports() {
        let pages = week_pages();
        assert_eq!(pages.len(), 18);
        // A played week: its last reports, which no longer change.
        let past = &pages[&15];
        assert!(past.contains("<h1>Week 15 NFL injury reports</h1>"));
        assert!(past.contains("The last reports before the week 15 games."));
        assert!(past.contains("<th scope=\"row\">Jaylon Johnson (CB)</th><td>Out</td>"));
        assert!(!past.contains("Not known yet"));
        assert!(!past.contains("built "), "{past}");
        assert!(!past.contains("/newer.js"));
        assert!(past.contains("selected>Week 15</option>"));
        // One nflverse has nothing for.
        let none = &pages[&3];
        assert!(none.contains("<p>nflverse has no injury reports for week 3.</p>"));
        assert!(!none.contains("Jaylon Johnson"));
        // One still to come never shows this week's as its own.
        let ahead = &pages[&17];
        assert!(ahead.contains("<h1>Week 17 NFL injury reports</h1>"));
        assert!(ahead.contains("These reports aren't out yet."));
        assert!(ahead.contains("<a href=\"/injuries\">See the latest injury reports</a>"));
        assert!(!ahead.contains("<table>"));
        // The week being played is the page itself.
        assert!(pages[&16].contains("Week 16's first reports come out midweek"));
        assert!(pages[&16].contains("/newer.js"));
    }

    #[test]
    fn keeps_this_weeks_report_for_teams_playing() {
        let report = report_at(15, Some("2024-12-14T07:00:00Z"), "2024-12-14T09:00:00Z");
        assert_eq!(report.week, Some(15));
        assert_eq!(report.report_week, Some(15));
        // 2024 week 15: 16 games, so no byes.
        assert_eq!(report.games.len(), 16);
        assert!(report.byes.is_empty());
        let chi = &report.teams["CHI"];
        // Out before Questionable before no status; ids and headshots gone.
        let names: Vec<&str> = chi.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, ["Jaylon Johnson", "D'Andre Swift", "Kyler Gordon"]);
        assert_eq!(chi[0].status.as_deref(), Some("Out"));
        assert_eq!(chi[0].practice.as_deref(), Some("Did not practice"));
        assert_eq!(chi[1].injury, "Knee, ankle");
        assert_eq!(chi[2].injury, "Rest (not an injury)");
        assert_eq!(chi[2].status, None);
        // Week 14's rows and other seasons' rows don't ride along.
        assert!(
            !report
                .teams
                .values()
                .flatten()
                .any(|p| p.name == "Old Report")
        );
        assert!(!report.behind);
    }

    #[test]
    fn before_the_first_report_shows_last_weeks() {
        // Week 16 has no rows in the fixture yet.
        let report = report_at(16, Some("2024-12-17T07:00:00Z"), "2024-12-17T09:00:00Z");
        assert_eq!(report.week, Some(16));
        assert_eq!(report.report_week, Some(15));
    }

    #[test]
    fn knows_whose_final_report_is_in() {
        // Thursday morning: only teams with a status have reported.
        let thursday = report_at(15, Some("2024-12-12T07:00:00Z"), "2024-12-12T09:00:00Z");
        for team in ["CHI", "MIN", "DET"] {
            assert!(thursday.final_reports.contains(&team.to_string()), "{team}");
        }
        assert!(!thursday.final_reports.contains(&"GB".to_string()));
        // Saturday morning: Sunday's teams have, with a status or without.
        let saturday = report_at(15, Some("2024-12-14T07:00:00Z"), "2024-12-14T09:00:00Z");
        assert!(saturday.final_reports.contains(&"GB".to_string()));
        // Last week's reports, shown before this week's first, are final.
        let next = report_at(16, Some("2024-12-17T07:00:00Z"), "2024-12-17T09:00:00Z");
        assert_eq!(next.final_reports.len(), 32);
    }

    #[test]
    fn knows_the_day_a_final_report_is_due() {
        for (game, due) in [
            // Thursday's on Wednesday, Friday's on Thursday.
            ("2026-12-24", "2026-12-23"),
            ("2026-12-25", "2026-12-24"),
            // Saturday's on Thursday, Sunday's on Friday, Monday's on Saturday.
            ("2026-12-26", "2026-12-24"),
            ("2026-12-27", "2026-12-25"),
            ("2026-12-28", "2026-12-26"),
            // Into the year before.
            ("2027-01-02", "2026-12-31"),
        ] {
            let day = game.parse().map(|day| final_report_day(day).to_string());
            assert_eq!(day.as_deref(), Ok(due), "{game}");
        }
    }

    #[test]
    fn final_reports_come_two_days_before_a_weekend_or_monday_game() {
        let read = |day: &str, updated: &str| {
            let Ok(day) = day.parse() else {
                panic!("{day} should be a date");
            };
            final_report_read(day, Some(updated))
        };
        // The game, then the first moment its final report counts as read:
        // midnight Eastern after the day it is due.
        for (day, before, after) in [
            // Thursday's on Wednesday, Friday's on Thursday.
            ("2026-12-24", "2026-12-24T04:59:59Z", "2026-12-24T05:00:00Z"),
            ("2026-12-25", "2026-12-25T04:59:59Z", "2026-12-25T05:00:00Z"),
            // Saturday's on Thursday, Sunday's on Friday, Monday's on Saturday.
            ("2026-12-26", "2026-12-25T04:59:59Z", "2026-12-25T05:00:00Z"),
            ("2026-12-27", "2026-12-26T04:59:59Z", "2026-12-26T05:00:00Z"),
            ("2026-12-28", "2026-12-27T04:59:59Z", "2026-12-27T05:00:00Z"),
        ] {
            assert!(!read(day, before), "{day} at {before}");
            assert!(read(day, after), "{day} at {after}");
        }
        // Not knowing how old the file is, it doesn't guess.
        let Ok(sunday) = "2026-12-27".parse() else {
            panic!("a date");
        };
        assert!(!final_report_read(sunday, None));
    }

    #[test]
    fn says_it_is_behind_past_three_days_in_season() {
        assert!(!report_at(15, Some("2024-12-11T10:00:00Z"), "2024-12-14T09:00:00Z").behind);
        assert!(report_at(15, Some("2024-12-11T08:00:00Z"), "2024-12-14T09:00:00Z").behind);
        assert!(!report_at(15, None, "2024-12-14T09:00:00Z").behind);
        // Once the season is over nothing is expected.
        let over = report_at(19, Some("2024-01-01T00:00:00Z"), "2024-12-14T09:00:00Z");
        assert_eq!(over.week, None);
        assert!(!over.behind);
        assert!(over.games.is_empty());
    }

    #[test]
    fn the_file_keeps_only_what_a_fan_reads() {
        let report = report_at(15, Some("2024-12-14T07:00:00Z"), "2024-12-14T09:00:00Z");
        let json = serde_json::to_string(&report).unwrap_or_default();
        assert!(json.starts_with("{\"format\":\"bear-down-injuries/1\""));
        assert!(json.contains("\"behind\":false"));
        for banned in ["gsis", "00-00", "headshot", "http"] {
            assert!(!json.contains(banned), "{banned:?} in injuries.json");
        }
    }

    #[test]
    fn reads_http_dates() {
        assert_eq!(
            http_date("Sun, 13 Dec 2026 17:01:13 GMT").as_deref(),
            Some("2026-12-13T17:01:13Z")
        );
        assert_eq!(http_date("yesterday"), None);
        assert_eq!(
            epoch_seconds("1970-01-02T00:00:01Z"),
            Some(86_401),
            "one day and a second"
        );
    }

    #[test]
    fn a_missing_file_still_writes_a_page_and_no_json() {
        let dir = std::env::temp_dir().join(format!("bear-down-injuries-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let out = dir.join("injuries.html");
        let json = dir.join("injuries.json");
        let _ = std::fs::write(&json, "{}");
        let args = Args {
            out: out.to_string_lossy().into_owned(),
            json: json.to_string_lossy().into_owned(),
            games: dir.join("no-such-games.csv").to_string_lossy().into_owned(),
            injuries: None,
        };
        assert!(run(&args).is_ok());
        let written = std::fs::read_to_string(&out).unwrap_or_default();
        assert!(written.contains("couldn't read"), "{written}");
        assert!(!json.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn arguments_parse() {
        let parsed = parse_args(
            [
                "--out",
                "i.html",
                "--json",
                "i.json",
                "--games",
                "g.csv",
                "--injuries",
                "x.csv",
            ]
            .map(String::from),
        );
        assert_eq!(
            parsed.ok(),
            Some(Args {
                out: "i.html".to_string(),
                json: "i.json".to_string(),
                games: "g.csv".to_string(),
                injuries: Some("x.csv".to_string()),
            })
        );
        assert!(parse_args(["--verbose".to_string()]).is_err());
    }
}
