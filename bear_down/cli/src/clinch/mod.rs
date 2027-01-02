//! What is guaranteed, in the page's words: who has clinched, who is out
//! and what a team still needs (BEAR-024, decision 0024).
//!
//! The answers come from the `bear_down_clinch` crate, which works them out
//! from the results, the games left and the NFL's tiebreakers, with no
//! ratings, odds or simulation, and publishes only what its checker
//! verified (decision 0026). This module puts them into words:
//!
//! - `before`: the sides of before the week, for its finished games.
//! - `entry`: the section in `rooting.json`, in the page's words.
//! - `moves`: the side each of this week's games has, in the page's words.
//! - `brief`: the one line of a row.
//! - `level`: when strength of victory can end level, and what strength of
//!   schedule then says.
//! - `tie`: the records behind a tiebreaker, for a way.
//! - `ways`: every way to a goal, for its details.
//! - [`html`]: that section on the prerendered page.
//! - `news`: what a win settled, for the header after it.
//! - `marks`: the marks and numbers on the standings page.

mod before;
mod brief;
mod entry;
pub mod html;
mod level;
mod marks;
mod moves;
mod news;
#[cfg(test)]
mod tests;
mod tie;
mod ways;

use bear_down_clinch::Field;
pub use bear_down_clinch::Goal;
use bear_down_core::{Season, Team};

use crate::pick_words::NoSide;
pub use before::{fill, refresh_before};
pub use entry::Clinch;
pub use marks::Marks;
pub use moves::Move;
pub use news::{News, news};

/// Says on stderr what the checker verified since the last report, and
/// every fact it refused, which was left off the page (decision 0026,
/// point 5). Nothing when no clinching answer was worked out.
pub fn report() {
    let tally = bear_down_clinch::tally::take();
    if tally == bear_down_clinch::tally::Tally::default() {
        return;
    }
    eprintln!("bear_down: {}", tally.line());
    if let Some(line) = tally.sides_line() {
        eprintln!("bear_down: {line}");
    }
    if let Some(why) = &tally.no_sides {
        eprintln!("bear_down: clinch: no side proven, {why}");
    }
    for dropped in &tally.dropped {
        eprintln!("bear_down: clinch: {dropped}");
    }
}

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

    /// What is proven of game `id` when the rules take no side in it.
    pub fn no_side(&self, id: &str) -> Option<NoSide> {
        NoSide::of(id, &self.cannot_matter, &self.can_matter)
    }

    /// The side the rules alone say to root for in game `id`, if they do.
    pub fn side(&self, id: &str) -> Option<&Move> {
        self.moves.iter().find(|side| side.id == id)
    }
}

/// `team`'s section of the guide: `None` in the playoffs and once the season
/// is over, before anything is certain or close, and when the season's games
/// can't be ranked by wins.
pub fn section(season: &Season<'_>, team: Team) -> Option<Clinch> {
    let field = Field::new(season).ok()?;
    field.week?;
    entry::section(&field, team, None)
}

/// [`section`] for a guide of regular-season `week`, which is still to come:
/// what is certain and still needed is what it is today, and the sides are
/// those of that week's games, over every way the games before it can end.
pub fn section_ahead(season: &Season<'_>, team: Team, week: u8) -> Option<Clinch> {
    let field = Field::new(season).ok()?;
    field.week?;
    entry::section(&field, team, Some(week))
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
