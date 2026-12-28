//! Real seasons played forward: what was published before each week, held
//! against how the season really went on and ended.

use std::error::Error;

use bear_down_clinch::Field;
use bear_down_core::{Outcome, Schedule, Season, Team};

use crate::every::{Report, difference};
use crate::finish::Finish;
use crate::places::{OUT, TOSSES, places};
use crate::promise::Published;
use crate::seasons::{before, last_week};

/// Holds what is published before each of `weeks` of `year` against the
/// real rest of the season: every promise holds in the real finish, what is
/// certain for good (a clinch, a team that is out, a seed that is gone) is
/// still said in each later week, and the teams that made the playoffs are
/// the ones that really played in them.
pub fn check(full: &Schedule, year: u16, weeks: &[u8]) -> Result<Report, Box<dyn Error>> {
    let season = full.season(year).ok_or("no such season")?;
    let mut report = Report {
        name: format!("{year} played forward"),
        ..Report::default()
    };
    let mut settled: Vec<(u8, String)> = Vec::new();
    let end = last_week(year) + 1;
    for &week in weeks.iter().chain([&end]) {
        let field = before(full, year, week)?;
        let published = Published::of(&field);
        let finish = Finish::of(&field, &real_results(&season, &field)?);
        let places = places(&finish.standings, field.wild_cards, TOSSES);
        report.finishes += 1;
        report.promises += published.promises.len();
        for promise in &published.promises {
            if promise.broken(&field, &finish, &places) {
                let what = difference(&field, promise, &finish, &places);
                report.broken.push(format!("before week {week}: {what}"));
            }
        }
        let certain: Vec<String> = published
            .promises
            .iter()
            .filter(|promise| promise.when == Default::default())
            .map(|promise| promise.words.clone())
            .collect();
        for (since, words) in &settled {
            if !certain.contains(words) {
                report.broken.push(format!(
                    "\"{words}\" was certain before week {since} and no longer is before week {week}"
                ));
            }
        }
        settled.retain(|(_, words)| certain.contains(words));
        let new: Vec<String> = certain
            .into_iter()
            .filter(|words| !settled.iter().any(|(_, known)| known == words))
            .collect();
        settled.extend(new.into_iter().map(|words| (week, words)));
        for team in Team::all() {
            let places = places[team.index()];
            let made_it = in_playoffs(&season, team);
            if (made_it && places == OUT) || (!made_it && places & OUT == 0) {
                report
                    .broken
                    .push(format!("{year}: {team} and the real playoffs differ"));
            }
        }
    }
    report.breaks = report.broken.len() as u64;
    Ok(report)
}

/// The real result of every game left in `field`.
pub(crate) fn real_results(
    season: &Season<'_>,
    field: &Field,
) -> Result<Vec<Outcome>, Box<dyn Error>> {
    let real = |id: &str| season.regular_season().find(|game| game.id == id);
    field
        .left
        .iter()
        .map(|left| {
            let outcome = real(&left.id).and_then(|game| game.outcome());
            outcome.ok_or_else(|| format!("{} was never played", left.id).into())
        })
        .collect()
}

fn in_playoffs(season: &Season<'_>, team: Team) -> bool {
    season.playoffs().any(|game| {
        [&game.home_team, &game.away_team]
            .into_iter()
            .any(|abbr| Team::from_abbr(abbr) == Some(team))
    })
}
