//! `bear_down stale`: is the live guide out of date? The game-day workflow
//! runs this before each hourly rebuild and skips the rebuild, about 20
//! minutes of CI, when it would change nothing (Jim, 2026-12-06: "lets not
//! spend too many ci minutes rebuilding things that have no diff").
//!
//! Every guide names the inputs it was built from in one key
//! (`crate::inputs`, decision 0019 point 1): the schedule with its finals
//! and lines, the model version, the simulator's source and the
//! simulation count. The live guide is stale exactly when that key differs
//! from the key the inputs make now, when it has no key (a build from
//! before the key), or when it lists no game although some are left this
//! week. So a run with no new final and a deploy that changes only the web
//! crate both find nothing to compute.
//!
//! With `--current`, the computation D1 holds as current (decision 0019
//! point 1) must match too: a run whose D1 write failed is redone even when
//! the site went live. It takes what `wrangler d1 execute --json` printed
//! for `bear_down_core::odds::READ_CURRENT_SQL`; an answer that can't be
//! read, or no current key, counts as stale.
//!
//! While `games.csv` has lost most of the week's betting lines
//! (`crate::schedule::lines_lost`) and D1 has odds, nothing is rebuilt
//! either: those odds stay until the lines are back (decision 0022).
//!
//! `bear_down stale --live <rooting.json path or URL> [--games <path or
//! URL>] [--current <wrangler json path or URL>]` prints `rebuild=true` or `rebuild=false` on stdout, in the form
//! `$GITHUB_OUTPUT` takes, and the reason on stderr. A live guide it can't
//! read counts as stale, so a broken site is rebuilt rather than left.

use anyhow::{Context, bail};
use bear_down_core::Schedule;

/// The `stale` subcommand's options.
#[derive(Debug, PartialEq)]
pub struct Args {
    /// A local path or an http(s) URL for the live `rooting.json`.
    live: Option<String>,
    /// A local path or an http(s) URL for `games.csv`.
    games: String,
    /// A local path or an http(s) URL for D1's current key, as `wrangler`
    /// printed it.
    current: Option<String>,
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
    let (mut live, mut games, mut current) = (None, None, None);
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        let mut value = || args.next().with_context(|| format!("{arg} needs a value"));
        match arg.as_str() {
            "--live" => live = Some(value()?),
            "--games" => games = Some(value()?),
            "--current" => current = Some(value()?),
            other => bail!(
                "unknown argument {other:?}\nusage: bear_down stale [--live <rooting.json path or URL>] [--games <path or URL>] [--current <wrangler json path or URL>]"
            ),
        }
    }
    if live.is_none() && current.is_none() {
        bail!(
            "bear_down stale needs --live <rooting.json path or URL> or --current <wrangler json path or URL>"
        );
    }
    Ok(Args {
        live,
        games: games.unwrap_or_else(|| crate::GAMES_URL.to_string()),
        current,
    })
}

/// Prints `rebuild=true` or `rebuild=false`. Fails only when the results
/// file can't be read, since a rebuild would fail on it too.
pub fn run(args: &Args) -> anyhow::Result<()> {
    let schedule = crate::schedule::parse(&crate::read_games(&args.games)?)?;
    let verdict = match &args.live {
        Some(live_source) => match crate::read_games(live_source) {
            Ok(live) => verdict(&schedule, &live),
            Err(error) => Verdict::rebuild(format!("the live guide couldn't be read: {error:#}")),
        },
        None => Verdict {
            rebuild: false,
            reason: "D1's current odds are current".to_string(),
        },
    };
    let verdict = match &args.current {
        None => verdict,
        Some(source) => {
            let current = crate::read_games(source)
                .map_err(|error| format!("{error:#}"))
                .and_then(|text| bear_down_core::odds::current_from_d1(&text));
            let kept = matches!(current, Ok(Some(_)));
            let verdict = with_d1(&schedule, verdict, current);
            hold(verdict, kept, crate::schedule::lines_lost(&schedule))
        }
    };
    eprintln!("bear_down: {}", verdict.reason);
    println!("rebuild={}", verdict.rebuild);
    Ok(())
}

/// Compares the live guide's inputs key with the key `schedule` and this
/// build of the simulator make now (decision 0019 point 1).
pub fn verdict(schedule: &Schedule, live: &str) -> Verdict {
    let Some(guide) = LiveGuide::read(live) else {
        return Verdict::rebuild("the live guide isn't a guide we can read".to_string());
    };
    let now = crate::inputs::key(schedule, None);
    match guide.inputs.as_deref() {
        None => return Verdict::rebuild("the live guide names no inputs key".to_string()),
        Some(key) if key != now => {
            return Verdict::rebuild(format!(
                "the inputs changed: the live guide was built from {key}, they make {now} now"
            ));
        }
        Some(_) => {}
    }
    let left = schedule
        .latest_season()
        .and_then(|season| season.current_week())
        .map_or(0, |week| week.remaining().count());
    if guide.games.is_empty() && left > 0 {
        return Verdict::rebuild(format!(
            "the live guide lists no games, but {left} are left this week"
        ));
    }
    Verdict {
        rebuild: false,
        reason: format!("the live guide's inputs key {now} is current"),
    }
}

/// `verdict` with D1's current key: stale too when D1 names another key,
/// none, or can't be read.
pub fn with_d1(
    schedule: &Schedule,
    verdict: Verdict,
    current: Result<Option<String>, String>,
) -> Verdict {
    if verdict.rebuild {
        return verdict;
    }
    let now = crate::inputs::key(schedule, None);
    match current {
        Ok(Some(key)) if key == now => Verdict {
            rebuild: false,
            reason: format!("{}, in D1 too", verdict.reason),
        },
        Ok(Some(key)) => Verdict::rebuild(format!(
            "D1's current odds are from {key}, the inputs make {now} now"
        )),
        Ok(None) => Verdict::rebuild("D1 holds no current odds".to_string()),
        Err(error) => Verdict::rebuild(format!("D1's current key couldn't be read: {error}")),
    }
}

/// `verdict`, but no rebuild while `games.csv` has lost its betting lines
/// (`lost` says how many) and D1 has odds to keep (`kept`): the next run
/// finds the lines back.
fn hold(verdict: Verdict, kept: bool, lost: Option<String>) -> Verdict {
    match lost {
        Some(reason) if verdict.rebuild && kept => Verdict {
            rebuild: false,
            reason: format!("{reason}; keeping D1's current odds until they are back"),
        },
        _ => verdict,
    }
}

/// What `stale` reads of a live guide.
struct LiveGuide {
    /// Its inputs key, if it has one.
    inputs: Option<String>,
    /// The ids of the games it lists.
    games: Vec<String>,
}

impl LiveGuide {
    /// `None` when the text isn't a guide. Reads only `inputs` and
    /// `games[].id`, so a guide from an older or newer build still counts.
    fn read(live: &str) -> Option<Self> {
        let guide: serde_json::Value = serde_json::from_str(live).ok()?;
        let games = guide
            .get("games")?
            .as_array()?
            .iter()
            .map(|game| game.get("id")?.as_str().map(String::from))
            .collect::<Option<_>>()?;
        let inputs = guide
            .get("inputs")
            .and_then(serde_json::Value::as_str)
            .map(String::from);
        Some(LiveGuide { inputs, games })
    }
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

    /// A live guide listing the Bears' and Dallas's games, built from
    /// `built_from` (no key when `None`).
    fn live(built_from: Option<&Schedule>) -> String {
        let inputs = built_from.map_or(String::new(), |schedule| {
            format!(r#""inputs":"{}","#, crate::inputs::key(schedule, None))
        });
        format!(
            r#"{{"week":13,{inputs}"games":[{{"id":"2026_13_JAX_CHI"}},{{"id":"2026_13_DAL_SEA"}}]}}"#
        )
    }

    #[test]
    fn nothing_new_means_no_rebuild() {
        let now = schedule(("", ""));
        let verdict = verdict(&now, &live(Some(&now)));
        assert!(!verdict.rebuild, "{}", verdict.reason);
    }

    #[test]
    fn a_new_final_means_a_rebuild() {
        let verdict = verdict(&schedule(("13", "27")), &live(Some(&schedule(("", "")))));
        assert!(verdict.rebuild);
        assert!(
            verdict.reason.contains("inputs changed"),
            "{}",
            verdict.reason
        );
    }

    #[test]
    fn a_corrected_score_means_a_rebuild() {
        let verdict = verdict(
            &schedule(("13", "24")),
            &live(Some(&schedule(("13", "27")))),
        );
        assert!(verdict.rebuild, "{}", verdict.reason);
    }

    #[test]
    fn a_guide_without_a_key_means_a_rebuild() {
        let verdict = verdict(&schedule(("", "")), &live(None));
        assert!(verdict.rebuild);
        assert!(
            verdict.reason.contains("no inputs key"),
            "{}",
            verdict.reason
        );
    }

    #[test]
    fn an_empty_guide_with_games_left_means_a_rebuild() {
        let now = schedule(("", ""));
        let empty = format!(
            r#"{{"inputs":"{}","games":[]}}"#,
            crate::inputs::key(&now, None)
        );
        let verdict = verdict(&now, &empty);
        assert!(verdict.rebuild);
        assert!(verdict.reason.contains("no games"), "{}", verdict.reason);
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
        assert!(LiveGuide::read(sample).is_some_and(|guide| !guide.games.is_empty()));
    }

    #[test]
    fn d1_must_hold_the_same_key() {
        let now = schedule(("", ""));
        let key = crate::inputs::key(&now, None);
        let current = |answer: Result<Option<String>, String>| {
            with_d1(&now, verdict(&now, &live(Some(&now))), answer)
        };
        let same = current(Ok(Some(key)));
        assert!(!same.rebuild, "{}", same.reason);
        let behind = current(Ok(Some("old".into())));
        assert!(behind.rebuild);
        assert!(
            behind.reason.contains("D1's current odds"),
            "{}",
            behind.reason
        );
        assert!(current(Ok(None)).rebuild);
        assert!(current(Err("no token".into())).rebuild);
        // A stale site stays stale whatever D1 says.
        let site_behind = verdict(&schedule(("13", "27")), &live(Some(&now)));
        let new = crate::inputs::key(&schedule(("13", "27")), None);
        assert!(with_d1(&schedule(("13", "27")), site_behind, Ok(Some(new))).rebuild);
    }

    #[test]
    fn a_file_without_lines_keeps_d1s_odds() {
        let stale = || Verdict::rebuild("the inputs changed".to_string());
        let lost = || Some("no lines".to_string());
        assert!(!hold(stale(), true, lost()).rebuild);
        // Nothing to keep, or nothing lost: as before.
        assert!(hold(stale(), false, lost()).rebuild);
        assert!(hold(stale(), true, None).rebuild);
    }

    #[test]
    fn arguments() {
        let args = |list: &[&str]| parse_args(list.iter().map(ToString::to_string));
        let Ok(parsed) = args(&["--live", "live.json"]) else {
            panic!("--live alone is enough");
        };
        assert_eq!(parsed.live.as_deref(), Some("live.json"));
        assert_eq!(parsed.games, crate::GAMES_URL);
        assert_eq!(parsed.current, None);
        let Ok(parsed) = args(&["--live", "live.json", "--current", "d1.json"]) else {
            panic!("--current takes a path");
        };
        assert_eq!(parsed.current.as_deref(), Some("d1.json"));
        let Ok(parsed) = args(&["--current", "d1.json"]) else {
            panic!("--current alone is enough");
        };
        assert_eq!(parsed.live, None);
        assert_eq!(parsed.current.as_deref(), Some("d1.json"));
        assert!(args(&[]).is_err(), "--live or --current is required");
        assert!(args(&["--live"]).is_err());
        assert!(args(&["--nope", "x"]).is_err());
    }
}
