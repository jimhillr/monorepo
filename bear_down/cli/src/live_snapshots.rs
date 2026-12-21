//! `bear_down live-snapshots`: cuts nflverse play-by-play down to each
//! game's score at fixed points on the clock, the file the in-game win
//! chance is fitted and scored on (`core/fixtures/live-snapshots.csv`,
//! `bear_down_core::backtest::live_games`).
//!
//! Usage: `bear_down live-snapshots --out <path> <play_by_play_YYYY.csv>...`,
//! with nflverse's play-by-play files (CC-BY-4.0) unzipped from
//! `https://github.com/nflverse/nflverse-data/releases/tag/pbp`. Each
//! game gives one row per point in [`MARKS`]: the first play at or after
//! it that has a team with the ball, with the score before that play.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use anyhow::{Context as _, bail};

/// Seconds left in regulation at which each game is sampled.
pub const MARKS: [u32; 9] = [3000, 2400, 1800, 1200, 900, 600, 300, 120, 60];

const HEADER: &str = "game_id,seconds_left,home_margin,ball,spread,final_margin,nflverse";

/// The `live-snapshots` command's options.
#[derive(Debug, PartialEq)]
pub struct Args {
    out: String,
    plays: Vec<String>,
}

pub fn parse_args(args: impl IntoIterator<Item = String>) -> anyhow::Result<Args> {
    let mut out = None;
    let mut plays = Vec::new();
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--out" => out = Some(args.next().context("--out needs a value")?),
            flag if flag.starts_with("--") => bail!("unknown argument {flag:?}\n{}", usage()),
            _ => plays.push(arg),
        }
    }
    let out = out.with_context(usage)?;
    if plays.is_empty() {
        bail!("no play-by-play files\n{}", usage());
    }
    Ok(Args { out, plays })
}

fn usage() -> String {
    "usage: bear_down live-snapshots --out <path> <play_by_play_YYYY.csv>...".to_string()
}

pub fn run(args: &Args) -> anyhow::Result<()> {
    let mut text = HEADER.to_string() + "\n";
    let mut rows = 0;
    for path in &args.plays {
        let file = std::fs::read_to_string(path).with_context(|| format!("reading {path}"))?;
        for row in snapshots(&file).with_context(|| format!("reading {path}"))? {
            text += &row;
            text.push('\n');
            rows += 1;
        }
    }
    std::fs::write(&args.out, text).with_context(|| format!("writing {}", args.out))?;
    eprintln!("bear_down: wrote {rows} snapshots to {}", args.out);
    Ok(())
}

/// The columns read, by name.
struct Columns {
    game_id: usize,
    home_team: usize,
    posteam: usize,
    qtr: usize,
    seconds: usize,
    posteam_score: usize,
    defteam_score: usize,
    spread_line: usize,
    result: usize,
    vegas_home_wp: usize,
}

impl Columns {
    fn find(headers: &csv::StringRecord) -> anyhow::Result<Self> {
        let at = |name: &str| {
            headers
                .iter()
                .position(|header| header == name)
                .with_context(|| format!("no {name} column"))
        };
        Ok(Columns {
            game_id: at("game_id")?,
            home_team: at("home_team")?,
            posteam: at("posteam")?,
            qtr: at("qtr")?,
            seconds: at("game_seconds_remaining")?,
            posteam_score: at("posteam_score")?,
            defteam_score: at("defteam_score")?,
            spread_line: at("spread_line")?,
            result: at("result")?,
            vegas_home_wp: at("vegas_home_wp")?,
        })
    }
}

/// One play, as far as a snapshot needs it.
struct Play {
    seconds: u32,
    row: String,
}

/// The rows for every game in one play-by-play file, in game order.
fn snapshots(text: &str) -> anyhow::Result<Vec<String>> {
    let mut reader = csv::Reader::from_reader(text.as_bytes());
    let columns = Columns::find(reader.headers()?)?;
    let mut games: BTreeMap<String, Vec<Play>> = BTreeMap::new();
    for record in reader.records() {
        let record = record?;
        if let Some((game_id, play)) = play(&record, &columns) {
            games.entry(game_id).or_default().push(play);
        }
    }
    let mut rows = Vec::new();
    for plays in games.values() {
        let mut next = 0;
        for mark in MARKS {
            // Plays come in order, so the clock only runs down.
            while plays.get(next).is_some_and(|play| play.seconds > mark) {
                next += 1;
            }
            if let Some(play) = plays.get(next) {
                rows.push(play.row.clone());
            }
        }
    }
    rows.dedup();
    Ok(rows)
}

/// A regulation play with a team on the ball and every number the row
/// needs, as its game id and row.
fn play(record: &csv::StringRecord, columns: &Columns) -> Option<(String, Play)> {
    let field = |index: usize| {
        record
            .get(index)
            .filter(|value| !value.is_empty() && *value != "NA")
    };
    let number = |index: usize| field(index)?.parse::<f64>().ok();
    let game_id = field(columns.game_id)?;
    let posteam = field(columns.posteam)?;
    if number(columns.qtr)? > 4.0 {
        return None;
    }
    let seconds = number(columns.seconds)?;
    let ours = number(columns.posteam_score)?;
    let theirs = number(columns.defteam_score)?;
    let home = field(columns.home_team)? == posteam;
    let home_margin = if home { ours - theirs } else { theirs - ours };
    let spread = number(columns.spread_line)?;
    let final_margin = number(columns.result)?;
    let mut row = format!(
        "{game_id},{},{},{},{spread},{}",
        seconds.max(0.0).round(),
        home_margin.round(),
        if home { "H" } else { "A" },
        final_margin.round(),
    );
    row.push(',');
    if let Some(wp) = number(columns.vegas_home_wp) {
        let _ = write!(row, "{wp:.3}");
    }
    // The clock is whole seconds in nflverse's files.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let seconds = seconds.max(0.0).round() as u32;
    Some((game_id.to_string(), Play { seconds, row }))
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLAYS: &str = "\
game_id,home_team,posteam,qtr,game_seconds_remaining,posteam_score,defteam_score,spread_line,result,vegas_home_wp
2024_01_GB_CHI,CHI,,1,3600,NA,NA,3.5,7,0.6
2024_01_GB_CHI,CHI,GB,1,3600,0,0,3.5,7,0.61
2024_01_GB_CHI,CHI,GB,1,2990,7,0,3.5,7,0.45
2024_01_GB_CHI,CHI,CHI,2,2380,7,7,3.5,7,NA
2024_01_GB_CHI,CHI,CHI,4,50,21,14,3.5,7,0.99
2024_01_GB_CHI,CHI,CHI,5,500,21,21,3.5,7,0.5
";

    #[test]
    fn samples_the_first_play_past_each_mark() {
        let rows = snapshots(PLAYS).unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(
            rows,
            [
                "2024_01_GB_CHI,2990,-7,A,3.5,7,0.450",
                "2024_01_GB_CHI,2380,0,H,3.5,7,",
                "2024_01_GB_CHI,50,7,H,3.5,7,0.990",
            ]
        );
    }

    #[test]
    fn needs_an_out_path_and_files() {
        let args = |list: &[&str]| parse_args(list.iter().map(ToString::to_string));
        assert!(args(&["a.csv"]).is_err());
        assert!(args(&["--out", "x.csv"]).is_err());
        assert_eq!(
            args(&["--out", "x.csv", "a.csv"]).ok(),
            Some(Args {
                out: "x.csv".to_string(),
                plays: vec!["a.csv".to_string()],
            })
        );
    }
}
