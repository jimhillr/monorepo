//! The numbers a proof adds up: what the seeds are worth and how likely each
//! game left is to go either way, frozen on the day of the pick (axioms 1
//! and 2 of [the proof](../../../docs/user/how-we-pick-proof.md)).

use bear_down_core::{Standings, Team};

use crate::curve::{Form, Site, Yearly};
use crate::field::Field;
use crate::side::sum::Chance;
use crate::side::worth::Worth;

use crate::field::DIVISION_SEEDS;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Odds {
    pub worth: Worth,
    /// The home team's chance in each game of [`Field::left`], if it isn't
    /// tied.
    pub home: Vec<Chance>,
}

impl Odds {
    /// For `season` on the curve in `yearly`, in any week of it. `last` is
    /// last season's final standings, which count for less with every game
    /// played. `None` when the file isn't the one for that season: then
    /// nothing is proven.
    #[must_use]
    pub fn of(
        field: &Field,
        season: u16,
        last: Option<&Standings>,
        yearly: &Yearly,
    ) -> Option<Odds> {
        yearly
            .is_for(season)
            .then(|| Odds::on(field, last, yearly))?
    }

    /// The same without asking which season the curve is for.
    pub(crate) fn on(field: &Field, last: Option<&Standings>, yearly: &Yearly) -> Option<Odds> {
        let chance = |game: &crate::field::Left| {
            let site = if game.neutral {
                Site::Neutral
            } else {
                Site::Home
            };
            let form = |team: Team| Form {
                now: field.standings.record(team),
                last: last.map(|last| last.record(team)),
            };
            Chance::around(yearly.season_chance(form(game.home), form(game.away), site))
        };
        Some(Odds {
            worth: Worth::of(DIVISION_SEEDS + field.wild_cards, yearly)?,
            home: field.left.iter().map(chance).collect::<Option<_>>()?,
        })
    }
}
