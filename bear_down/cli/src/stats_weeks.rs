//! The stats pages of one week (BEAR-025, `static_weeks.rs`): for a played
//! week, `/stats/<team>/2026-15` has the team's game that week and its
//! season up to it, and `/stats/2026-15` that week's games. The page of the
//! week being played, or of one still to come, shows the latest stats.
//!
//! nflverse's player file counts whole seasons, so a past week's page has no
//! leaders and says where they are.

use std::fmt::Write as _;
use std::path::Path;

use bear_down_core::names::{self, name, nickname};
use bear_down_core::nav::Place;
use bear_down_core::stats::{TeamGame, team_seasons};
use bear_down_core::{Game, Season};

use crate::prerender::escape;
use crate::static_weeks::{self, Span, Weeks};
use crate::stats::{self, Scores, Stats};
use crate::stats_page::{self, bar, count};

/// Writes every regular-season week's pages, the league's as
/// `stats/2026-15.html` and a team's as `stats/<team>/2026-15.html`. `games`
/// is nflverse's file, empty when it couldn't be read: the pages then say so,
/// as the latest do.
pub fn write(
    site: &Path,
    latest: &Stats,
    games: &[TeamGame],
    season: &Season<'_>,
    weeks: &Weeks,
) -> anyhow::Result<()> {
    let scores = stats::scores(&stats::played_games(season));
    let dir = site.join("stats");
    crate::archive::on_every_core(weeks.pages().collect(), |(week, span)| {
        let value = weeks.value(week);
        let file = format!("{value}.html");
        let past = (span == Span::Past && latest.unavailable.is_none())
            .then(|| PastWeek::new(week, value.clone(), games, season, &scores, weeks));
        let page = |team: Option<&str>| {
            past.as_ref().map_or_else(
                || latest_page(latest, weeks, week, span, team),
                |past| past.page(team),
            )
        };
        static_weeks::write(&dir.join(&file), &page(None))?;
        for team in names::ALL {
            static_weeks::write(&dir.join(team).join(&file), &page(Some(team)))?;
        }
        Ok(())
    })
}

/// The latest stats on the page of a `week` that isn't over, or that can't
/// be read.
fn latest_page(latest: &Stats, weeks: &Weeks, week: u8, span: Span, team: Option<&str>) -> String {
    let mut top = bar(weeks, Some(week), team);
    if span == Span::Ahead {
        top += &static_weeks::ahead_note(week, "stats");
    }
    let value = weeks.value(week);
    let value = (span != Span::Now).then_some(value.as_str());
    match team {
        Some(team) => stats_page::latest_team(latest, team, &top, value),
        None => stats_page::latest_league(latest, &top, value),
    }
}

/// What a played week's pages are made from.
struct PastWeek<'a> {
    week: u8,
    /// "2026-15".
    value: String,
    season: &'a Season<'a>,
    /// Every team's regular-season games up to the week.
    so_far: Vec<TeamGame>,
    scores: &'a Scores,
    weeks: &'a Weeks,
}

/// Where the numbers are from. It names no time: a played week's page
/// changes only when the league corrects a stat.
const SOURCE: &str = "<p class=\"source\">Stats from nflverse (CC-BY-4.0).</p>\n";

impl<'a> PastWeek<'a> {
    fn new(
        week: u8,
        value: String,
        games: &[TeamGame],
        season: &'a Season<'a>,
        scores: &'a Scores,
        weeks: &'a Weeks,
    ) -> Self {
        let so_far = games
            .iter()
            .filter(|game| game.season == season.year && game.week <= week)
            .cloned()
            .collect();
        Self {
            week,
            value,
            season,
            so_far,
            scores,
            weeks,
        }
    }

    fn page(&self, team: Option<&str>) -> String {
        let (title, content) = match team {
            Some(team) => (
                format!(
                    "{} stats, week {}, {}",
                    escape(name(team)),
                    self.week,
                    self.season.year
                ),
                self.team(team),
            ),
            None => (
                format!("{} NFL stats, week {}", self.season.year, self.week),
                self.league(),
            ),
        };
        let body = format!(
            "{}<h1>{title}</h1>\n{SOURCE}{content}",
            bar(self.weeks, Some(self.week), team)
        );
        let week = Some(self.value.as_str());
        // One address, without the fan's team that `href_in` never adds to
        // Stats.
        let path = Place::Stats.href_in(team, week);
        crate::chrome::week_page(
            &path,
            Some(Place::Stats),
            team,
            week,
            &title,
            stats_page::DESCRIPTION,
            &body,
        )
    }

    /// The week's games on the schedule.
    fn games(&self) -> &'a [Game] {
        self.season
            .week(self.week)
            .map_or(&[][..], |week| week.games())
    }

    /// `team`'s side of game `id`.
    fn side(&self, id: &str, team: &str) -> Option<&TeamGame> {
        self.so_far
            .iter()
            .find(|game| game.game_id == id && game.team == team)
    }

    fn team(&self, team: &str) -> String {
        let heading = format!("Week {} game", self.week);
        let game = self
            .games()
            .iter()
            .find(|game| game.away_team == team || game.home_team == team);
        let mut html = match game {
            None => format!(
                "<h2>{heading}</h2>\n<p>The {} had a bye in week {}.</p>\n",
                escape(nickname(team)),
                self.week
            ),
            Some(game) => {
                let them = if game.away_team == team {
                    &game.home_team
                } else {
                    &game.away_team
                };
                self.side(&game.id, team).map_or_else(
                    || {
                        format!(
                            "<h2>{heading}</h2>\n<p>nflverse hasn't added the game against the {} yet.</p>\n",
                            escape(name(them))
                        )
                    },
                    |own| {
                        let game = stats::game_of(own, self.side(&game.id, them), self.scores);
                        stats_page::game_table(&heading, &game, team)
                    },
                )
            }
        };
        let seasons = team_seasons(&self.so_far, self.season.year, self.scores);
        if let Some(own) = seasons.get(team) {
            html += &stats_page::season_table(
                &format!("Season through week {}", self.week),
                own.games,
                &stats::ranked(&seasons, team),
                team,
            );
        }
        let _ = write!(
            html,
            "<p>Player leaders count the whole season so far. <a href=\"{}\">See the latest</a></p>\n<p><a href=\"{}\">Every week {} game and every team</a></p>\n",
            Place::Stats.href(Some(team)),
            stats_page::league_href(team, Some(&self.value)),
            self.week
        );
        html
    }

    /// Every game of the week, with its score and each side's yards.
    fn league(&self) -> String {
        let mut html = format!(
            "<h2>Week {} games</h2>\n<div class=\"table-wrap\" tabindex=\"0\"><table>\n<thead><tr><th scope=\"col\">Game</th><th scope=\"col\">Score</th><th scope=\"col\">Total yards</th></tr></thead>\n<tbody>\n",
            self.week
        );
        for game in self.games() {
            let score = game.score.map_or_else(String::new, |score| {
                format!("{}-{}", score.away, score.home)
            });
            let yards = |team| {
                self.side(&game.id, team)
                    .map(|side| count(side.line.yards()))
            };
            let yards = match (yards(&game.away_team), yards(&game.home_team)) {
                (Some(away), Some(home)) => format!("{away} to {home}"),
                _ => "Not in the file".to_string(),
            };
            let _ = writeln!(
                html,
                "<tr><th scope=\"row\">{} at {}</th><td class=\"ds-num\">{score}</td><td class=\"ds-num\">{yards}</td></tr>",
                escape(nickname(&game.away_team)),
                escape(nickname(&game.home_team)),
            );
        }
        let _ = write!(
            html,
            "</tbody>\n</table></div>\n<p>League leaders count the whole season so far. <a href=\"{}\">See the latest</a></p>\n{}",
            Place::Stats.path(),
            stats_page::pick_a_team(Some(&self.value))
        );
        html
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::Context;

    use crate::stats::tests::{TEAM_CSV, schedule, stats};
    use bear_down_core::stats::parse_team_games;

    /// The pages written in week 3 of `schedule`, as (address, page).
    fn read(path: &str) -> String {
        static SITE: std::sync::OnceLock<std::collections::BTreeMap<String, String>> =
            std::sync::OnceLock::new();
        let site = SITE.get_or_init(|| {
            let dir =
                std::env::temp_dir().join(format!("bear_down_stats_weeks_{}", std::process::id()));
            let build = || {
                let schedule = schedule();
                let season = schedule.latest_season().context("a season")?;
                let latest = stats("2026-09-22T09:00:00Z");
                let games = parse_team_games(TEAM_CSV)?;
                super::write(&dir, &latest, &games, &season, &Weeks::of(&season))?;
                let mut pages = std::collections::BTreeMap::new();
                for folder in ["stats", "stats/CHI", "stats/NE", "stats/DET"] {
                    for week in 1..=3 {
                        let path = format!("{folder}/2026-{week:02}");
                        let html = std::fs::read_to_string(dir.join(format!("{path}.html")))?;
                        pages.insert(path, html);
                    }
                }
                std::fs::remove_dir_all(&dir)?;
                anyhow::Ok(pages)
            };
            build().unwrap_or_else(|error| panic!("the pages should be written: {error:#}"))
        });
        site[path].clone()
    }

    #[test]
    fn a_played_weeks_page_has_that_weeks_game_and_the_season_up_to_it() {
        let html = read("stats/CHI/2026-01");
        assert!(html.contains("<h1>Chicago Bears stats, week 1, 2026</h1>"));
        assert!(html.contains("<h2>Week 1 game</h2>"), "{html}");
        assert!(html.contains("against the Green Bay Packers, W 24-17."));
        assert!(html.contains("<h2>Season through week 1</h2>"));
        assert!(html.contains("<a href=\"/stats/CHI\">See the latest</a>"));
        assert!(html.contains("href=\"/stats/2026-01\">Every week 1 game"));
        // Player leaders are for the whole season, and it has no build time.
        assert!(!html.contains("<h2>Leaders</h2>"));
        assert!(!html.contains("built "));
        // The bar goes to the same team's other weeks.
        assert!(html.contains("href=\"/stats/CHI/2026-02\" aria-label=\"Go to week 2\""));
        assert!(html.contains("selected>Week 1</option>"));
    }

    #[test]
    fn a_week_without_the_teams_game_says_why() {
        assert!(read("stats/NE/2026-01").contains("<p>The Patriots had a bye in week 1.</p>"));
        let html = read("stats/DET/2026-02");
        assert!(html.contains("nflverse hasn't added the game against the Chicago Bears yet."));
        assert!(!html.contains("Season through"));
    }

    #[test]
    fn the_leagues_page_lists_the_weeks_games() {
        let html = read("stats/2026-01");
        assert!(html.contains("<h1>2026 NFL stats, week 1</h1>"));
        assert!(html.contains(
            "<th scope=\"row\">Packers at Bears</th><td class=\"ds-num\">17-24</td><td class=\"ds-num\">"
        ));
        assert!(html.contains("<li><a href=\"/stats/KC/2026-01\">Kansas City Chiefs</a></li>"));
        assert!(read("stats/2026-02").contains("<td class=\"ds-num\">Not in the file</td>"));
    }

    #[test]
    fn a_week_that_is_not_over_shows_the_latest() {
        // Week 3 is being played, so it is the page without a week.
        let html = read("stats/CHI/2026-03");
        assert!(html.contains("<h1>Chicago Bears stats, 2026</h1>"));
        assert!(html.contains("<h2>Leaders</h2>"));
        assert!(html.contains("selected>Week 3 (now)</option>"));
        assert!(!html.contains("still to come"));
    }

    #[test]
    fn a_week_to_come_says_these_are_the_stats_so_far() {
        let csv = include_str!("../../core/fixtures/season-2026-week-15.csv");
        let schedule = bear_down_core::Schedule::parse(csv).unwrap_or_else(|e| panic!("{e}"));
        let season = schedule.season(2026).unwrap_or_else(|| panic!("2026"));
        let latest = stats("2026-12-22T09:00:00Z");
        let page = |team| latest_page(&latest, &Weeks::of(&season), 17, Span::Ahead, team);
        for html in [page(None), page(Some("CHI"))] {
            assert!(html.contains("Week 17 is still to come. These are the stats so far."));
            assert!(html.contains("selected>Week 17</option>"));
        }
        assert!(page(None).contains("href=\"/stats/KC/2026-17\""));
        assert!(page(Some("CHI")).contains("<p><a href=\"/stats/2026-17\">"));
    }
}
