//! The week bar on the static pages (BEAR-025): Standings, Injuries and
//! Stats have a page for every regular-season week at an address of its own
//! (`/standings/2026-15`), so the picked week reads with script off. The bar
//! looks like the app's (`web/src/week_bar.rs`) and takes its words from the
//! same place; here its arrows are links and its picker, which needs a
//! script, starts disabled (`week_bar.js`).
//!
//! A played week's page is about that week and never changes, so it carries
//! no build time: a deploy uploads only the pages that differ. The page of
//! the week being played, or of one still to come, shows the latest.

use std::fmt::Write as _;
use std::path::Path;

use anyhow::Context;
use bear_down_core::words::week as words;
use bear_down_core::{Game, Season, kickoff};
use design_system_icons::IconName;

use crate::chrome::icon;
use crate::prerender::escape;

/// Where a week is in the season, as `Span` in `web/src/week_bar.rs`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Span {
    Past,
    Now,
    Ahead,
}

/// One week in the bar.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Listed {
    /// Its number; `None` for a playoff round, or once the season is over,
    /// which have no page of their own.
    week: Option<u8>,
    span: Span,
    /// "Week 15", or "Week 16 (now)".
    name: String,
    /// "Final", "14 of 16 played" or "Starts Dec 31".
    status: String,
}

/// The season's weeks as the bar lists them, in order. Exactly one is
/// [`Span::Now`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Weeks {
    season: u16,
    listed: Vec<Listed>,
}

impl Weeks {
    pub fn of(season: &Season<'_>) -> Self {
        let current = season.current_week();
        let now = current.map(|week| week.number);
        let mut listed: Vec<Listed> = season
            .weeks()
            .filter(|week| week.games().iter().all(|game| !game.game_type.is_playoff()))
            .map(|week| {
                let span = match now {
                    Some(now) if week.number == now => Span::Now,
                    Some(now) if week.number > now => Span::Ahead,
                    _ => Span::Past,
                };
                let name = words::option(week.number);
                Listed {
                    week: Some(week.number),
                    span,
                    name: if span == Span::Now {
                        words::now_option(&name)
                    } else {
                        name
                    },
                    status: status(week.games()),
                }
            })
            .collect();
        if listed.iter().all(|week| week.span != Span::Now) {
            let games = current.map_or(&[][..], |week| week.games());
            let round = games
                .first()
                .and_then(|game| crate::rooting::round_name(game.game_type));
            listed.push(Listed {
                week: None,
                span: Span::Now,
                name: words::now_option(&crate::prerender::week_words(round, now, season.year)),
                status: status(games),
            });
        }
        Self {
            season: season.year,
            listed,
        }
    }

    /// The weeks with a page of their own, in order.
    pub fn pages(&self) -> impl Iterator<Item = (u8, Span)> {
        self.listed
            .iter()
            .filter_map(|listed| Some((listed.week?, listed.span)))
    }

    /// `week` as an address names it: "2026-07", as `ArchiveWeek::value` in
    /// `web/src/data.rs`.
    pub fn value(&self, week: u8) -> String {
        format!("{}-{week:02}", self.season)
    }

    /// The bar on the page of `picked`, or of the week being played for
    /// `None`. `address` says where the page of a week's [`Self::value`] is,
    /// and for `None` where the latest is.
    pub fn bar(&self, picked: Option<u8>, address: impl Fn(Option<&str>) -> String) -> String {
        let at = self
            .listed
            .iter()
            .position(|listed| match picked {
                Some(week) => listed.week == Some(week),
                None => listed.span == Span::Now,
            })
            .unwrap_or_default();
        let link = |listed: &Listed| {
            let value = listed.week.filter(|_| listed.span != Span::Now);
            escape(&address(value.map(|week| self.value(week)).as_deref()))
        };
        let arrow = |to: Option<&Listed>, none: &str, name| {
            let icon = icon(name);
            match to {
                Some(to) => format!(
                    "<a class=\"week-step\" href=\"{}\" aria-label=\"{}\">{icon}</a>",
                    link(to),
                    escape(&words::go_to(&to.name)),
                ),
                None => format!(
                    "<button type=\"button\" class=\"week-step\" aria-label=\"{none}\" disabled>{icon}</button>"
                ),
            }
        };
        let mut options = String::new();
        for (index, listed) in self.listed.iter().enumerate() {
            let week = listed.week.map_or_else(String::new, |week| {
                format!(" data-week=\"{}\"", self.value(week))
            });
            let _ = write!(
                options,
                "<option value=\"{}\"{week}{}>{}</option>",
                link(listed),
                if index == at { " selected" } else { "" },
                escape(&listed.name),
            );
        }
        format!(
            "<div class=\"week-bar\">{}<select class=\"week-picker\" aria-label=\"{}\" autocomplete=\"off\" disabled>{options}</select>{}<span class=\"ds-num week-status\">{}</span></div>\n",
            arrow(
                at.checked_sub(1).and_then(|at| self.listed.get(at)),
                words::NO_EARLIER,
                IconName::ChevronLeft
            ),
            words::PICKER,
            arrow(
                self.listed.get(at + 1),
                words::NO_LATER,
                IconName::ChevronRight
            ),
            self.listed
                .get(at)
                .map_or_else(String::new, |listed| escape(&listed.status)),
        )
    }
}

/// How far a week of `games` has come ([`words::status`]).
fn status(games: &[Game]) -> String {
    let first = games
        .iter()
        .min_by_key(|game| (game.gameday, game.gametime.is_none(), game.gametime))
        .map_or_else(String::new, |game| {
            let time = game.gametime.map(|time| time.to_string());
            kickoff::day_label(&game.id, &game.gameday.to_string(), time.as_deref())
        });
    let finals = games.iter().filter(|game| game.is_played()).count();
    words::status(finals, games.len(), &first)
}

/// The line under the bar that says how the page goes with the picked week.
/// `text` is HTML. `/newer.js` keeps it, with the bar above it, when it puts
/// newer content on the page.
pub fn note(text: &str) -> String {
    format!("<p class=\"week-note\">{text}</p>\n")
}

/// The note on a week still to come, over the latest `what`.
pub fn ahead_note(week: u8, what: &str) -> String {
    note(&format!(
        "Week {week} is still to come. These are the {what} so far."
    ))
}

/// Writes `html` to `path`, making its folder if it has to.
pub fn write(path: &Path, html: &str) -> anyhow::Result<()> {
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)
            .with_context(|| format!("couldn't create {}", folder.display()))?;
    }
    std::fs::write(path, html).with_context(|| format!("couldn't write {}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use bear_down_core::Schedule;

    fn weeks(csv: &str, year: u16) -> Weeks {
        let schedule = Schedule::parse(csv).unwrap_or_else(|e| panic!("{e}"));
        let season = schedule.season(year);
        Weeks::of(&season.unwrap_or_else(|| panic!("{year} is there")))
    }

    fn standings(week: Option<&str>) -> String {
        week.map_or("/standings".to_string(), |week| {
            format!("/standings/{week}")
        })
    }

    /// The 2026 season with its first 15 weeks played.
    const WEEK_15: &str = include_str!("../../core/fixtures/season-2026-week-15.csv");
    const SEASONS: &str = include_str!("../../core/fixtures/seasons.csv");

    #[test]
    fn the_bar_links_every_week_with_script_off() {
        let weeks = weeks(WEEK_15, 2026);
        assert_eq!(weeks.pages().count(), 18);
        let bar = weeks.bar(Some(15), standings);
        assert!(bar.contains("href=\"/standings/2026-14\" aria-label=\"Go to week 14\""));
        // The week being played is the page without a week.
        assert!(bar.contains("href=\"/standings\" aria-label=\"Go to week 16 (now)\""));
        assert!(bar.contains(
            "<option value=\"/standings/2026-15\" data-week=\"2026-15\" selected>Week 15</option>"
        ));
        assert!(
            bar.contains(
                "<option value=\"/standings\" data-week=\"2026-16\">Week 16 (now)</option>"
            )
        );
        assert!(bar.contains("week-status\">Final</span>"));
        assert_eq!(bar.matches("<option").count(), 18);
        assert_eq!(bar.matches(" selected").count(), 1);
        // The live Worker refuses a page with an address off the site
        // (`only_words` in live/src/injuries.rs).
        assert!(!bar.contains("http"));
    }

    #[test]
    fn the_bar_says_how_far_the_week_has_come() {
        let weeks = weeks(WEEK_15, 2026);
        assert!(
            weeks
                .bar(None, standings)
                .contains("week-status\">Starts Dec 24<")
        );
        let last = weeks.bar(Some(18), standings);
        assert!(last.contains("aria-label=\"No later week\" disabled>"));
        assert!(last.contains("selected>Week 18</option>"));
        let first = weeks.bar(Some(1), standings);
        assert!(first.contains("aria-label=\"No earlier week\" disabled>"));
    }

    #[test]
    fn after_the_season_every_week_is_over() {
        let weeks = weeks(SEASONS, 2024);
        assert!(weeks.pages().all(|(_, span)| span == Span::Past));
        let bar = weeks.bar(None, standings);
        assert!(bar.contains("<option value=\"/standings\" selected>2024 season (now)</option>"));
        assert!(bar.contains("href=\"/standings/2024-18\""));
    }

    #[test]
    fn a_playoff_round_is_now_and_has_no_page_of_its_own() {
        let schedule = Schedule::parse(SEASONS)
            .and_then(|schedule| Ok(schedule.as_of(2024, 19)))
            .unwrap_or_else(|e| panic!("{e}"))
            .unwrap_or_else(|e| panic!("{e}"));
        let season = schedule.season(2024);
        let weeks = Weeks::of(&season.unwrap_or_else(|| panic!("2024 is there")));
        assert_eq!(weeks.pages().count(), 18);
        assert!(
            weeks
                .bar(None, standings)
                .contains("selected>Wild card round (now)</option>")
        );
    }
}
