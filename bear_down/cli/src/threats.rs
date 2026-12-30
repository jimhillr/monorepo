//! `bear_down threats`: a row for each rival of a team, the biggest first:
//! what the rival's wins from here on cost the team, in points of title
//! chance (`bear_down_clinch::swing::rows`,
//! [the plan](../../docs/plans/2026-12-biggest-threats.md)).
//!
//! `--team` prints one team's rows, for checking them: on what the numbers
//! rest first, then the numbers. `--site <dir>` writes
//! `<dir>/threats/<team>.json` for all 32 teams
//! (`bear_down_core::threats::File`, BEAR-030), which the Threats place
//! reads: the deploy runs it before `bear_down page`, which prerenders the
//! Bears' list from their file. The rows take too long for 32 teams early
//! in a season, so the files hold them only with [`MOST_WEEKS_LEFT`] weeks
//! left or fewer and say when the list opens before that
//! (`issues/threats-3-rows-for-every-team-in-ten-minutes.md`). A games file
//! that can't be read still writes every file, and the build goes on.
//!
//! Usage: `bear_down threats (--team <team> | --site <dir>) [--games <path
//! or URL>] [--week <n>]`. Without `--week`, the week being played.

use std::path::Path;
use std::time::{Instant, SystemTime};

use anyhow::{Context as _, bail};
use bear_down_clinch::curve::{YEARLY, Yearly};
use bear_down_clinch::swing::{Kind, LINES, Row, Rows, rows};
use bear_down_core::threats::{self as file, File, List, State};
use bear_down_core::{Schedule, Season, Team};

const USAGE: &str =
    "usage: bear_down threats (--team <team> | --site <dir>) [--games <path or URL>] [--week <n>]";

/// The files hold the rows once this many weeks of the regular season are
/// left, the one being played counted: week 13 of 18. Measured on four
/// cores for all 32 teams (2026): 3 minutes 9 seconds before week 13, 1
/// minute 37 before week 15 and 35 seconds before week 17. One team alone
/// takes 19 seconds before week 10 and 19 minutes before week 1.
pub const MOST_WEEKS_LEFT: u8 = 6;

/// The `threats` command's options.
#[derive(Debug, PartialEq)]
pub struct Args {
    /// The team whose rows to print.
    team: Option<Team>,
    /// Where to write every team's file.
    site: Option<String>,
    games: String,
    week: Option<u8>,
}

pub fn parse_args(args: impl IntoIterator<Item = String>) -> anyhow::Result<Args> {
    let (mut team, mut site) = (None, None);
    let mut games = crate::GAMES_URL.to_string();
    let mut week = None;
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        let mut value = || args.next().with_context(|| format!("{arg} needs a value"));
        match arg.as_str() {
            "--games" => games = value()?,
            "--site" => site = Some(value()?),
            "--team" => {
                let text = value()?;
                let found = Team::from_abbr(&text.to_uppercase());
                team = Some(found.with_context(|| format!("--team {text:?} is not a team"))?);
            }
            "--week" => {
                let text = value()?;
                let number = text.parse();
                week =
                    Some(number.with_context(|| format!("--week {text:?} is not a week number"))?);
            }
            other => bail!("unknown argument {other:?}\n{USAGE}"),
        }
    }
    if team.is_some() == site.is_some() {
        bail!("one of --team and --site is needed\n{USAGE}");
    }
    Ok(Args {
        team,
        site,
        games,
        week,
    })
}

/// The schedule the rows are worked out from, as it stood before
/// `args.week` if one is named.
fn schedule(args: &Args, year: u16) -> anyhow::Result<Schedule> {
    let csv = crate::read_games(&args.games)?;
    let schedule = crate::schedule::parse(&csv)?;
    match args.week {
        Some(week) => Ok(schedule.as_of(year, week)?),
        None => Ok(schedule),
    }
}

pub fn run(args: &Args) -> anyhow::Result<()> {
    let yearly = Yearly::parse(YEARLY).context("the yearly win chances")?;
    let year = yearly.seasons.to + 1;
    let Some(team) = args.team else {
        let site = args.site.as_deref().unwrap_or(".");
        // A games file that can't be read still writes every file.
        let schedule = schedule(args, year)
            .map_err(|error| eprintln!("bear_down: threats without the schedule: {error:#}"))
            .ok();
        return write(Path::new(site), schedule.as_ref(), &yearly);
    };
    let schedule = schedule(args, year)?;
    let season = schedule
        .season(year)
        .with_context(|| format!("no {year} season"))?;
    let last = schedule.season(year - 1);
    let found = rows(&season, last.as_ref(), &yearly, team)?;
    print!("{}", render(&found));
    Ok(())
}

/// What every team's file says when the rows aren't worked out: the season
/// can't be read, is over, or has too many weeks left. `None` when they
/// are.
fn closed(season: Option<&Season<'_>>) -> Option<State> {
    let Some(season) = season else {
        return Some(State::Unavailable);
    };
    let left = || {
        season
            .regular_season()
            .filter(|game| !game.is_played())
            .map(|game| game.week)
    };
    let (Some(week), Some(last)) = (left().min(), left().max()) else {
        return Some(State::Over);
    };
    (last - week >= MOST_WEEKS_LEFT).then(|| State::Early {
        opens_after_week: last - MOST_WEEKS_LEFT,
    })
}

/// A team's rows as its file holds them: each rival's total by kind, in
/// title chance, and its game of the week.
fn list(found: &Rows, season: &Season<'_>) -> List {
    let ours = found.team;
    let plays = season
        .regular_season()
        .filter(|game| game.week == found.week && !game.is_played())
        .find_map(|game| {
            let (home, away) = (
                Team::from_abbr(&game.home_team)?,
                Team::from_abbr(&game.away_team)?,
            );
            if home == ours {
                Some(away)
            } else if away == ours {
                Some(home)
            } else {
                None
            }
        })
        .filter(|rival| rival.conference() == ours.conference())
        .map(|rival| rival.abbr().to_string());
    let game = |row: &Row| {
        let part = row.this_week?;
        let term = found
            .games
            .iter()
            .find(|term| term.week == found.week && term.part_of(row.rival).is_some())?;
        Some(file::Game {
            id: term.game.clone(),
            away: term.away.abbr().to_string(),
            home: term.home.abbr().to_string(),
            part: part.iter().zip(found.worths).map(|(p, w)| p * w).sum(),
        })
    };
    List {
        season: season.year,
        week: found.week,
        basis: found.basis.to_string(),
        plays,
        rows: found
            .rows
            .iter()
            .map(|row| file::Row {
                rival: row.rival.abbr().to_string(),
                one_seed: row.of(Kind::TopSeed),
                division: row.of(Kind::Division),
                wild_card: row.of(Kind::WildCard),
                game: game(row),
            })
            .collect(),
    }
}

/// Whether every number of `list` can be written.
fn finite(list: &List) -> bool {
    list.rows.iter().all(|row| {
        row.kinds().iter().all(|part| part.is_finite())
            && row.game.as_ref().is_none_or(|game| game.part.is_finite())
    })
}

/// One team's file: the state every team shares, or its rows.
fn team_file(
    team: Team,
    shared: Option<&State>,
    seasons: Option<(&Season<'_>, Option<&Season<'_>>)>,
    yearly: &Yearly,
    built_at: &str,
) -> File {
    let state = match (shared, seasons) {
        (Some(state), _) => state.clone(),
        (None, None) => State::Unavailable,
        (None, Some((season, last))) => match rows(season, last, yearly, team) {
            Ok(found) => Some(list(&found, season))
                .filter(finite)
                .map_or(State::Unavailable, State::Open),
            Err(refusal) => {
                eprintln!("bear_down: no threats for {}: {refusal}", team.abbr());
                State::Unavailable
            }
        },
    };
    File {
        schema: file::SCHEMA.to_string(),
        team: team.abbr().to_string(),
        built_at: built_at.to_string(),
        state,
    }
}

/// Writes `<site>/threats/<team>.json` for every team. It fails only when
/// it can't write.
fn write(site: &Path, schedule: Option<&Schedule>, yearly: &Yearly) -> anyhow::Result<()> {
    let started = Instant::now();
    let built_at = crate::rfc3339(SystemTime::now());
    let year = yearly.seasons.to + 1;
    let season = schedule.and_then(|schedule| schedule.season(year));
    let last = schedule.and_then(|schedule| schedule.season(year - 1));
    let shared = closed(season.as_ref());
    let dir = site.join("threats");
    std::fs::create_dir_all(&dir).with_context(|| format!("couldn't make {}", dir.display()))?;
    for team in Team::all() {
        let seasons = season.as_ref().map(|season| (season, last.as_ref()));
        let file = team_file(team, shared.as_ref(), seasons, yearly, &built_at);
        let path = dir.join(format!("{}.json", team.abbr()));
        let json = file.to_json().context("a threats file isn't JSON")?;
        std::fs::write(&path, json)
            .with_context(|| format!("couldn't write {}", path.display()))?;
    }
    eprintln!(
        "bear_down: wrote 32 threats files to {} in {} s{}",
        dir.display(),
        started.elapsed().as_secs(),
        match &shared {
            Some(State::Early { opens_after_week }) =>
                format!(", without rows: the list opens after week {opens_after_week}"),
            Some(_) => ", without rows".to_string(),
            None => String::new(),
        }
    );
    Ok(())
}

fn points(chance: f64) -> String {
    let points = 100.0 * chance;
    // Never "-0.000".
    let points = if points.abs() < 0.0005 { 0.0 } else { points };
    format!("{points:+9.3}")
}

/// The rival's game of the week, with its part of it in points of title
/// chance.
fn this_week(found: &Rows, row: &Row) -> String {
    let Some(part) = row.this_week else {
        return String::new();
    };
    let worth: f64 = part.iter().zip(found.worths).map(|(p, w)| p * w).sum();
    let game = found
        .games
        .iter()
        .find(|term| term.week == found.week && term.part_of(row.rival).is_some());
    let game = game.map_or(String::new(), |term| {
        format!("  {} at {}", term.away.abbr(), term.home.abbr())
    });
    format!("{}{game}", points(worth))
}

/// The basis, then the rows in points of title chance, then the same rows
/// line by line.
fn render(found: &Rows) -> String {
    let team = found.team.abbr();
    let cells =
        |cells: &[f64; LINES]| -> String { cells.iter().map(|&cell| points(cell)).collect() };
    let mut text = vec![
        format!("{}\n", found.basis),
        format!(
            "{team} before week {}: what each rival's wins from here on cost, in points of title chance",
            found.week
        ),
        "Rival    Total   1 seed Division Wild card This week".to_string(),
    ];
    text.extend(found.rows.iter().map(|row| {
        let kinds: String = Kind::ALL.iter().map(|&kind| points(row.of(kind))).collect();
        let total = points(row.total());
        format!(
            "{:<5}{total}{kinds}{}",
            row.rival.abbr(),
            this_week(found, row)
        )
    }));
    text.extend([
        format!(
            "\nBy line, in percentage points of {team}'s chance of ending on the good side: \
             1 over 2, 2 over 3, 3 over 4, the division, 5 over 6, 6 over 7, the playoffs"
        ),
        format!("{:<5}{}  what the line is worth", "", cells(&found.worths)),
        format!("{team:<5}{}  its chance now", cells(&found.chances)),
    ]);
    let by_line = |row: &Row| format!("{:<5}{}", row.rival.abbr(), cells(&row.lines));
    text.extend(found.rows.iter().map(by_line));
    text.join("\n") + "\n"
}

#[cfg(test)]
mod tests {
    use bear_down_clinch::swing::BASIS;

    use super::*;

    fn args(args: &[&str]) -> anyhow::Result<Args> {
        parse_args(args.iter().map(ToString::to_string))
    }

    #[test]
    fn options_are_read() -> anyhow::Result<()> {
        let parsed = args(&["--team", "chi", "--games", "games.csv", "--week", "3"])?;
        assert_eq!(parsed.team, Some(Team::BEARS));
        assert_eq!((parsed.games.as_str(), parsed.week), ("games.csv", Some(3)));
        assert_eq!(args(&["--team", "CHI"])?.week, None);
        assert!(args(&[]).is_err());
        assert!(args(&["--team", "XYZ"]).is_err());
        assert!(args(&["--team", "CHI", "--week", "one"]).is_err());
        assert!(args(&["--team", "CHI", "--odds"]).is_err());
        assert_eq!(args(&["--site", "out"])?.site.as_deref(), Some("out"));
        assert!(args(&["--site", "out", "--team", "CHI"]).is_err());
        Ok(())
    }

    const WEEK_15: &str = include_str!("../../core/fixtures/season-2026-week-15.csv");

    /// The state every team shares before `week` of 2026.
    fn shared(week: u8) -> anyhow::Result<Option<State>> {
        let schedule = Schedule::parse(WEEK_15)?.as_of(2026, week)?;
        Ok(closed(schedule.season(2026).as_ref()))
    }

    #[test]
    fn the_files_open_with_six_weeks_left_and_close_after_the_last() -> anyhow::Result<()> {
        let early = |opens_after_week| Some(State::Early { opens_after_week });
        assert_eq!(shared(1)?, early(12));
        assert_eq!(shared(12)?, early(12));
        assert_eq!(shared(13)?, None);
        assert_eq!(shared(15)?, None);
        assert_eq!(closed(None), Some(State::Unavailable));
        // Every game played: no rival has one left.
        let played = WEEK_15
            .lines()
            .filter(|line| !line.contains(",,"))
            .collect::<Vec<_>>()
            .join("\n");
        let schedule = Schedule::parse(&played)?;
        assert_eq!(closed(schedule.season(2026).as_ref()), Some(State::Over));
        Ok(())
    }

    #[test]
    fn a_missing_games_file_still_writes_every_teams_file() -> anyhow::Result<()> {
        let dir = std::env::temp_dir().join(format!("bear_down_threats_{}", std::process::id()));
        let yearly = Yearly::parse(YEARLY)?;
        write(&dir, None, &yearly)?;
        for team in Team::all() {
            let path = dir.join(file::file_path(team.abbr()).trim_start_matches('/'));
            let read = File::parse(&std::fs::read_to_string(path)?).map_err(anyhow::Error::msg)?;
            assert_eq!(read.team, team.abbr());
            assert_eq!(read.state, State::Unavailable);
        }
        std::fs::remove_dir_all(&dir)?;
        Ok(())
    }

    #[test]
    fn a_teams_file_holds_its_rivals_with_the_weeks_games() -> anyhow::Result<()> {
        let yearly = Yearly::parse(YEARLY)?;
        let schedule = Schedule::parse(WEEK_15)?.as_of(2026, 16)?;
        let season = schedule.season(2026).context("no 2026 season")?;
        let file = team_file(Team::BEARS, None, Some((&season, None)), &yearly, "now");
        let State::Open(list) = file.state else {
            bail!("the Bears' list isn't open: {:?}", file.state);
        };
        assert_eq!((list.season, list.week), (2026, 16));
        assert!(list.basis.starts_with("An estimate, not a proof"));
        // Every other team of the conference, the biggest total first.
        assert_eq!(list.rows.len(), 15);
        assert!(
            list.rows
                .windows(2)
                .all(|pair| pair[0].total() >= pair[1].total())
        );
        assert!(list.rows.iter().any(|row| row.game.is_some()));
        Ok(())
    }

    #[test]
    fn what_the_numbers_rest_on_comes_first_and_the_kinds_are_apart() {
        let team = |abbr| Team::from_abbr(abbr).unwrap_or(Team::BEARS);
        let lines = [0.001, 0.002, 0.003, 0.04, 0.005, 0.006, 0.007];
        let worths = [0.08, 0.01, 0.01, 0.015, 0.004, 0.003, 0.04];
        let text = render(&Rows {
            team: Team::BEARS,
            week: 3,
            basis: BASIS,
            worths,
            chances: [0.1; LINES],
            rows: vec![Row {
                rival: team("DET"),
                lines,
                worth: std::array::from_fn(|line| lines[line] * worths[line]),
                this_week: None,
            }],
            games: Vec::new(),
        });
        assert!(text.starts_with("An estimate, not a proof"));
        assert!(text.contains("CHI before week 3"), "{text}");
        // 0.008 + 0.002 + 0.003, then 0.06, then 0.002 + 0.0018 + 0.028.
        assert!(
            text.contains("DET     +0.105   +0.013   +0.060   +0.032\n"),
            "{text}"
        );
        assert!(
            text.contains("DET     +0.100   +0.200   +0.300   +4.000"),
            "{text}"
        );
    }
}
