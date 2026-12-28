//! `bear_down swings`: what each game of a week does to every team's seeds,
//! in any week before the last four (`bear_down_clinch::swing`).
//!
//! It is for checking the method while it is being built, and prints on
//! what its numbers rest before the numbers. No page reads them.
//!
//! Usage: `bear_down swings [--games <path or URL>] [--week <n>]`. Without
//! `--week`, the week being played.

use anyhow::{Context as _, bail};
use bear_down_clinch::curve::{YEARLY, Yearly};
use bear_down_clinch::swing::{Swings, swings};

/// The `swings` command's options.
#[derive(Debug, PartialEq)]
pub struct Args {
    games: String,
    week: Option<u8>,
}

pub fn parse_args(args: impl IntoIterator<Item = String>) -> anyhow::Result<Args> {
    let mut parsed = Args {
        games: crate::GAMES_URL.to_string(),
        week: None,
    };
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        let mut value = || args.next().with_context(|| format!("{arg} needs a value"));
        match arg.as_str() {
            "--games" => parsed.games = value()?,
            "--week" => {
                let text = value()?;
                parsed.week = Some(
                    text.parse()
                        .with_context(|| format!("--week {text:?} is not a week number"))?,
                );
            }
            other => bail!(
                "unknown argument {other:?}\nusage: bear_down swings [--games <path or URL>] [--week <n>]"
            ),
        }
    }
    Ok(parsed)
}

pub fn run(args: &Args) -> anyhow::Result<()> {
    let csv = crate::read_games(&args.games)?;
    let mut schedule = crate::schedule::parse(&csv)?;
    let yearly = Yearly::parse(YEARLY).context("the yearly win chances")?;
    let year = yearly.seasons.to + 1;
    if let Some(week) = args.week {
        schedule = schedule.as_of(year, week)?;
    }
    let season = schedule
        .season(year)
        .with_context(|| format!("no {year} season"))?;
    let found = swings(&season, schedule.season(year - 1).as_ref(), &yearly)?;
    print!("{}", render(&found));
    Ok(())
}

/// The basis, then a line for each team and game: percentage points for the
/// 1 seed to the 7 seed, home win less away win.
fn render(found: &Swings) -> String {
    let mut text = format!(
        "{}\n\nWeek {}: percentage points for seeds 1 to 7, home win less away win\n",
        found.basis, found.week
    );
    for swing in &found.games {
        let points: Vec<String> = swing
            .seeds
            .iter()
            .map(|chance| format!("{:+8.3}", 100.0 * chance))
            .collect();
        text += &format!(
            "{:<4}{:>3} at {:<4}{}\n",
            swing.team.abbr(),
            swing.away.abbr(),
            swing.home.abbr(),
            points.join("")
        );
    }
    text
}

#[cfg(test)]
mod tests {
    use bear_down_clinch::swing::{BASIS, Swing};
    use bear_down_core::Team;

    use super::*;

    fn args(args: &[&str]) -> anyhow::Result<Args> {
        parse_args(args.iter().map(ToString::to_string))
    }

    #[test]
    fn options_are_read() -> anyhow::Result<()> {
        let parsed = args(&["--games", "games.csv", "--week", "3"])?;
        assert_eq!((parsed.games.as_str(), parsed.week), ("games.csv", Some(3)));
        assert_eq!(args(&[])?.week, None);
        assert!(args(&["--week", "one"]).is_err());
        assert!(args(&["--week"]).is_err());
        assert!(args(&["--odds"]).is_err());
        Ok(())
    }

    #[test]
    fn what_the_numbers_rest_on_comes_first() {
        let team = |abbr| Team::from_abbr(abbr).unwrap_or(Team::BEARS);
        let text = render(&Swings {
            week: 3,
            basis: BASIS,
            chances: std::collections::BTreeMap::default(),
            games: vec![Swing {
                team: Team::BEARS,
                game: "2026_03_DET_GB".to_string(),
                home: team("GB"),
                away: team("DET"),
                seeds: [0.012, -0.0305, 0.0, 0.0, 0.0, 0.0, 0.0],
            }],
        });
        assert!(text.starts_with("An estimate, not a proof"));
        assert!(text.contains("CHI DET at GB    +1.200  -3.050"), "{text}");
    }
}
