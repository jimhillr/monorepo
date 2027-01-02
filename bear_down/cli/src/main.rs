//! `bear_down`: downloads the nflverse schedule, runs the simulation and
//! writes `rooting.json` for the web app (decision 0001). The file's format
//! is described in `docs/rooting-json.md`.
//!
//! `bear_down backtest` scores the model against past seasons instead; see
//! `backtest.rs`. `bear_down page` writes a guide into `index.html` as plain
//! HTML; see `page.rs`. `bear_down stale` says whether the live guide is
//! out of date; see `stale.rs`. `bear_down freshness` writes what in
//! the watch data is out of date; see `freshness.rs`. `bear_down record`
//! keeps and scores the record of what the site published; see
//! `record/mod.rs`. `bear_down standings` writes the `/standings` page; see
//! `standings.rs`. `bear_down injuries` writes the `/injuries` page and
//! `injuries.json`; see `injuries.rs`. `bear_down odds` writes the SQL that
//! keeps a computation's odds in D1 and checks the current key; see
//! `odds.rs`. `bear_down compute serve` answers the odds Container's
//! `POST /compute`; see `compute/mod.rs`. `bear_down curve` fits the yearly
//! win chances; see `curve/mod.rs`. `bear_down swings` prints
//! what each game of an early week does to every team's seeds; see
//! `swings.rs`, and `bear_down threats` a row for each rival of a team;
//! see `threats.rs`. Every HTTPS call is post-quantum;
//! see `tls.rs`.
//!
//! Usage: `bear_down [--games <path or URL>] [--out <path>] [--simulations <n>]
//! [--week <n> [--season <year>]] [--team <abbr>] [--teams-dir <dir>]
//! [--archive <dir> [--archive-keep]]`. `--week` rebuilds a past week's guide from the results
//! before it, and `--archive` rebuilds every past week of the season into a
//! folder, for the archive (`docs/plans/2026-11-archive.md`). `--team` writes
//! the guide for another team than the Bears, and `--teams-dir` also writes every other
//! team's guide to `<dir>/<team>.json`, for the team picker
//! (`docs/decisions/0011-any-team.md`); with `--archive` too, their past
//! weeks go to `<archive>/teams/<team>/`. `--archive-keep` leaves the past
//! weeks already in the archive folder and rebuilds only the missing ones.
//! `bear_down ahead --dir <dir>` writes the weeks still to come ([`ahead`]).

use std::path::Path;
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, bail};

use bear_down_core::{Schedule, Team};

mod ahead;
mod archive;
mod backtest;
mod banner;
mod chrome;
mod clinch;
mod compute;
mod curve;
mod download;
mod freshness;
mod game_links;
mod guides;
mod head;
mod help;
mod injuries;
mod injuries_page;
mod inputs;
mod live_scorecard;
mod live_snapshots;
mod matchups;
mod money;
mod odds;
mod page;
// Shared with the app, so both say the same words on Picks and Schedule.
#[path = "../../web/src/pick_words.rs"]
mod pick_words;
mod places;
#[path = "../../web/src/play_by_play.rs"]
mod play_by_play;
mod prerender;
mod proven;
#[path = "../../web/src/proven_picks.rs"]
mod proven_picks;
mod record;
mod rooting;
mod schedule;
#[path = "../../web/src/schedule_words.rs"]
mod schedule_words;
mod scorecard;
mod settled;
mod sitemap;
mod stale;
mod standings;
mod static_weeks;
mod stats;
mod stats_page;
mod stats_weeks;
mod swings;
mod team_pages;
mod threats;
mod tls;
mod watch;
mod week_ahead;
mod why;

/// The allocator on musl, the odds Container's static build: musl's own
/// takes one global lock, which the simulator's threads queue on
/// (`Cargo.toml` says how much). Other builds keep the system allocator.
#[cfg(target_env = "musl")]
#[global_allocator]
static ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;

/// Where nflverse publishes `games.csv` (decision 0006).
const GAMES_URL: &str = "https://raw.githubusercontent.com/nflverse/nfldata/master/data/games.csv";

/// The command-line options.
#[derive(Debug, PartialEq)]
struct Args {
    /// A local path or an http(s) URL for `games.csv`.
    games: String,
    /// Where to write `rooting.json`.
    out: String,
    /// How many seasons to simulate; `None` uses the weekly default.
    simulations: Option<u32>,
    /// Rebuild this week's guide from the results before it; `None` is the
    /// current week.
    week: Option<u8>,
    /// The season of `week`; `None` is the latest one.
    season: Option<u16>,
    /// The team the guide at `out` is for.
    team: Team,
    /// Where to write every other team's guide, as `<team>.json`; `None`
    /// writes only `out`.
    teams_dir: Option<String>,
    /// Also rebuild every past week into this folder, with `index.json`.
    archive: Option<String>,
    /// Keep the past weeks already in `archive`, rebuilding only the others.
    archive_keep: bool,
}

fn parse_args(args: impl IntoIterator<Item = String>) -> anyhow::Result<Args> {
    let mut parsed = Args {
        games: GAMES_URL.to_string(),
        out: "rooting.json".to_string(),
        simulations: None,
        week: None,
        season: None,
        team: Team::BEARS,
        teams_dir: None,
        archive: None,
        archive_keep: false,
    };
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        let mut value = || args.next().with_context(|| format!("{arg} needs a value"));
        match arg.as_str() {
            "--games" => parsed.games = value()?,
            "--out" => parsed.out = value()?,
            "--simulations" => {
                let text = value()?;
                let count = text
                    .parse()
                    .with_context(|| format!("--simulations {text:?} is not a whole number"))?;
                if count == 0 {
                    bail!("--simulations must be at least 1");
                }
                parsed.simulations = Some(count);
            }
            "--week" => {
                let text = value()?;
                parsed.week = Some(
                    text.parse()
                        .ok()
                        .filter(|week| *week >= 1)
                        .with_context(|| format!("--week {text:?} is not a week number"))?,
                );
            }
            "--season" => {
                let text = value()?;
                parsed.season = Some(
                    text.parse()
                        .with_context(|| format!("--season {text:?} is not a year"))?,
                );
            }
            "--team" => {
                let text = value()?;
                parsed.team = Team::from_abbr(&text.to_ascii_uppercase())
                    .with_context(|| format!("--team {text:?} is not an nflverse team"))?;
            }
            "--teams-dir" => parsed.teams_dir = Some(value()?),
            "--archive" => parsed.archive = Some(value()?),
            "--archive-keep" => parsed.archive_keep = true,
            "--help" | "-h" => bail!(usage()),
            other => bail!("unknown argument {other:?}\n{}", usage()),
        }
    }
    if parsed.season.is_some() && parsed.week.is_none() {
        bail!("--season needs --week");
    }
    if parsed.archive.is_some() && parsed.week.is_some() {
        bail!("--archive rebuilds every past week, so it can't take --week");
    }
    if parsed.archive_keep && parsed.archive.is_none() {
        bail!("--archive-keep needs --archive");
    }
    Ok(parsed)
}

fn usage() -> String {
    "usage: bear_down [--games <path or URL>] [--out <path>] [--simulations <n>] [--week <n> [--season <year>]] [--team <abbr>] [--teams-dir <dir>] [--archive <dir> [--archive-keep]]"
        .to_string()
}

fn main() -> ExitCode {
    tls::install();
    let mut args = std::env::args().skip(1).peekable();
    let result = match args.peek().map(String::as_str) {
        Some("ahead") => ahead::parse_args(args.skip(1)).and_then(|args| ahead::run(&args)),
        Some("backtest") => {
            backtest::parse_args(args.skip(1)).and_then(|args| backtest::run(&args))
        }
        Some("page") => page::parse_args(args.skip(1)).and_then(|args| page::run(&args)),
        Some("stale") => stale::parse_args(args.skip(1)).and_then(|args| stale::run(&args)),
        Some("standings") => {
            standings::parse_args(args.skip(1)).and_then(|args| standings::run(&args))
        }
        Some("injuries") => {
            injuries::parse_args(args.skip(1)).and_then(|args| injuries::run(&args))
        }
        Some("freshness") => {
            freshness::parse_args(args.skip(1)).and_then(|args| freshness::run(&args))
        }
        Some("odds") => odds::parse_args(args.skip(1)).and_then(|args| odds::run(&args)),
        Some("compute") => compute::parse_args(args.skip(1)).and_then(|args| compute::run(&args)),
        Some("curve") => curve::parse_args(args.skip(1)).and_then(|args| curve::run(&args)),
        Some("swings") => swings::parse_args(args.skip(1)).and_then(|args| swings::run(&args)),
        Some("threats") => threats::parse_args(args.skip(1)).and_then(|args| threats::run(&args)),
        Some("record") => record::parse_args(args.skip(1)).and_then(|args| record::run(&args)),
        Some("live-snapshots") => {
            live_snapshots::parse_args(args.skip(1)).and_then(|args| live_snapshots::run(&args))
        }
        Some("stats") => stats::parse_args(args.skip(1)).and_then(|args| stats::run(&args)),
        Some("matchups") => {
            matchups::parse_args(args.skip(1)).and_then(|args| matchups::run(&args))
        }
        _ => parse_args(args).and_then(|args| run(&args)),
    };
    clinch::report();
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("bear_down: {error:#}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: &Args) -> anyhow::Result<()> {
    eprintln!("bear_down: reading {}", args.games);
    let csv = read_games(&args.games)?;
    let schedule = crate::schedule::parse(&csv)?;
    let schedule = match args.week {
        Some(week) => as_of(&schedule, args.season, week)?,
        None => schedule,
    };
    let generated_at = rfc3339(SystemTime::now());
    // The guide at `out` first, then every other team's into `teams_dir`,
    // all from one simulation.
    let mut teams = vec![args.team];
    if args.teams_dir.is_some() {
        teams.extend(Team::all().filter(|&team| team != args.team));
    }
    let guides = guides::build_each(&schedule, args.simulations, &generated_at, &teams)?;
    if let Some(dir) = &args.teams_dir {
        std::fs::create_dir_all(dir).with_context(|| format!("couldn't create {dir}"))?;
    }
    let flex = watch::flex_inputs(&schedule)?;
    for (&team, guide) in teams.iter().zip(guides) {
        let out = match &args.teams_dir {
            Some(dir) if team != args.team => Path::new(dir)
                .join(format!("{}.json", team.abbr()))
                .to_string_lossy()
                .into_owned(),
            _ => args.out.clone(),
        };
        write_guide(&schedule, guide, team, &out, flex.as_ref())?;
    }
    if let Some(dir) = &args.archive {
        // Every team's past weeks with `--teams-dir`, each week simulated
        // once for all of them.
        let weeks = archive::write(
            Path::new(dir),
            &schedule,
            &teams,
            args.archive_keep,
            |before| {
                guides::build_each(before, args.simulations, &generated_at, &teams)?
                    .iter()
                    .map(to_json)
                    .collect()
            },
        )?;
        eprintln!(
            "bear_down: {} past weeks for {} teams to {dir}",
            weeks.len(),
            teams.len()
        );
    }
    Ok(())
}

/// A guide as `rooting.json` text.
fn to_json(guide: &rooting::Guide) -> anyhow::Result<String> {
    Ok(serde_json::to_string_pretty(guide)? + "\n")
}

/// Adds `team`'s watch section, week ahead and what it can clinch to its
/// `guide`, as every published guide has them (the release step and `bear_down compute`).
fn finish_guide(
    schedule: &Schedule,
    mut guide: rooting::Guide,
    team: Team,
    flex: Option<&watch::FlexInputs>,
) -> anyhow::Result<rooting::Guide> {
    if let Some(season) = schedule.latest_season() {
        guide.watch = watch::section(&season, team, freshness::today(), flex)?;
        week_ahead::fill(&mut guide, &season)?;
        guide.clinch = clinch::section(&season, team);
        clinch::fill(&mut guide.played, schedule, team);
    }
    Ok(guide)
}

/// Finishes `team`'s `guide` and writes it to `out`.
fn write_guide(
    schedule: &Schedule,
    guide: rooting::Guide,
    team: Team,
    out: &str,
    flex: Option<&watch::FlexInputs>,
) -> anyhow::Result<()> {
    let mut guide = finish_guide(schedule, guide, team, flex)?;
    // Not in the odds computation, which has to be quick after a final. The
    // release step adds it to those guides.
    if let Some(season) = schedule.latest_season() {
        let last = schedule.season(season.year - 1);
        guide.proven = proven::proven(&season, last.as_ref(), team);
        guide.proven_before = proven::before_week(schedule, team);
    }
    let json = to_json(&guide)?;
    std::fs::write(out, json).with_context(|| format!("couldn't write {out}"))?;
    eprintln!(
        "bear_down: wrote {out} ({team}, season {}, week {}, {} games, {} simulations)",
        guide.season,
        guide
            .week
            .map_or("none".to_string(), |week| week.to_string()),
        guide.games.len(),
        guide.simulations
    );
    Ok(())
}

fn read_games(source: &str) -> anyhow::Result<String> {
    if download::is_url(source) {
        Ok(download::get(source)?.text)
    } else {
        std::fs::read_to_string(source).with_context(|| format!("couldn't read {source}"))
    }
}

/// The schedule just before `week` of `season` (the latest one if `None`).
fn as_of(schedule: &Schedule, season: Option<u16>, week: u8) -> anyhow::Result<Schedule> {
    let year = match season {
        Some(year) => year,
        None => {
            schedule
                .latest_season()
                .context("games.csv has no games")?
                .year
        }
    };
    Ok(schedule.as_of(year, week)?)
}

/// Simulates the schedule's latest season and builds `team`'s guide.
#[cfg(test)]
fn build(
    schedule: &Schedule,
    simulations: Option<u32>,
    generated_at: String,
    team: Team,
) -> anyhow::Result<rooting::Guide> {
    guides::build_each(schedule, simulations, &generated_at, &[team])?
        .pop()
        .context("no guide was built")
}

/// Formats `time` as an RFC 3339 UTC timestamp to the second.
fn rfc3339(time: SystemTime) -> String {
    let secs = time
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_secs());
    let (days, rest) = (secs / 86_400, secs % 86_400);
    let (year, month, day) = civil_from_days(days as i64);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        rest / 3600,
        rest % 3600 / 60,
        rest % 60
    )
}

/// The calendar date `days` after 1970-01-01 (Howard Hinnant's algorithm).
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let year = yoe + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    /// The parsed arguments, or the error as `main` prints it.
    fn args(list: &[&str]) -> Result<Args, String> {
        parse_args(list.iter().map(|arg| arg.to_string())).map_err(|error| format!("{error:#}"))
    }

    #[test]
    fn defaults_download_nflverse_and_write_rooting_json() {
        assert_eq!(
            args(&[]),
            Ok(Args {
                games: GAMES_URL.to_string(),
                out: "rooting.json".to_string(),
                simulations: None,
                week: None,
                season: None,
                team: Team::BEARS,
                teams_dir: None,
                archive: None,
                archive_keep: false,
            })
        );
    }

    #[test]
    fn options_override_the_defaults() {
        assert_eq!(
            args(&[
                "--games",
                "g.csv",
                "--out",
                "web/public/rooting.json",
                "--simulations",
                "500"
            ]),
            Ok(Args {
                games: "g.csv".to_string(),
                out: "web/public/rooting.json".to_string(),
                simulations: Some(500),
                week: None,
                season: None,
                team: Team::BEARS,
                teams_dir: None,
                archive: None,
                archive_keep: false,
            })
        );
        assert_eq!(
            args(&["--week", "12", "--season", "2024"]).map(|a| (a.week, a.season)),
            Ok((Some(12), Some(2024)))
        );
        assert_eq!(
            args(&["--archive", "web/public/archive"]).map(|a| a.archive),
            Ok(Some("web/public/archive".to_string()))
        );
        assert_eq!(
            args(&["--archive", "a", "--archive-keep"]).map(|a| a.archive_keep),
            Ok(true)
        );
    }

    #[test]
    fn bad_arguments_are_errors() {
        assert!(args(&["--out"]).is_err());
        assert!(args(&["--simulations", "lots"]).is_err());
        assert!(args(&["--simulations", "0"]).is_err());
        assert!(args(&["--verbose"]).is_err());
        assert!(args(&["--week", "0"]).is_err());
        assert!(args(&["--week", "twelve"]).is_err());
        assert!(args(&["--season", "2024"]).is_err());
        assert!(args(&["--week", "3", "--season", "last"]).is_err());
        assert!(args(&["--archive"]).is_err());
        assert!(args(&["--archive", "a", "--week", "3"]).is_err());
        assert!(args(&["--archive-keep"]).is_err());
    }

    #[test]
    fn team_options_pick_the_guides_team() {
        let parsed = args(&["--team", "kc", "--teams-dir", "web/public/teams"]);
        assert_eq!(
            parsed.map(|a| (a.team.abbr(), a.teams_dir)),
            Ok(("KC", Some("web/public/teams".to_string())))
        );
        assert!(args(&["--team", "Bears"]).is_err());
        assert!(args(&["--team"]).is_err());
    }

    #[test]
    fn any_team_gets_its_own_guide() {
        // 2025 before week 18: the Steelers and Ravens play for the AFC
        // North title.
        let Some(steelers) = Team::from_abbr("PIT") else {
            panic!("PIT is a team");
        };
        let schedule = before_week_18();
        let guide = match build(&schedule, Some(1_000), String::new(), steelers) {
            Ok(guide) => guide,
            Err(error) => panic!("build should succeed: {error}"),
        };
        assert_eq!(guide.team, "PIT");
        assert_eq!(guide.games.len(), 16);
        assert_every_game_left_appears_once(&schedule, &guide);
        let own_game = guide
            .games
            .iter()
            .find(|game| game.away == "PIT" || game.home == "PIT");
        let Some(own_game) = own_game else {
            panic!("the Steelers play in week 18");
        };
        // The team's own game is always a pick for it (BEAR-001).
        assert_eq!(
            own_game.champion.why[0].split(':').next(),
            Some("The Steelers' own game")
        );
        assert!(own_game.champion.root_for.is_some());
        assert!(
            own_game
                .champion
                .why
                .iter()
                .any(|line| line.contains("AFC North")),
            "{:?}",
            own_game.champion.why
        );
        for game in &guide.games {
            for swing in [&game.champion, &game.playoffs] {
                assert!(!swing.why.is_empty(), "{}", game.id);
                for line in &swing.why {
                    // Explanations are about the Steelers, never the Bears,
                    // unless the Bears play in the game.
                    if game.away != "CHI" && game.home != "CHI" {
                        assert!(!line.contains("Bears"), "{}: {line}", game.id);
                    }
                    assert!(!line.contains("NFC North title"), "{}: {line}", game.id);
                    assert!(!line.contains("NFC playoff field"), "{}: {line}", game.id);
                }
            }
        }
        let json = match serde_json::to_value(&guide) {
            Ok(json) => json,
            Err(error) => panic!("guide should serialize: {error}"),
        };
        assert_eq!(json["team"], "PIT");
        let record = &json["focus"]["record"];
        assert_eq!(record["wins"].as_u64().map(|w| w > 0), Some(true));
    }

    #[test]
    fn timestamps_are_rfc3339_utc() {
        assert_eq!(rfc3339(UNIX_EPOCH), "1970-01-01T00:00:00Z");
        let thanksgiving = UNIX_EPOCH + Duration::from_secs(1_795_705_200);
        assert_eq!(rfc3339(thanksgiving), "2026-11-26T15:00:00Z");
        let leap_day = UNIX_EPOCH + Duration::from_secs(951_782_400);
        assert_eq!(rfc3339(leap_day), "2000-02-29T00:00:00Z");
    }

    /// BEAR-001: every game left in the guide's week appears exactly once,
    /// and the team's own game, when it plays, is a pick.
    fn assert_every_game_left_appears_once(schedule: &Schedule, guide: &rooting::Guide) {
        let Some(week) = guide.week.and_then(|number| {
            schedule
                .season(guide.season)
                .and_then(|season| season.week(number))
        }) else {
            panic!("{} has no week {:?}", guide.season, guide.week);
        };
        let mut left: Vec<&str> = week.remaining().map(|game| game.id.as_str()).collect();
        let mut listed: Vec<&str> = guide.games.iter().map(|game| game.id.as_str()).collect();
        left.sort_unstable();
        listed.sort_unstable();
        assert_eq!(listed, left, "the guide's games are the week's games left");
        let own = week
            .remaining()
            .find(|game| game.away_team == guide.team || game.home_team == guide.team);
        if let Some(own) = own {
            let Some(entry) = guide.games.iter().find(|game| game.id == own.id) else {
                panic!("{} is missing", own.id);
            };
            assert!(
                entry.champion.root_for.is_some(),
                "{} is not a pick",
                own.id
            );
        }
    }

    /// Every 2002 to 2025 game, with 2025's playoffs dropped and its week 18
    /// not yet played.
    fn before_week_18() -> Schedule {
        before_week(2025, 18)
    }

    /// The fixture's seasons up to `year`, with `year`'s playoffs dropped and
    /// its `week` not yet played.
    fn before_week(year: u16, week: u8) -> Schedule {
        let full = include_str!("../../core/fixtures/seasons.csv");
        let (year_text, prefix) = (year.to_string(), format!("{year}_{week:02}_"));
        let mut csv = String::new();
        for (index, line) in full.lines().enumerate() {
            let cols: Vec<&str> = line.split(',').collect();
            if index > 0 && cols[1].parse::<u16>().is_ok_and(|season| season > year) {
                continue;
            }
            if cols[1] == year_text && cols[2] != "REG" {
                continue;
            }
            if line.starts_with(&prefix) {
                let mut cols = cols;
                cols[6] = "";
                cols[8] = "";
                cols[10] = "";
                csv.push_str(&cols.join(","));
            } else {
                csv.push_str(line);
            }
            csv.push('\n');
        }
        match Schedule::parse(&csv) {
            Ok(schedule) => schedule,
            Err(error) => panic!("fixture should parse: {error}"),
        }
    }

    #[test]
    fn writes_the_current_weeks_games_in_the_documented_format() {
        let guide = match build(
            &before_week_18(),
            Some(2_000),
            "2026-01-01T00:00:00Z".into(),
            Team::BEARS,
        ) {
            Ok(guide) => guide,
            Err(error) => panic!("build should succeed: {error}"),
        };
        assert_eq!((guide.season, guide.week), (2025, Some(18)));
        assert_eq!(guide.games.len(), 16);
        assert_eq!(guide.simulations, 2_000);
        let json = match serde_json::to_value(&guide) {
            Ok(json) => json,
            Err(error) => panic!("guide should serialize: {error}"),
        };
        for key in [
            "generated_at",
            "inputs",
            "season",
            "week",
            "simulations",
            "latest_game",
            "team",
            "focus",
            "banner",
            "games",
        ] {
            assert!(json.get(key).is_some(), "rooting.json should have {key}");
        }
        assert_eq!(
            json["latest_game"]["gameday"].as_str().map(str::len),
            Some(10)
        );
        let game = &json["games"][0];
        assert!(
            game.get("gametime").is_some(),
            "each game has its kickoff time, or null"
        );
        assert!(
            matches!(game["odds_source"].as_str(), Some("line" | "elo")),
            "each game says where its win chance comes from (BEAR-007)"
        );
        for goal in ["champion", "playoffs"] {
            for key in [
                "if_home_wins",
                "if_away_wins",
                "swing",
                "root_for",
                "tier",
                "why",
                "channels",
            ] {
                assert!(game[goal].get(key).is_some(), "{goal} should have {key}");
            }
        }
        let odds = &json["focus"]["odds"];
        assert!(odds["playoffs"].as_f64() >= odds["champion"].as_f64());
        let record = &json["focus"]["record"];
        assert_eq!(
            record["wins"].as_u64().unwrap_or(0)
                + record["losses"].as_u64().unwrap_or(0)
                + record["ties"].as_u64().unwrap_or(0),
            16
        );
        // 2025 before week 18: the 11-5 Bears led the 9-6-1 Packers by a
        // game and a half.
        assert_eq!(json["focus"]["division_lead"].as_f64(), Some(1.5));
        assert_eq!(json["focus"]["division_rival"], "GB");
        // Their latest game, week 17 at the 49ers, was a 42-38 loss.
        assert!(json["banner"].is_null());
    }

    #[test]
    fn finished_games_of_the_week_carry_their_score_and_earlier_verdict() {
        // 2025 week 18 with its first three games played.
        let full = include_str!("../../core/fixtures/seasons.csv");
        let mut csv = String::new();
        let mut played = 0;
        for (index, line) in full.lines().enumerate() {
            let mut cols: Vec<&str> = line.split(',').collect();
            if index > 0
                && (cols[1].parse::<u16>().is_ok_and(|season| season > 2025)
                    || (cols[1] == "2025" && cols[2] != "REG"))
            {
                continue;
            }
            if line.starts_with("2025_18_") {
                played += 1;
                if played > 3 {
                    cols[6] = "";
                    cols[8] = "";
                    cols[10] = "";
                }
            }
            csv.push_str(&cols.join(","));
            csv.push('\n');
        }
        let schedule = match Schedule::parse(&csv) {
            Ok(schedule) => schedule,
            Err(error) => panic!("fixture should parse: {error}"),
        };
        let guide = match build(
            &schedule,
            Some(500),
            "2026-01-01T00:00:00Z".into(),
            Team::BEARS,
        ) {
            Ok(guide) => guide,
            Err(error) => panic!("build should succeed: {error}"),
        };
        assert_eq!(guide.week, Some(18));
        assert_eq!(guide.played.len(), 3);
        assert_eq!(guide.games.len() + guide.played.len(), 16);
        for game in &guide.played {
            assert!(game.away_score + game.home_score > 0, "{}", game.id);
            assert!(guide.games.iter().all(|other| other.id != game.id));
            assert!(matches!(game.odds_source.as_str(), "line" | "elo"));
            if let Some(team) = &game.champion.root_for {
                assert!(team == &game.home || team == &game.away);
            }
        }
        let json = match serde_json::to_value(&guide) {
            Ok(json) => json,
            Err(error) => panic!("guide should serialize: {error}"),
        };
        assert!(json["played"][0]["champion"].get("tier").is_some());
        // A week with nothing finished writes no `played`.
        let fresh = match build(
            &before_week_18(),
            Some(500),
            "2026-01-01T00:00:00Z".into(),
            Team::BEARS,
        ) {
            Ok(guide) => guide,
            Err(error) => panic!("build should succeed: {error}"),
        };
        assert!(fresh.played.is_empty());
    }

    #[test]
    fn the_week_ahead_adds_each_games_line_and_no_tv_without_a_broadcast_file() {
        let schedule = before_week_18();
        let mut guide = match build(
            &schedule,
            Some(500),
            "2026-01-01T00:00:00Z".into(),
            Team::BEARS,
        ) {
            Ok(guide) => guide,
            Err(error) => panic!("build should succeed: {error}"),
        };
        let Some(season) = schedule.latest_season() else {
            panic!("the fixture has a season");
        };
        if let Err(error) = week_ahead::fill(&mut guide, &season) {
            panic!("fill should succeed: {error}");
        }
        let lined = guide
            .games
            .iter()
            .filter(|game| game.spread_line.is_some())
            .count();
        assert!(lined > 0, "2025 week 18 has betting lines");
        // No broadcast file covers 2025, so no game says who shows it.
        assert!(guide.games.iter().all(|game| game.tv.is_none()));
        let json = match serde_json::to_value(&guide) {
            Ok(json) => json,
            Err(error) => panic!("guide should serialize: {error}"),
        };
        assert!(json["games"][0].get("tv").is_none());
    }

    #[test]
    fn the_banner_follows_a_bears_win_with_current_context() {
        let full = match Schedule::parse(include_str!("../../core/fixtures/seasons.csv")) {
            Ok(schedule) => schedule,
            Err(error) => panic!("fixture should parse: {error}"),
        };
        let banner_as_of = |week: u8| {
            let schedule = match full.as_of(2025, week) {
                Ok(schedule) => schedule,
                Err(error) => panic!("2025 week {week}: {error}"),
            };
            match build(
                &schedule,
                Some(2_000),
                "2026-01-01T00:00:00Z".into(),
                Team::BEARS,
            ) {
                Ok(guide) => guide.banner,
                Err(error) => panic!("build should succeed: {error}"),
            }
        };
        // 2025 before week 17: the Bears had just beaten the Packers 22-16.
        let Some(banner) = banner_as_of(17) else {
            panic!("a win should get a banner");
        };
        assert_eq!(banner.headline, "Bears win! Chicago 22, Packers 16.");
        // It put them in the playoffs, which comes before the division race.
        assert_eq!(
            banner.lines,
            ["In the playoffs.", "1 win away from the NFC North."]
        );
        // After the wild-card win over the Packers, 31-27.
        let Some(banner) = banner_as_of(20) else {
            panic!("a playoff win should get a banner");
        };
        assert_eq!(banner.headline, "Bears win! Chicago 31, Packers 27.");
        assert_eq!(banner.lines, ["On to the divisional round."]);
    }

    #[test]
    fn a_past_week_is_rebuilt_from_the_results_before_it() {
        let full = match Schedule::parse(include_str!("../../core/fixtures/seasons.csv")) {
            Ok(schedule) => schedule,
            Err(error) => panic!("fixture should parse: {error}"),
        };
        let past = match as_of(&full, Some(2024), 12) {
            Ok(schedule) => schedule,
            Err(error) => panic!("2024 week 12: {error}"),
        };
        let guide = match build(&past, Some(500), String::new(), Team::BEARS) {
            Ok(guide) => guide,
            Err(error) => panic!("build should succeed: {error}"),
        };
        assert_eq!((guide.season, guide.week), (2024, Some(12)));
        let week_12 = full
            .season(2024)
            .and_then(|season| season.week(12))
            .map_or(0, |week| week.games().len());
        assert_eq!(guide.games.len(), week_12);
        // The latest season is the default.
        let Ok(latest) = as_of(&full, None, 3) else {
            panic!("2025 week 3");
        };
        assert_eq!(latest.latest_season().map(|season| season.year), Some(2025));
        assert!(as_of(&full, Some(2024), 40).is_err());
    }

    /// Step 5 of the prediction model plan: a game whose direction differs
    /// under a second opinion is never labeled firm, and one that agrees is.
    #[test]
    fn a_pick_that_flips_under_a_second_opinion_is_never_firm() {
        use bear_down_core::{EloParams, Ratings, Setting, SimConfig, Standings, simulate};
        let schedule = before_week(2025, 10);
        let Some(season) = schedule.latest_season() else {
            panic!("the fixture has seasons");
        };
        let ratings = Ratings::from_schedule(&schedule, EloParams::default());
        let config = SimConfig {
            simulations: 2_000,
            ..SimConfig::weekly(2025, 10)
        };
        let simulation = match simulate(&season, &ratings, &config) {
            Ok(simulation) => simulation,
            Err(error) => panic!("simulation should succeed: {error}"),
        };
        let Ok(standings) = Standings::from_season(&season) else {
            panic!("standings");
        };
        // The same week with every swing turned around.
        let mut flipped = simulation.clone();
        for game in &mut flipped.games {
            for swing in [&mut game.champion, &mut game.playoffs] {
                std::mem::swap(&mut swing.if_home_wins, &mut swing.if_away_wins);
            }
        }
        let guide = |other: &bear_down_core::Simulation| {
            rooting::Guide::new(
                &simulation,
                &[(Setting::EloOnly, other)],
                &standings,
                None,
                None,
                String::new(),
            )
        };
        let (agrees, flips) = (guide(&simulation), guide(&flipped));
        let mut picks = 0;
        for (same, other) in agrees.games.iter().zip(&flips.games) {
            for (same, other) in [
                (&same.champion, &other.champion),
                (&same.playoffs, &other.playoffs),
            ] {
                assert_eq!(same.root_for, other.root_for, "{}", other.why[0]);
                if other.root_for.is_some() {
                    picks += 1;
                    assert!(same.firm && same.flips_under.is_empty());
                    assert!(!other.firm, "{}", other.why[0]);
                    assert_eq!(other.flips_under, ["elo_only"]);
                    assert!(other.why[0].starts_with(
                        "A lean, not a firm pick: the answer changes if the betting lines are off"
                    ));
                } else {
                    assert!(!same.firm && !other.firm);
                }
            }
        }
        assert!(picks >= 3, "only {picks} picks to check");
    }

    #[test]
    fn every_game_is_explained_from_what_was_measured() {
        let schedule = before_week_18();
        let guide = match build(&schedule, Some(2_000), String::new(), Team::BEARS) {
            Ok(guide) => guide,
            Err(error) => panic!("build should succeed: {error}"),
        };
        assert_eq!(
            guide.second_opinion_simulations,
            2_000 / bear_down_core::SECOND_OPINION_DIVISOR
        );
        assert_every_game_left_appears_once(&schedule, &guide);
        let mut negligible = Vec::new();
        for game in &guide.games {
            for (goal, swing) in [("champion", &game.champion), ("playoffs", &game.playoffs)] {
                // BEAR-001, BEAR-003, BEAR-005: a verdict and an explanation
                // for every game.
                assert!(
                    !swing.why.is_empty(),
                    "{} {goal} has no explanation",
                    game.id
                );
                match swing.tier.as_str() {
                    "matters" => assert!(swing.root_for.is_some(), "{} {goal}", game.id),
                    "negligible" | "none" => {
                        assert!(swing.root_for.is_none(), "{} {goal}", game.id)
                    }
                    "small" => {}
                    other => panic!("unknown tier {other}"),
                }
                // The page applies its A/B arm's line with the same shared
                // rule, so at the CLI's line it must give the CLI's tier.
                if swing.tier != "none" {
                    let tier = bear_down_core::tier_against(
                        swing.swing,
                        swing.std_error,
                        bear_down_core::NEGLIGIBLE_SWING,
                    );
                    assert_eq!(tier.name(), swing.tier, "{} {goal}", game.id);
                }
                if swing.root_for.is_none() && goal == "champion" {
                    negligible.push(swing.why[0].clone());
                }
                // BEAR-006: a tiebreaker step named in the text is one the
                // simulation measured deciding the Bears' seeding.
                for line in &swing.why {
                    let Some((_, after)) = line.split_once("decided by ") else {
                        continue;
                    };
                    let step = after.split(" in ").next().unwrap_or_default();
                    assert!(
                        swing
                            .channels
                            .iter()
                            .any(|channel| channel.cause.as_deref() == Some(step)),
                        "{} {goal}: {line}",
                        game.id
                    );
                }
                for channel in &swing.channels {
                    assert!(channel.share > 2.0 * channel.std_error);
                    assert!(channel.favors == game.home || channel.favors == game.away);
                }
            }
            // Step 5 of the prediction model plan: a pick is firm only when
            // its direction held under every second opinion, and a lean
            // says so first.
            for swing in [&game.champion, &game.playoffs] {
                assert_eq!(
                    swing.firm,
                    swing.root_for.is_some() && swing.flips_under.is_empty(),
                    "{}",
                    game.id
                );
                if swing.root_for.is_some() && !swing.flips_under.is_empty() {
                    assert!(
                        swing.why[0].starts_with("A lean, not a firm pick"),
                        "{}",
                        game.id
                    );
                }
            }
            assert!(game.champion.channels.len() <= game.champion.why.len() + 20);
        }
        // BEAR-005: no two "doesn't matter" games share their headline.
        let mut unique = negligible.clone();
        unique.sort();
        unique.dedup();
        assert_eq!(unique.len(), negligible.len(), "{negligible:#?}");
    }

    /// A golden week (plan step 6): 2018 week 17, the last regular-season
    /// week then. The Bears (11-4) had clinched the NFC North and the Saints
    /// the No. 1 seed. The Bears got the No. 2 seed, the last bye, only by
    /// beating the Vikings while the 49ers beat the Rams (12-3), which would
    /// tie them at 12-4 with the Bears ahead on head-to-head (they beat the
    /// Rams in week 14).
    #[test]
    fn golden_week_2018_week_17() {
        let schedule = before_week(2018, 17);
        let guide = match build(&schedule, Some(4_000), String::new(), Team::BEARS) {
            Ok(guide) => guide,
            Err(error) => panic!("build should succeed: {error}"),
        };
        assert_eq!((guide.season, guide.week), (2018, Some(17)));
        assert_eq!(guide.games.len(), 16);
        assert!((guide.focus.odds.playoffs - 1.0).abs() < 1e-12);
        assert_every_game_left_appears_once(&schedule, &guide);
        let game = |away: &str, home: &str| match guide
            .games
            .iter()
            .find(|game| game.away == away && game.home == home)
        {
            Some(game) => game,
            None => panic!("{away} at {home} should be in week 17"),
        };
        for game in &guide.games {
            // Already in: no game moves the Bears' playoff odds at all, and
            // each says so in its own words.
            assert_eq!(game.playoffs.root_for, None, "{}", game.id);
            assert_eq!(game.playoffs.tier, "negligible", "{}", game.id);
            assert!(
                game.playoffs.why[0].contains("no simulated season came out differently"),
                "{}: {:?}",
                game.id,
                game.playoffs.why
            );
            // Already division champions: nothing runs through the division
            // title or a wild card.
            for channel in &game.champion.channels {
                assert!(
                    channel.channel != "division_title" && channel.channel != "wild_card",
                    "{}: {}",
                    game.id,
                    channel.channel
                );
            }
        }
        // The Bears' own game decides the bye on record.
        let own = game("CHI", "MIN");
        assert_eq!(own.champion.root_for.as_deref(), Some("CHI"));
        assert_eq!(own.champion.tier, "matters");
        assert!(own.champion.channels.iter().any(|channel| {
            channel.channel == "seed" && channel.cause.as_deref() == Some("record")
        }));
        // Root for the 49ers: the bye then comes down to head-to-head.
        let rams = game("SF", "LA");
        assert_eq!(rams.champion.root_for.as_deref(), Some("SF"));
        assert_eq!(rams.champion.tier, "matters");
        let Some(biggest) = rams.champion.channels.first() else {
            panic!("49ers at Rams should have a channel");
        };
        assert_eq!(biggest.channel, "seed");
        assert_eq!(biggest.cause.as_deref(), Some("head-to-head"));
        assert_eq!(biggest.favors, "SF");
        assert!(
            rams.champion
                .why
                .iter()
                .any(|line| line.starts_with("Seeding, decided by head-to-head")),
            "{:?}",
            rams.champion.why
        );
    }

    /// A golden week: 2020 week 17. The Packers had clinched the NFC North,
    /// and the 8-7 Bears were in with a win over the Packers or a Cardinals
    /// loss to the Rams (they lost, and got in when the Rams won).
    #[test]
    fn golden_week_2020_week_17() {
        let guide = match build(
            &before_week(2020, 17),
            Some(4_000),
            String::new(),
            Team::BEARS,
        ) {
            Ok(guide) => guide,
            Err(error) => panic!("build should succeed: {error}"),
        };
        assert_eq!((guide.season, guide.week), (2020, Some(17)));
        let game = |away: &str, home: &str| match guide
            .games
            .iter()
            .find(|game| game.away == away && game.home == home)
        {
            Some(game) => game,
            None => panic!("{away} at {home} should be in week 17"),
        };
        let own = game("GB", "CHI");
        assert_eq!(own.playoffs.root_for.as_deref(), Some("CHI"));
        assert_eq!(own.playoffs.tier, "matters");
        let cardinals = game("ARI", "LA");
        assert_eq!(cardinals.playoffs.root_for.as_deref(), Some("LA"));
        assert_eq!(cardinals.playoffs.tier, "matters");
        let Some(biggest) = cardinals.playoffs.channels.first() else {
            panic!("Cardinals at Rams should have a channel");
        };
        assert_eq!(biggest.channel, "wild_card");
        assert_eq!(biggest.favors, "LA");
        assert!(
            cardinals.playoffs.why[1].starts_with("Wild card"),
            "{:?}",
            cardinals.playoffs.why
        );
        // The Packers had the division: nothing runs through it.
        for game in &guide.games {
            for channel in game.champion.channels.iter().chain(&game.playoffs.channels) {
                assert_ne!(channel.channel, "division_title", "{}", game.id);
            }
        }
    }

    /// The fixture as it stood just before `week` of `year`, playoff weeks
    /// included.
    fn as_of_week(year: u16, week: u8) -> Schedule {
        let full = match Schedule::parse(include_str!("../../core/fixtures/seasons.csv")) {
            Ok(schedule) => schedule,
            Err(error) => panic!("seasons fixture should parse: {error}"),
        };
        match full.as_of(year, week) {
            Ok(schedule) => schedule,
            Err(error) => panic!("{year} week {week}: {error}"),
        }
    }

    /// A golden playoff week (decision 0008's playoff guide): the 2020 wild
    /// card round. The 8-8 Bears were the No. 7 seed at the Saints.
    #[test]
    fn golden_wild_card_round_2020() {
        let guide = match build(
            &as_of_week(2020, 18),
            Some(4_000),
            String::new(),
            Team::BEARS,
        ) {
            Ok(guide) => guide,
            Err(error) => panic!("build should succeed: {error}"),
        };
        assert_eq!((guide.season, guide.week), (2020, Some(18)));
        assert_eq!(guide.round.as_deref(), Some("wild_card"));
        assert_eq!(guide.games.len(), 6);
        assert!((guide.focus.odds.playoffs - 1.0).abs() < 1e-12);
        let game = |away: &str, home: &str| match guide
            .games
            .iter()
            .find(|game| game.away == away && game.home == home)
        {
            Some(game) => game,
            None => panic!("{away} at {home} should be in the wild card round"),
        };
        for game in &guide.games {
            // In already: nothing moves the Bears' playoff odds.
            assert_eq!(game.playoffs.swing, 0.0, "{}", game.id);
            assert_eq!(game.playoffs.root_for, None, "{}", game.id);
        }
        // Their own game is the whole season: a loss ends it.
        let own = game("CHI", "NO");
        assert_eq!(own.champion.root_for.as_deref(), Some("CHI"));
        assert_eq!(own.champion.tier, "matters");
        assert_eq!(own.champion.if_home_wins, 0.0);
        assert!(
            own.champion.why[0].starts_with("The Bears' own playoff game"),
            "{:?}",
            own.champion.why
        );
        // Another NFC game decides who the Bears could meet next.
        let nfc = game("TB", "WAS");
        assert_ne!(nfc.champion.tier, "none");
        assert!(
            nfc.champion
                .channels
                .iter()
                .all(|channel| channel.channel == "bracket"),
            "{:?}",
            nfc.champion.channels
        );
        // An AFC game only reaches them through the Super Bowl opponent.
        for channel in &game("IND", "BUF").champion.channels {
            assert_eq!(channel.channel, "super_bowl_opponent");
        }
    }

    /// The 2020 divisional round, after the Bears lost at the Saints:
    /// nothing is left to root for.
    #[test]
    fn a_playoff_round_after_the_bears_are_out() {
        let guide = match build(&as_of_week(2020, 19), Some(500), String::new(), Team::BEARS) {
            Ok(guide) => guide,
            Err(error) => panic!("build should succeed: {error}"),
        };
        assert_eq!(guide.round.as_deref(), Some("divisional"));
        assert_eq!(guide.games.len(), 4);
        assert_eq!(guide.focus.odds.champion, 0.0);
        for game in &guide.games {
            assert_eq!(game.champion.tier, "none", "{}", game.id);
            assert!(
                game.champion.why[0].contains("out of the playoffs"),
                "{:?}",
                game.champion.why
            );
        }
    }

    #[test]
    fn the_regular_season_has_no_round() {
        let guide = match build(
            &before_week(2020, 17),
            Some(200),
            String::new(),
            Team::BEARS,
        ) {
            Ok(guide) => guide,
            Err(error) => panic!("build should succeed: {error}"),
        };
        assert_eq!(guide.round, None);
    }

    #[test]
    fn a_missing_games_file_is_an_error() {
        assert!(read_games("no/such/games.csv").is_err());
    }
}
