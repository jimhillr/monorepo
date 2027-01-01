//! Why each magic number before a week isn't lower (decision 0026, point
//! 7), as the calculator sees it. A count and not a truth: `last-week`
//! holds the same numbers against every finish.

use std::error::Error;
use std::fmt;

use bear_down_clinch::field::DIVISION_SEEDS;
use bear_down_clinch::numbers::{limits, search};
use bear_down_clinch::tight::Tight;
use bear_down_clinch::{Goal, check};
use bear_down_core::{Schedule, Team};

use crate::seasons::before;

/// Every team's numbers for the playoffs and the division winners' seeds
/// before one week.
#[derive(Debug, Clone, Default)]
pub struct Count {
    pub name: String,
    /// A finish the checker accepts reaches one fewer and isn't In.
    pub tight: u32,
    /// One fewer is about the same finishes.
    pub say_the_same: u32,
    /// Not settled: out of time, or a tie the search can't settle.
    pub unknown: u32,
    /// Finishes the checker refused. Always a bug.
    pub refused: u32,
}

impl fmt::Display for Count {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}: {} tight, {} say the same, {} not known, {} refused",
            self.name, self.tight, self.say_the_same, self.unknown, self.refused
        )
    }
}

/// The numbers before `week` of `year`.
pub fn count(full: &Schedule, year: u16, week: u8) -> Result<Count, Box<dyn Error>> {
    let field = before(full, year, week)?;
    let mut count = Count {
        name: format!("{year} week {week}"),
        ..Count::default()
    };
    for team in Team::all() {
        let seeds = (1..=DIVISION_SEEDS).map(|seed| Goal::seeded(seed, field.wild_cards));
        for goal in seeds.chain([Goal::Playoffs]) {
            let facts = search(&field, team, goal).facts;
            for limit in limits(&field, team, goal, &facts) {
                let (kind, place) = (&limit.kind, limit.place);
                *match &limit.why {
                    Tight::Shown(results)
                        if check::tight(&field, team, goal, kind, place, results).is_ok() =>
                    {
                        &mut count.tight
                    }
                    Tight::Shown(_) => &mut count.refused,
                    Tight::SaysTheSame => &mut count.say_the_same,
                    Tight::Unknown => &mut count.unknown,
                } += 1;
            }
        }
    }
    Ok(count)
}
