//! How likely the home team is to win, from the two teams' records and who
//! is at home, and nothing else: no ratings and no betting lines
//! ([decision 0027](../../docs/decisions/0027-a-pick-is-proven-from-stated-axioms.md),
//! point 3).
//!
//! The numbers are a committed file, [`YEARLY`], fitted by `bear_down curve`
//! to the last 25 finished seasons and fixed for a whole season. This module
//! only reads it.
//!
//! There are two curves. [`Yearly::late_chance`] is the decision's: it reads
//! the gap between two win percentages and is fitted from week 10 on, when a
//! record says something. [`Yearly::season_chance`] works in any week: each
//! team starts from last season's record, pulled toward even, and this
//! season's games then outweigh it (Jim, 2026-12-27).

use bear_down_core::Record;
use serde::Deserialize;

/// The committed file with this season's curves.
pub const YEARLY: &str = include_str!("../../data/yearly-curve/curve.toml");

/// Where a game is played.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Site {
    /// At the home team's stadium.
    Home,
    /// At a neutral site: the home edge is left out.
    Neutral,
}

/// A team's record this season and its final one last season, `None` for a
/// team that didn't play last season.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Form {
    pub now: Record,
    pub last: Option<Record>,
}

/// One fitted curve: `chance = 1 / (1 + e^-(home_edge + slope x gap))`.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Curve {
    /// The games it was fitted to.
    pub games: u32,
    /// How many of them the home team won.
    pub home_wins: u32,
    pub home_edge: f64,
    /// The standard error of `home_edge`.
    pub home_edge_error: f64,
    pub slope: f64,
    /// The standard error of `slope`.
    pub slope_error: f64,
}

impl Curve {
    /// The home team's chance when it is `gap` ahead, if the game isn't tied.
    #[must_use]
    pub fn chance(&self, gap: f64, site: Site) -> f64 {
        let edge = match site {
            Site::Home => self.home_edge,
            Site::Neutral => 0.0,
        };
        logistic(edge + self.slope * gap)
    }
}

/// `1 / (1 + e^-x)`.
#[must_use]
pub fn logistic(x: f64) -> f64 {
    1.0 / (1.0 + (-x).exp())
}

/// How last season's record counts in this season's.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Opening {
    /// How many games the starting record counts as.
    pub games: f64,
    /// How much of last season's distance from even it keeps, 0 to 1.
    pub kept: f64,
}

impl Opening {
    /// A team's win rate with the starting record counted in.
    #[must_use]
    pub fn rating(&self, form: Form) -> f64 {
        let last = form.last.map_or(0.5, Record::pct);
        let start = 0.5 + self.kept * (last - 0.5);
        let played = f64::from(form.now.games());
        (form.now.pct() * played + self.games * start) / (played + self.games)
    }
}

/// The curve for the whole season.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WholeSeason {
    pub opening: Opening,
    pub curve: Curve,
}

/// The seasons a file was fitted to, first and last.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Seasons {
    pub from: u16,
    pub to: u16,
}

/// The regular-season games of those seasons.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Counts {
    pub played: u32,
    pub ties: u32,
    /// Games at a neutral site that weren't tied.
    pub neutral: u32,
}

/// How often the home team wins between even teams: a pick has to hold from
/// `low` to `high`.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HomeRange {
    pub low: f64,
    pub high: f64,
}

/// Everything in the yearly file.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Yearly {
    pub seasons: Seasons,
    pub counts: Counts,
    pub home_range: HomeRange,
    /// Week 10 on, all the seasons.
    pub late: Curve,
    /// Week 10 on, the last five seasons: for the home range only.
    pub late_last_five: Curve,
    /// Every week, all the seasons.
    pub whole_season: WholeSeason,
}

impl Yearly {
    /// Reads the file's text.
    ///
    /// # Errors
    ///
    /// When it isn't a curve file.
    pub fn parse(text: &str) -> Result<Self, toml::de::Error> {
        toml::from_str(text)
    }

    /// Whether this is the file for `season`: fitted up to the season before
    /// it. A file that nobody refitted after a season isn't.
    #[must_use]
    pub fn is_for(&self, season: u16) -> bool {
        self.seasons.to.checked_add(1) == Some(season)
    }

    /// The home team's chance on the curve fitted from week 10 on.
    #[must_use]
    pub fn late_chance(&self, home: Record, away: Record, site: Site) -> f64 {
        self.late.chance(home.pct() - away.pct(), site)
    }

    /// The home team's chance in any week.
    #[must_use]
    pub fn season_chance(&self, home: Form, away: Form, site: Site) -> f64 {
        let WholeSeason { opening, curve } = self.whole_season;
        curve.chance(opening.rating(home) - opening.rating(away), site)
    }
}
