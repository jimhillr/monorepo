//! `bear_down stale`: is the live guide out of date? The game-day workflow
//! runs this before each hourly rebuild and skips the rebuild, about 20
//! minutes of CI, when it would change nothing (Jim, 2026-12-06: "lets not
//! spend too many ci minutes rebuilding things that have no diff").
//!
//! A guide lists the week's games that had no final score when it was
//! built, and a game in progress changes nothing in it: only a final does.
//! So the live guide is stale exactly when nflverse now has a final for a
//! game it still lists, or when it lists no game although some are left.
//!
//! `bear_down stale --live <rooting.json path or URL> [--games <path or
//! URL>]` prints `rebuild=true` or `rebuild=false` on stdout, in the form
//! `$GITHUB_OUTPUT` takes, and the reason on stderr. A live guide it can't
//! read counts as stale, so a broken site is rebuilt rather than left.

use anyhow::{Context, bail};
use bear_down_core::Schedule;

/// The `stale` subcommand's options.
#[derive(Debug, PartialEq)]
pub struct Args {
    /// A local path or an http(s) URL for the live `rooting.json`.
    live: String,
    /// A local path or an http(s) URL for `games.csv`.
    games: String,
}

/// Whether to rebuild, and why.
#[derive(Debug, PartialEq)]
pub struct Verdict {
    pub rebuild: bool,
    pub reason: String,
}

impl Verdict {
    fn rebuild(reason: String) -> Self {
        Verdict {
            rebuild: true,
            reason,
        }
    }
}

pub fn parse_args(args: impl IntoIterator<Item = String>) -> anyhow::Result<Args> {
    let (mut live, mut games) = (None, None);
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        let mut value = || args.next().with_context(|| format!("{arg} needs a value"));
        match arg.as_str() {
            "--live" => live = Some(value()?),
            "--games" => games = Some(value()?),
            other => bail!(
                "unknown argument {other:?}\nusage: bear_down stale --live <rooting.json path or URL> [--games <path or URL>]"
            ),
        }
    }
    Ok(Args {
        live: live.context("bear_down stale needs --live <rooting.json path or URL>")?,
        games: games.unwrap_or_else(|| crate::GAMES_URL.to_string()),
    })
}

/// Prints `rebuild=true` or `rebuild=false`. Fails only when the results
/// file can't be read, since a rebuild would fail on it too.
pub fn run(args: &Args) -> anyhow::Result<()> {
    let schedule = Schedule::parse(&crate::read_games(&args.games)?)?;
    let verdict = match crate::read_games(&args.live) {
        Ok(live) => verdict(&schedule, &live),
        Err(error) => Verdict::rebuild(format!("the live guide couldn't be read: {error:#}")),
    };
    eprintln!("bear_down: {}", verdict.reason);
    println!("rebuild={}", verdict.rebuild);
    Ok(())
}

/// Compares the live guide's text with the results in `schedule`.
pub fn verdict(schedule: &Schedule, live: &str) -> Verdict {
    let Some(listed) = listed_games(live) else {
        return Verdict::rebuild("the live guide isn't a guide we can read".to_string());
    };
    let finished: Vec<&str> = listed
        .iter()
        .filter(|id| {
            schedule
                .games()
                .iter()
                .any(|game| game.id == **id && game.is_played())
        })
        .map(String::as_str)
        .collect();
    if !finished.is_empty() {
        return Verdict::rebuild(format!(
            "the live guide still lists {} with a final score: {}",
            if finished.len() == 1 {
                "a game"
            } else {
                "games"
            },
            finished.join(", ")
        ));
    }
    let left = schedule
        .latest_season()
        .and_then(|season| season.current_week())
        .map_or(0, |week| week.remaining().count());
    if listed.is_empty() && left > 0 {
        return Verdict::rebuild(format!(
            "the live guide lists no games, but {left} are left this week"
        ));
    }
    Verdict {
        rebuild: false,
        reason: format!(
            "no game the live guide lists ({}) has a final score yet",
            listed.len()
        ),
    }
}

/// The ids of the games a guide lists, or `None` when the text isn't a
/// guide. Reads only `games[].id`, so a guide from an older or newer build
/// still counts.
fn listed_games(live: &str) -> Option<Vec<String>> {
    let guide: serde_json::Value = serde_json::from_str(live).ok()?;
    guide
        .get("games")?
        .as_array()?
        .iter()
        .map(|game| game.get("id")?.as_str().map(String::from))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEADER: &str = "game_id,season,game_type,week,gameday,weekday,gametime,away_team,away_score,home_team,home_score,location,result,total,overtime,old_game_id,gsis,nfl_detail_id,pfr,pff,espn,ftn,away_rest,home_rest,away_moneyline,home_moneyline,spread_line,away_spread_odds,home_spread_odds,total_line,under_odds,over_odds,div_game,roof,surface,temp,wind,away_qb_id,home_qb_id,away_qb_name,home_qb_name,away_coach,home_coach,referee,stadium_id,stadium";

    /// A week 13 with Thursday's game final, and `jax_chi` as the Bears'
    /// score columns: `",,"` while unplayed, `"17,24"`-style once final.
    fn schedule(jax_chi: (&str, &str)) -> Schedule {
        let row = |id: &str, day: &str, away: [&str; 2], home: [&str; 2]| {
            let mut cols = vec![""; HEADER.split(',').count()];
            let head = [
                id, "2026", "REG", "13", day, "Sunday", "13:00", away[0], away[1], home[0],
                home[1], "Home",
            ];
            cols[..head.len()].copy_from_slice(&head);
            cols[32] = "0"; // div_game
            cols.join(",") + "\n"
        };
        let csv = format!(
            "{HEADER}\n{}{}{}",
            row("2026_13_KC_LA", "2026-12-03", ["KC", "17"], ["LA", "10"]),
            row(
                "2026_13_JAX_CHI",
                "2026-12-06",
                ["JAX", jax_chi.0],
                ["CHI", jax_chi.1]
            ),
            row("2026_13_DAL_SEA", "2026-12-07", ["DAL", ""], ["SEA", ""]),
        );
        match Schedule::parse(&csv) {
            Ok(schedule) => schedule,
            Err(error) => panic!("the test schedule should parse: {error}"),
        }
    }

    const LIVE: &str = r#"{"week":13,"games":[{"id":"2026_13_JAX_CHI"},{"id":"2026_13_DAL_SEA"}]}"#;

    #[test]
    fn nothing_new_means_no_rebuild() {
        let verdict = verdict(&schedule(("", "")), LIVE);
        assert!(!verdict.rebuild, "{}", verdict.reason);
    }

    #[test]
    fn a_final_for_a_listed_game_means_a_rebuild() {
        let verdict = verdict(&schedule(("13", "27")), LIVE);
        assert!(verdict.rebuild);
        assert!(
            verdict.reason.contains("2026_13_JAX_CHI"),
            "{}",
            verdict.reason
        );
        assert!(!verdict.reason.contains("DAL_SEA"), "{}", verdict.reason);
    }

    #[test]
    fn an_empty_guide_with_games_left_means_a_rebuild() {
        assert!(verdict(&schedule(("", "")), r#"{"games":[]}"#).rebuild);
    }

    #[test]
    fn a_guide_we_cannot_read_means_a_rebuild() {
        for live in [
            "",
            "<html>not found</html>",
            r#"{"week":13}"#,
            r#"{"games":[{}]}"#,
        ] {
            assert!(verdict(&schedule(("", "")), live).rebuild, "{live:?}");
        }
    }

    #[test]
    fn the_committed_sample_guide_can_be_read() {
        let sample = include_str!("../../web/public/rooting.json");
        assert!(listed_games(sample).is_some_and(|games| !games.is_empty()));
    }

    #[test]
    fn arguments() {
        let args = |list: &[&str]| parse_args(list.iter().map(ToString::to_string));
        let Ok(parsed) = args(&["--live", "live.json"]) else {
            panic!("--live alone is enough");
        };
        assert_eq!(parsed.live, "live.json");
        assert_eq!(parsed.games, crate::GAMES_URL);
        assert!(args(&[]).is_err(), "--live is required");
        assert!(args(&["--live"]).is_err());
        assert!(args(&["--nope", "x"]).is_err());
    }
}
