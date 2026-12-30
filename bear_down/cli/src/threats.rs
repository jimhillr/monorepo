//! `bear_down threats`: a row for each rival of a team, the biggest first:
//! what the rival's wins from here on cost the team, in points of title
//! chance (`bear_down_clinch::swing::rows`,
//! [the plan](../../docs/plans/2026-12-biggest-threats.md)).
//!
//! It is for checking the rows while the list is being built, and prints
//! on what its numbers rest before the numbers. No page reads them.
//!
//! Usage: `bear_down threats --team <team> [--games <path or URL>]
//! [--week <n>]`. Without `--week`, the week being played.

use anyhow::{Context as _, bail};
use bear_down_clinch::curve::{YEARLY, Yearly};
use bear_down_clinch::swing::{Kind, LINES, Row, Rows, rows};
use bear_down_core::Team;

const USAGE: &str = "usage: bear_down threats --team <team> [--games <path or URL>] [--week <n>]";

/// The `threats` command's options.
#[derive(Debug, PartialEq)]
pub struct Args {
    team: Team,
    games: String,
    week: Option<u8>,
}

pub fn parse_args(args: impl IntoIterator<Item = String>) -> anyhow::Result<Args> {
    let mut team = None;
    let mut games = crate::GAMES_URL.to_string();
    let mut week = None;
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        let mut value = || args.next().with_context(|| format!("{arg} needs a value"));
        match arg.as_str() {
            "--games" => games = value()?,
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
    let team = team.with_context(|| format!("--team is needed\n{USAGE}"))?;
    Ok(Args { team, games, week })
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
    let last = schedule.season(year - 1);
    let found = rows(&season, last.as_ref(), &yearly, args.team)?;
    print!("{}", render(&found));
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
        assert_eq!(parsed.team, Team::BEARS);
        assert_eq!((parsed.games.as_str(), parsed.week), ("games.csv", Some(3)));
        assert_eq!(args(&["--team", "CHI"])?.week, None);
        assert!(args(&[]).is_err());
        assert!(args(&["--team", "XYZ"]).is_err());
        assert!(args(&["--team", "CHI", "--week", "one"]).is_err());
        assert!(args(&["--team", "CHI", "--odds"]).is_err());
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
