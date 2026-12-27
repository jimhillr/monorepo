//! `bear_down curve`: fits how often a team wins, given the two records and
//! who is at home, and writes the yearly file that the proofs read
//! (decision 0027, point 3; `bear_down_clinch::curve`).
//!
//! It uses the last 25 finished seasons in nflverse's `games.csv`. It writes
//! the games it used next to the curve, so anyone can fit it again without a
//! download, and a test does. When to run it:
//! `docs/runbooks/yearly-curve.md`.
//!
//! Usage: `bear_down curve [--games <path or URL>] [--out <dir>]`, run from
//! the `bear_down` folder.

use std::path::Path;

use anyhow::{Context as _, bail};
use bear_down_clinch::curve::{
    Counts, Curve, HomeRange, Opening, Seasons, WholeSeason, Yearly, logistic,
};
use bear_down_core::Outcome;

use before::Before;
use fit::Sample;
use games::Played;

mod before;
mod fit;
mod games;
mod render;
#[cfg(test)]
mod tests;

/// How many finished seasons the curve is fitted to (Jim, 2026-12-27).
const SEASONS: u16 = 25;
/// The seasons the home range also looks at alone.
const RECENT: u16 = 5;
/// The first week whose records say enough for the late curve.
const LATE: u8 = 10;
/// How last season's record counts (Jim, 2026-12-27: week 1 starts from it,
/// toned down). Fitted on earlier seasons only, no other pair in the tests'
/// grid predicts the next season clearly better.
const LAST_SEASON: Opening = Opening {
    games: 10.0,
    kept: 0.4,
};
/// Standard errors on either side of a 95% range.
const NINETY_FIVE: f64 = 1.96;

const DEFAULT_OUT: &str = "data/yearly-curve";

/// The `curve` command's options.
#[derive(Debug, PartialEq)]
pub struct Args {
    games: String,
    out: String,
}

pub fn parse_args(args: impl IntoIterator<Item = String>) -> anyhow::Result<Args> {
    let mut parsed = Args {
        games: crate::GAMES_URL.to_string(),
        out: DEFAULT_OUT.to_string(),
    };
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        let mut value = || args.next().with_context(|| format!("{arg} needs a value"));
        match arg.as_str() {
            "--games" => parsed.games = value()?,
            "--out" => parsed.out = value()?,
            other => bail!(
                "unknown argument {other:?}\nusage: bear_down curve [--games <path or URL>] [--out <dir>]"
            ),
        }
    }
    Ok(parsed)
}

pub fn run(args: &Args) -> anyhow::Result<()> {
    eprintln!("bear_down: reading {}", args.games);
    let files = build(&crate::read_games(&args.games)?)?;
    let dir = Path::new(&args.out);
    std::fs::create_dir_all(dir).with_context(|| format!("couldn't create {}", args.out))?;
    for (name, text) in [("games.csv", &files.games), ("curve.toml", &files.curve)] {
        let path = dir.join(name);
        std::fs::write(&path, text)
            .with_context(|| format!("couldn't write {}", path.display()))?;
        eprintln!("bear_down: wrote {}", path.display());
    }
    Ok(())
}

/// The two files, as text.
#[derive(Debug, PartialEq)]
struct Files {
    games: String,
    curve: String,
}

/// Fits the curves to the last finished seasons in `csv`.
fn build(csv: &str) -> anyhow::Result<Files> {
    let games = games::last_finished(games::read(csv)?, SEASONS)?;
    let yearly = fit_all(&games)?;
    Ok(Files {
        games: games::write(&games),
        curve: render::render(&yearly),
    })
}

/// Every number in the file. The first season in `games` only gives the
/// next one its starting records.
fn fit_all(games: &[Played]) -> anyhow::Result<Yearly> {
    let before = before::each(games);
    let (Some(first), Some(last)) = (before.first(), before.last()) else {
        bail!("no games to fit");
    };
    let seasons = Seasons {
        from: first.game.season,
        to: last.game.season,
    };
    let recent = seasons.to.saturating_sub(RECENT - 1);
    let late = fit::fit(&samples(&before, late_gap))?;
    let late_last_five = fit::fit(&samples(&before, |game| {
        late_gap(game).filter(|_| game.game.season >= recent)
    }))?;
    let whole = fit::fit(&samples(&before, |game| {
        Some(opened_gap(LAST_SEASON, game))
    }))?;
    Ok(Yearly {
        seasons,
        counts: counts(&before)?,
        home_range: home_range(&[late, late_last_five]),
        late,
        late_last_five,
        whole_season: WholeSeason {
            opening: LAST_SEASON,
            curve: whole,
        },
    })
}

/// The decided games that weren't at a neutral site and that `gap` keeps.
fn samples(before: &[Before<'_>], gap: impl Fn(&Before<'_>) -> Option<f64>) -> Vec<Sample> {
    before
        .iter()
        .filter(|before| !before.game.neutral && before.game.outcome() != Outcome::Tie)
        .filter_map(|before| {
            Some(Sample {
                gap: gap(before)?,
                home_won: before.game.outcome() == Outcome::HomeWin,
            })
        })
        .collect()
}

/// The gap between the two win percentages, from week 10 on.
fn late_gap(before: &Before<'_>) -> Option<f64> {
    (before.game.week >= LATE).then(|| before.home.now.pct() - before.away.now.pct())
}

/// The gap with the starting record counted in, in any week.
fn opened_gap(opening: Opening, before: &Before<'_>) -> f64 {
    opening.rating(before.home) - opening.rating(before.away)
}

fn counts(before: &[Before<'_>]) -> anyhow::Result<Counts> {
    let count = |keep: fn(&Played) -> bool| {
        u32::try_from(before.iter().filter(|before| keep(before.game)).count())
    };
    Ok(Counts {
        played: count(|_| true)?,
        ties: count(|game| game.outcome() == Outcome::Tie)?,
        neutral: count(|game| game.neutral && game.outcome() != Outcome::Tie)?,
    })
}

/// How often the home team wins between even teams: from the lowest end of
/// the curves' 95% ranges to the highest.
fn home_range(curves: &[Curve]) -> HomeRange {
    let end = |sign: f64| {
        curves.iter().map(move |curve| {
            logistic(curve.home_edge + sign * NINETY_FIVE * curve.home_edge_error)
        })
    };
    HomeRange {
        low: end(-1.0).fold(1.0, f64::min),
        high: end(1.0).fold(0.0, f64::max),
    }
}
