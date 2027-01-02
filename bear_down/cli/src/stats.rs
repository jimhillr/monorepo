//! `bear_down stats`: the team and player stats section (decision 0018,
//! `issues/section-stats.md`, BEAR-021).
//!
//! It reads the nflverse `stats_team` (weekly team lines) and
//! `stats_player` (regular-season player totals) releases at build time,
//! the open-data seat, and writes the port every seat would write,
//! `stats.json` (`bear-down-stats/1`, described in `docs/stats-json.md`),
//! then the pages from it (`stats_page.rs`): `/stats`, the league
//! leaders and a link to every team, and `/stats/<team>` for each team.
//! Only fields a fan reads are kept (rule 4): no headshot links, no
//! fantasy columns. Each page names its source and date and says when
//! nflverse is behind the results (rule 1). When a file can't be read it
//! still writes every page, saying so, and succeeds (rule 2).
//!
//! Every regular-season week has pages of its own beside those
//! (`/stats/2026-15` and `/stats/CHI/2026-15`, BEAR-025, `stats_weeks.rs`).
//!
//! `bear_down stats [--site <dir>] [--games <path or URL>] [--team-stats
//! <path or URL>] [--player-stats <path or URL>]`, run by the release task
//! after `bear_down page --site`, which writes the stylesheet the pages
//! link. It writes `<site>/stats.json`, `<site>/stats.html` and
//! `<site>/stats/<team>.html`.

use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use std::time::SystemTime;

use anyhow::{Context, bail};
use bear_down_core::stats::{
    Category, Line, MEASURES, PlayerSeason, TeamGame, TeamSeason, last_game, leaders,
    parse_player_seasons, parse_team_games, rank, team_seasons,
};
use bear_down_core::{Date, Schedule, Season, names};
use serde::Serialize;

use crate::chrome::Content;
use crate::static_weeks::Weeks;
use crate::{download, stats_page, stats_weeks};

/// The port's format name.
pub const FORMAT: &str = "bear-down-stats/1";

/// Where the pages are served: `/stats` and `/stats/<team>`.
pub const PATH: &str = "/stats";

/// Where nflverse publishes the stats releases; `{season}` is the year.
const TEAM_URL: &str = "https://github.com/nflverse/nflverse-data/releases/download/stats_team/stats_team_week_{season}.csv";
const PLAYER_URL: &str = "https://github.com/nflverse/nflverse-data/releases/download/stats_player/stats_player_reg_{season}.csv";

/// Players on each team's boards, and on the league's.
const TEAM_LEADERS: usize = 3;
const LEAGUE_LEADERS: usize = 5;

/// Days after a game that its stats may still be missing before the page
/// says nflverse is behind: it adds games nightly after game days.
const BEHIND_AFTER_DAYS: i64 = 2;

/// The `stats` subcommand's options.
#[derive(Debug, PartialEq)]
pub struct Args {
    site: String,
    games: String,
    team_stats: Option<String>,
    player_stats: Option<String>,
}

impl Args {
    /// Where to read the stats; each file is the season's release when
    /// `None`.
    pub fn reading(games: &str, team_stats: Option<&str>, player_stats: Option<&str>) -> Args {
        Args {
            site: ".".to_string(),
            games: games.to_string(),
            team_stats: team_stats.map(str::to_string),
            player_stats: player_stats.map(str::to_string),
        }
    }
}

pub fn parse_args(args: impl IntoIterator<Item = String>) -> anyhow::Result<Args> {
    let mut parsed = Args {
        site: ".".to_string(),
        games: crate::GAMES_URL.to_string(),
        team_stats: None,
        player_stats: None,
    };
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        let mut value = || args.next().with_context(|| format!("{arg} needs a value"));
        match arg.as_str() {
            "--site" => parsed.site = value()?,
            "--games" => parsed.games = value()?,
            "--team-stats" => parsed.team_stats = Some(value()?),
            "--player-stats" => parsed.player_stats = Some(value()?),
            other => bail!(
                "unknown argument {other:?}\nusage: bear_down stats [--site <dir>] [--games <path or URL>] [--team-stats <path or URL>] [--player-stats <path or URL>]"
            ),
        }
    }
    Ok(parsed)
}

/// `stats.json`: what every seat writes and the pages read.
#[derive(Debug, Serialize)]
pub struct Stats {
    pub format: &'static str,
    pub season: u16,
    /// When the site was built, RFC 3339 UTC.
    pub built_at: String,
    pub source: Source,
    /// Why the numbers are missing, when they are: the pages say so and
    /// `teams` is empty.
    pub unavailable: Option<String>,
    /// Played games nflverse hasn't added yet, when it is behind.
    pub behind: Option<String>,
    pub teams: BTreeMap<String, TeamStats>,
    pub league_leaders: BTreeMap<String, Vec<PlayerSeason>>,
}

/// Where the numbers come from.
#[derive(Debug, Serialize)]
pub struct Source {
    pub name: &'static str,
    pub license: &'static str,
    /// When nflverse last changed the team stats file, RFC 3339 UTC.
    pub updated: Option<String>,
    /// The latest regular-season or playoff week in the file.
    pub through_week: Option<u8>,
}

/// One team's section.
#[derive(Debug, Serialize)]
pub struct TeamStats {
    pub games: u32,
    pub season: Vec<Ranked>,
    pub last_game: Option<LastGame>,
    pub leaders: BTreeMap<String, Vec<PlayerSeason>>,
}

/// A season stat with the team's rank in the league.
#[derive(Debug, Serialize)]
pub struct Ranked {
    pub stat: &'static str,
    pub value: f64,
    /// 1 is best; teams level share the better rank.
    pub rank: usize,
    pub of: usize,
}

/// The team's latest game.
#[derive(Debug, Serialize)]
pub struct LastGame {
    pub season_type: String,
    pub week: u8,
    pub game_id: String,
    pub opponent: String,
    /// "W 24-17", when the schedule has the score.
    pub result: Option<String>,
    pub own: Line,
    pub opponent_line: Option<Line>,
}

/// What nflverse's files say now.
struct Files {
    stats: Stats,
    /// Every team's games, empty when they couldn't be read.
    games: Vec<TeamGame>,
    /// `None` when the schedule couldn't be read.
    schedule: Option<Schedule>,
}

impl Files {
    /// Reads them as of `built_at`. A file that can't be read only leaves
    /// its part out.
    fn read(args: &Args, built_at: &str) -> Files {
        let schedule = crate::read_games(&args.games)
            .and_then(|text| crate::schedule::parse(&text))
            .map_err(|error| eprintln!("bear_down: stats without the schedule: {error:#}"))
            .ok();
        let season = schedule
            .as_ref()
            .and_then(|schedule| schedule.latest_season().map(|season| season.year))
            .unwrap_or_else(|| season_of(built_at));
        let url = |template: &str| template.replace("{season}", &season.to_string());
        let team_source = args.team_stats.clone().unwrap_or_else(|| url(TEAM_URL));
        let player_source = args.player_stats.clone().unwrap_or_else(|| url(PLAYER_URL));
        let built = fetch(&team_source).and_then(|(team, updated)| {
            let player = fetch(&player_source)?.0;
            let schedule = schedule.as_ref();
            let stats = build(season, built_at, updated, &team, &player, schedule)?;
            Ok((stats, parse_team_games(&team)?))
        });
        let (stats, games) = built.unwrap_or_else(|error| {
            let stats = unavailable(season, built_at, &format!("{error:#}"));
            (stats, Vec::new())
        });
        Files {
            stats,
            games,
            schedule,
        }
    }
}

/// Writes `stats.json` and every page. It fails only when it can't write.
pub fn run(args: &Args) -> anyhow::Result<()> {
    let files = Files::read(args, &crate::rfc3339(SystemTime::now()));
    if let Some(why) = &files.stats.unavailable {
        eprintln!("bear_down: stats not built, writing the fallback pages: {why}");
    }
    let site = Path::new(&args.site);
    let season = files.schedule.as_ref().and_then(Schedule::latest_season);
    let weeks = season.as_ref().map(Weeks::of);
    write(site, &files.stats, weeks.as_ref())?;
    match (season, weeks) {
        (Some(season), Some(weeks)) => {
            stats_weeks::write(site, &files.stats, &files.games, &season, &weeks)
        }
        _ => Ok(()),
    }
}

/// What the odds Container answers for these pages (`compute/pages.rs`), by
/// team; `None` is the league's. Empty before the season's first stats.
///
/// # Errors
///
/// When a file can't be read: the live Worker then keeps the pages it has.
pub fn latest(args: &Args, built_at: &str) -> anyhow::Result<Vec<(Option<&'static str>, Content)>> {
    let files = Files::read(args, built_at);
    let schedule = files.schedule.context("couldn't read the schedule")?;
    let season = schedule.latest_season().context("games.csv has no games")?;
    let today = built_at
        .get(..10)
        .and_then(|text| text.parse::<Date>().ok());
    let begun = season
        .games()
        .iter()
        .any(|game| game.is_played() && today.is_some_and(|today| game.gameday < today));
    match files.stats.unavailable {
        Some(_) if !begun => Ok(Vec::new()),
        Some(why) => bail!(why),
        None => Ok(stats_page::contents(&files.stats, &Weeks::of(&season))),
    }
}

fn write(site: &Path, stats: &Stats, weeks: Option<&Weeks>) -> anyhow::Result<()> {
    let json = serde_json::to_string(stats)?;
    std::fs::write(site.join("stats.json"), json).context("couldn't write stats.json")?;
    std::fs::write(site.join("stats.html"), stats_page::league(stats, weeks))
        .context("couldn't write stats.html")?;
    let dir = site.join("stats");
    std::fs::create_dir_all(&dir).with_context(|| format!("couldn't make {}", dir.display()))?;
    for team in names::ALL {
        let path = dir.join(format!("{team}.html"));
        std::fs::write(&path, stats_page::team(stats, team, weeks))
            .with_context(|| format!("couldn't write {}", path.display()))?;
    }
    eprintln!(
        "bear_down: wrote stats.json, stats.html and {} team pages to {}",
        names::ALL.len(),
        site.display()
    );
    Ok(())
}

/// The text at `source` and, for a URL, when it last changed.
fn fetch(source: &str) -> anyhow::Result<(String, Option<String>)> {
    if download::is_url(source) {
        let answer = download::get(source)?;
        let updated = answer.last_modified.as_deref().and_then(http_date);
        Ok((answer.text, updated))
    } else {
        let text =
            std::fs::read_to_string(source).with_context(|| format!("couldn't read {source}"))?;
        Ok((text, None))
    }
}

/// Builds the port from the two files and, when it was read, the schedule.
pub fn build(
    season: u16,
    built_at: &str,
    updated: Option<String>,
    team_csv: &str,
    player_csv: &str,
    schedule: Option<&Schedule>,
) -> anyhow::Result<Stats> {
    let games: Vec<TeamGame> = parse_team_games(team_csv)?
        .into_iter()
        .filter(|game| game.season == season)
        .collect();
    if games.is_empty() {
        bail!("the team stats file has no {season} games yet");
    }
    let players = parse_player_seasons(player_csv)?;
    let the_season = schedule.and_then(|schedule| schedule.season(season));
    let played = the_season.as_ref().map(played_games).unwrap_or_default();
    let scores = scores(&played);
    let seasons = team_seasons(&games, season, &scores);
    let mut teams = BTreeMap::new();
    for team in names::ALL {
        let Some(own) = seasons.get(team) else {
            continue;
        };
        let last = last_game(&games, team).map(|(game, opponent)| game_of(game, opponent, &scores));
        teams.insert(
            team.to_string(),
            TeamStats {
                games: own.games,
                season: ranked(&seasons, team),
                last_game: last,
                leaders: boards(&players, Some(team), TEAM_LEADERS),
            },
        );
    }
    let ids: std::collections::HashSet<&str> =
        games.iter().map(|game| game.game_id.as_str()).collect();
    let today = built_at
        .get(..10)
        .and_then(|text| text.parse::<Date>().ok());
    let missing: Vec<&Played> = played
        .iter()
        .filter(|game| !ids.contains(game.id.as_str()))
        .filter(|game| {
            today.is_some_and(|today| days(today) - days(game.gameday) >= BEHIND_AFTER_DAYS)
        })
        .collect();
    let behind = missing.iter().map(|game| game.gameday).min().map(|day| {
        format!(
            "nflverse hasn't added {} played {} from {} on yet, so these numbers are behind.",
            missing.len(),
            if missing.len() == 1 { "game" } else { "games" },
            crate::standings::day_name(day)
        )
    });
    Ok(Stats {
        format: FORMAT,
        season,
        built_at: built_at.to_string(),
        source: Source {
            name: "nflverse stats_team and stats_player",
            license: "CC-BY-4.0",
            updated,
            through_week: games.iter().map(|game| game.week).max(),
        },
        unavailable: None,
        behind,
        teams,
        league_leaders: boards(&players, None, LEAGUE_LEADERS),
    })
}

/// The port when the files couldn't be read.
pub fn unavailable(season: u16, built_at: &str, why: &str) -> Stats {
    Stats {
        format: FORMAT,
        season,
        built_at: built_at.to_string(),
        source: Source {
            name: "nflverse stats_team and stats_player",
            license: "CC-BY-4.0",
            updated: None,
            through_week: None,
        },
        unavailable: Some(why.to_string()),
        behind: None,
        teams: BTreeMap::new(),
        league_leaders: BTreeMap::new(),
    }
}

/// Every board for `team`, or the league's when `None`, by category.
fn boards(
    players: &[PlayerSeason],
    team: Option<&str>,
    count: usize,
) -> BTreeMap<String, Vec<PlayerSeason>> {
    Category::ALL
        .into_iter()
        .map(|category| {
            let key = serde_json::to_value(category)
                .ok()
                .and_then(|value| value.as_str().map(str::to_string))
                .unwrap_or_default();
            let board = leaders(players, category, team, count)
                .into_iter()
                .cloned()
                .collect();
            (key, board)
        })
        .collect()
}

/// A played game of the schedule, with what the stats need.
pub struct Played {
    id: String,
    gameday: Date,
    away: String,
    away_score: u16,
    home_score: u16,
}

pub fn played_games(season: &Season<'_>) -> Vec<Played> {
    season
        .games()
        .iter()
        .filter_map(|game| {
            let score = game.score?;
            Some(Played {
                id: game.id.clone(),
                gameday: game.gameday,
                away: game.away_team.clone(),
                away_score: score.away,
                home_score: score.home,
            })
        })
        .collect()
}

/// A game id to its away team and final score, away first.
pub type Scores = HashMap<String, (String, u16, u16)>;

pub fn scores(played: &[Played]) -> Scores {
    played
        .iter()
        .map(|game| {
            (
                game.id.clone(),
                (game.away.clone(), game.away_score, game.home_score),
            )
        })
        .collect()
}

/// `team`'s season stats, each with its rank.
pub fn ranked(seasons: &BTreeMap<String, TeamSeason>, team: &str) -> Vec<Ranked> {
    MEASURES
        .iter()
        .filter_map(|measure| {
            rank(seasons, team, measure).map(|(value, rank)| Ranked {
                stat: measure.label,
                value: (value * 10.0).round() / 10.0,
                rank,
                of: seasons.len(),
            })
        })
        .collect()
}

/// `game` as its team's page shows it, beside the `opponent`'s side of it.
pub fn game_of(game: &TeamGame, opponent: Option<&TeamGame>, scores: &Scores) -> LastGame {
    LastGame {
        season_type: game.season_type.clone(),
        week: game.week,
        game_id: game.game_id.clone(),
        opponent: game.opponent.clone(),
        result: scores
            .get(&game.game_id)
            .map(|(away, away_score, home_score)| {
                let (us, them) = if *away == game.team {
                    (away_score, home_score)
                } else {
                    (home_score, away_score)
                };
                let mark = match us.cmp(them) {
                    std::cmp::Ordering::Greater => "W",
                    std::cmp::Ordering::Less => "L",
                    std::cmp::Ordering::Equal => "T",
                };
                format!("{mark} {us}-{them}")
            }),
        own: game.line,
        opponent_line: opponent.map(|game| game.line),
    }
}

/// The season a date falls in: games in January and February belong to
/// the year before.
fn season_of(rfc3339: &str) -> u16 {
    match rfc3339.get(..10).and_then(|text| text.parse::<Date>().ok()) {
        Some(date) if date.month <= 2 => date.year - 1,
        Some(date) => date.year,
        None => 2026,
    }
}

/// Days since 1970-01-01 (Howard Hinnant's algorithm).
fn days(date: Date) -> i64 {
    let (year, month, day) = (
        i64::from(date.year),
        i64::from(date.month),
        i64::from(date.day),
    );
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let yoe = year - era * 400;
    let doy = (153 * (month + if month > 2 { -3 } else { 9 }) + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// An HTTP date ("Mon, 14 Dec 2026 01:02:13 GMT") as RFC 3339 UTC.
fn http_date(text: &str) -> Option<String> {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let parts: Vec<&str> = text.split_whitespace().collect();
    let [_, day, month, year, time, "GMT"] = parts.as_slice() else {
        return None;
    };
    let month = MONTHS.iter().position(|name| name == month)? + 1;
    let day: u8 = day.parse().ok()?;
    let year: u16 = year.parse().ok()?;
    (time.len() == 8).then(|| format!("{year:04}-{month:02}-{day:02}T{time}Z"))
}

#[cfg(test)]
pub(crate) mod tests;
