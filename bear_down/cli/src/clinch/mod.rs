//! What is guaranteed: who has clinched, who is out and what a team still
//! needs, from the results, the games left and the NFL's tiebreakers, with
//! no ratings, odds or simulation (BEAR-024, decision 0024).
//!
//! - [`field`]: the results so far and the games left.
//! - `search`: whether any finish has a team miss or reach a goal.
//! - `numbers`: magic numbers.
//! - `week`: the shortest lists of results that clinch.
//! - `entry`: the section in `rooting.json`, in the page's words.
//! - [`html`]: that section on the prerendered page.
//! - `news`: what a win settled, for the header after it.
//! - `marks`: the marks and numbers on the standings page.
//!
//! It lives in the CLI and not in `bear_down/core` because every change to
//! `core` makes a new inputs key and so a new odds computation (decision
//! 0019), and nothing here moves an odd.

mod entry;
mod field;
pub mod html;
mod marks;
mod news;
mod numbers;
mod search;
#[cfg(test)]
mod tests;
mod week;

use bear_down_core::{Season, Team};

pub use entry::{Clinch, Help};
use field::Field;
pub use field::Goal;
pub use marks::Marks;
pub use news::{News, news};

impl Clinch {
    /// Whether the team has clinched `goal`.
    pub fn clinched(&self, goal: Goal) -> bool {
        self.goals
            .iter()
            .any(|entry| entry.goal == goal.key() && entry.state == "clinched")
    }

    /// Whether the team can no longer reach `goal`, or `None` when the
    /// section doesn't say.
    pub fn out(&self, goal: Goal) -> Option<bool> {
        let entry = self.goals.iter().find(|entry| entry.goal == goal.key())?;
        Some(entry.state == "out")
    }

    /// The side the rules alone say to root for in game `id`, if they do.
    pub fn help(&self, id: &str) -> Option<&Help> {
        self.helps.iter().find(|help| help.id == id)
    }
}

/// `team`'s section of the guide: `None` in the playoffs and once the season
/// is over, before anything is certain or close, and when the season's games
/// can't be ranked by wins.
pub fn section(season: &Season<'_>, team: Team) -> Option<Clinch> {
    let field = Field::new(season).ok()?;
    field.week?;
    entry::section(&field, team)
}

/// Puts `team`'s section into a stored guide, worked out again from
/// `season`, or takes it out when there is nothing to say.
pub fn refresh(
    guide: &mut serde_json::Value,
    season: &Season<'_>,
    team: Team,
) -> anyhow::Result<()> {
    let Some(fields) = guide.as_object_mut() else {
        return Ok(());
    };
    match section(season, team) {
        Some(clinch) => {
            fields.insert("clinch".to_string(), serde_json::to_value(clinch)?);
        }
        None => {
            fields.remove("clinch");
        }
    }
    Ok(())
}
