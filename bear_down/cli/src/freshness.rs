//! `bear_down freshness`: writes `watch-freshness.json`, which says what in
//! the cheapest-way-to-watch data is out of date today (BEAR-013, phase 4
//! of `docs/plans/2026-12-cheapest-way-to-watch.md`). The release task
//! writes it into the site, and a `cd` eval for each list in it fails while
//! it is not empty, so the nightly deploy catches a price nobody
//! rechecked, a game nobody gave an outlet or a moved game. The format is in
//! `docs/watch-freshness-json.md`; change both together.
//!
//! `bear_down freshness [--out <path>] [--games <path or URL>]`.

use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, bail};
use bear_down_core::listen;
use bear_down_core::watch::{
    BROADCASTS_2026, DEALS, Freshness, MAX_PRICE_AGE_DAYS, Offer, Period, SERVICES, SeasonFile,
    freshness, from_day_number, parse_deals, parse_offers, stale_deals,
};
use bear_down_core::{Date, Season};
use serde::Serialize;

/// The file's format, for readers to check.
pub const FORMAT: &str = "bear-down-watch-freshness/1";

/// The `freshness` subcommand's options.
#[derive(Debug, PartialEq)]
pub struct Args {
    /// Where to write the file.
    out: String,
    /// A local path or an http(s) URL for `games.csv`.
    games: String,
}

/// The whole file.
#[derive(Debug, Serialize)]
pub struct File {
    pub format: &'static str,
    /// The UTC day it was checked on, `YYYY-MM-DD`.
    pub checked_on: String,
    pub season: u16,
    pub in_season: bool,
    pub max_price_age_days: i64,
    pub stale_offers: Vec<StaleOfferEntry>,
    /// Deals checked over 45 days ago or past their last day, oldest first.
    pub stale_deals: Vec<StaleDealEntry>,
    pub games_without_outlet: Vec<String>,
    pub kickoffs_to_check: Vec<String>,
}

/// One deal overdue for a check, or over and still listed.
#[derive(Debug, Serialize)]
pub struct StaleDealEntry {
    pub id: String,
    pub checked: String,
    pub age_days: i64,
    pub ended: bool,
}

/// One offer overdue for a price check.
#[derive(Debug, Serialize)]
pub struct StaleOfferEntry {
    pub id: String,
    pub checked: String,
    pub age_days: i64,
}

pub fn parse_args(args: impl IntoIterator<Item = String>) -> anyhow::Result<Args> {
    let mut parsed = Args {
        out: "watch-freshness.json".to_string(),
        games: crate::GAMES_URL.to_string(),
    };
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        let mut value = || args.next().with_context(|| format!("{arg} needs a value"));
        match arg.as_str() {
            "--out" => parsed.out = value()?,
            "--games" => parsed.games = value()?,
            other => bail!(
                "unknown argument {other:?}\nusage: bear_down freshness [--out <path>] [--games <path or URL>]"
            ),
        }
    }
    Ok(parsed)
}

/// Writes the file. It fails only when the data can't be read: an out of
/// date price is the evals' to report, not a reason to stop the deploy.
pub fn run(args: &Args) -> anyhow::Result<()> {
    let schedule = crate::schedule::parse(&crate::read_games(&args.games)?)?;
    let season = schedule.latest_season().context("games.csv has no games")?;
    let file = build(&season, today())?;
    eprintln!(
        "bear_down: {} offers and {} deals past {MAX_PRICE_AGE_DAYS} days or over, {} games without an outlet, {} kickoffs to check{}",
        file.stale_offers.len(),
        file.stale_deals.len(),
        file.games_without_outlet.len(),
        file.kickoffs_to_check.len(),
        if file.in_season {
            ""
        } else {
            " (out of season)"
        }
    );
    std::fs::write(&args.out, to_json(&file)?)
        .with_context(|| format!("couldn't write {}", args.out))?;
    eprintln!("bear_down: wrote {}", args.out);
    Ok(())
}

/// The file for `season` on `today`, from the committed data.
pub fn build(season: &Season, today: Date) -> anyhow::Result<File> {
    let file = SeasonFile::parse(BROADCASTS_2026).map_err(anyhow::Error::msg)?;
    let mut offers = parse_offers(SERVICES).map_err(anyhow::Error::msg)?;
    let deals = parse_deals(DEALS, &offers).map_err(anyhow::Error::msg)?;
    offers.push(nfl_plus());
    let Freshness {
        in_season,
        stale_offers,
        games_without_outlet,
        kickoffs_to_check,
    } = freshness(season, &file, &offers, today).map_err(anyhow::Error::msg)?;
    let deals_due = if in_season {
        stale_deals(&deals, today, MAX_PRICE_AGE_DAYS).map_err(anyhow::Error::msg)?
    } else {
        Vec::new()
    };
    Ok(File {
        format: FORMAT,
        checked_on: today.to_string(),
        season: season.year,
        in_season,
        max_price_age_days: MAX_PRICE_AGE_DAYS,
        stale_offers: stale_offers
            .into_iter()
            .map(|offer| StaleOfferEntry {
                id: offer.id,
                checked: offer.checked.to_string(),
                age_days: offer.age_days,
            })
            .collect(),
        stale_deals: deals_due
            .into_iter()
            .map(|deal| StaleDealEntry {
                id: deal.id,
                checked: deal.checked.to_string(),
                age_days: deal.age_days,
                ended: deal.ended,
            })
            .collect(),
        games_without_outlet,
        kickoffs_to_check,
    })
}

/// NFL+, the paid way to listen (BEAR-029), as an offer whose price ages
/// like the others. It isn't in `services.toml` because no plan buys it.
fn nfl_plus() -> Offer {
    Offer {
        id: "nfl-plus".to_string(),
        name: "NFL+".to_string(),
        carries: Vec::new(),
        out_of_market_sundays: false,
        price_cents: listen::NFL_PLUS_CENTS,
        period: Period::Month,
        source: listen::NFL_PLUS_SOURCE.to_string(),
        vendor_page: true,
        checked: listen::CHECKED.to_string(),
        note: String::new(),
    }
}

/// Compact, so the evals can look for `"stale_offers":[]`.
pub fn to_json(file: &File) -> anyhow::Result<String> {
    Ok(serde_json::to_string(file)? + "\n")
}

/// Today's UTC date.
pub fn today() -> Date {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_secs());
    from_day_number(i64::try_from(secs / 86_400).unwrap_or(0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use bear_down_core::Schedule;

    fn season_csv(rows: &[&str]) -> String {
        let header = "game_id,season,game_type,week,gameday,gametime,away_team,away_score,home_team,home_score,location,result,spread_line,div_game";
        std::iter::once(header)
            .chain(rows.iter().copied())
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn options_and_defaults() -> anyhow::Result<()> {
        let parsed = parse_args(["--out", "web/public/watch-freshness.json"].map(String::from))?;
        assert_eq!(parsed.out, "web/public/watch-freshness.json");
        assert_eq!(parsed.games, crate::GAMES_URL);
        assert!(parse_args(["--live".to_string()]).is_err());
        Ok(())
    }

    #[test]
    fn freshness_file_lists_what_the_evals_look_for() -> anyhow::Result<()> {
        // A Thursday game the committed 2026 file doesn't list.
        let csv = season_csv(&["2026_15_LA_SF,2026,REG,15,2026-12-17,20:15,LA,,SF,,Home,,,0"]);
        let schedule = Schedule::parse(&csv)?;
        let season = schedule.latest_season().context("no season")?;
        let json = to_json(&build(
            &season,
            "2026-12-13".parse().map_err(anyhow::Error::msg)?,
        )?)?;
        assert!(json.starts_with("{\"format\":\"bear-down-watch-freshness/1\""));
        assert!(json.contains("\"in_season\":true"));
        assert!(json.contains("\"games_without_outlet\":[\"2026_15_LA_SF\"]"));
        // The price of listening ages with the others (BEAR-029).
        assert!(!json.contains("nfl-plus"));
        let json = to_json(&build(
            &season,
            "2027-02-13".parse().map_err(anyhow::Error::msg)?,
        )?)?;
        assert!(json.contains("{\"id\":\"nfl-plus\",\"checked\":\"2026-12-29\",\"age_days\":46}"));
        // Out of season both lists are empty, which is what the evals pass on.
        let json = to_json(&build(
            &season,
            "2026-06-01".parse().map_err(anyhow::Error::msg)?,
        )?)?;
        assert!(json.contains("\"stale_offers\":[]"));
        assert!(json.contains("\"stale_deals\":[]"));
        assert!(json.contains("\"games_without_outlet\":[]"));
        Ok(())
    }
}
