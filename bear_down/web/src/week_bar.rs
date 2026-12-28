//! The week bar (BEAR-025): the one picked week, in the same spot on Picks,
//! Schedule and Watch, and on the pages the deploy writes for Standings,
//! Injuries and Stats (`cli/src/static_weeks.rs`), with how far that week has come. The week is in the
//! address (`view.rs`), so it stays from page to page and a link opens on
//! it. A past week's guide comes from the archive, one still to come from
//! `/ahead`, and the one being played is the live guide. The deploy writes
//! the same bar into the page before the app runs (`cli/src/prerender.rs`);
//! both take their words from `bear_down_core::words::week`.

use bear_down_core::kickoff;
use bear_down_core::words::week as words;
use design_system_dioxus::{Icon, IconName};
use dioxus::prelude::*;

use crate::data::{ArchiveIndex, ArchiveWeek, Rooting};
use crate::view;
use crate::week_ahead::kickoff_order;

/// Where a week is in the season.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Span {
    /// Its games are over.
    Past,
    /// The one being played.
    Now,
    /// None of its games has been played, and the week before isn't over.
    Ahead,
}

/// The weeks there are to pick, in order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Weeks {
    past: Vec<ArchiveWeek>,
    /// The live guide's week; `None` in the playoffs.
    now: Option<ArchiveWeek>,
    ahead: Vec<ArchiveWeek>,
}

impl Weeks {
    /// Past weeks from the archive and those to come, around the live
    /// guide's own. An index that isn't in yet, or can't be read, offers
    /// nothing.
    pub fn new(
        now: Option<ArchiveWeek>,
        archive: Option<&ArchiveIndex>,
        ahead: Option<&ArchiveIndex>,
    ) -> Self {
        let listed = |index: Option<&ArchiveIndex>, span: Span| {
            let mut weeks: Vec<ArchiveWeek> = index
                .map(|index| index.weeks.clone())
                .unwrap_or_default()
                .into_iter()
                .filter(|week| span_of(*week, now) == span)
                .collect();
            weeks.sort_unstable();
            weeks.dedup();
            weeks
        };
        Self {
            past: listed(archive, Span::Past),
            now,
            ahead: listed(ahead, Span::Ahead),
        }
    }

    /// Every week, earliest first; `None` is the one being played.
    fn all(&self) -> Vec<Option<ArchiveWeek>> {
        let past = self.past.iter().copied().map(Some);
        let ahead = self.ahead.iter().copied().map(Some);
        past.chain([None]).chain(ahead).collect()
    }

    /// Whether `week` is one of those beside the live guide's own, and so
    /// has a page of its own at Standings, Injuries and Stats.
    pub fn offers(&self, week: ArchiveWeek) -> bool {
        self.past.contains(&week) || self.ahead.contains(&week)
    }

    /// The weeks before and after `picked`; the outer `None` is the end of
    /// the list. A week that isn't in it has neither.
    fn beside(
        &self,
        picked: Option<ArchiveWeek>,
    ) -> (Option<Option<ArchiveWeek>>, Option<Option<ArchiveWeek>>) {
        let all = self.all();
        let Some(at) = all.iter().position(|week| *week == picked) else {
            return (None, None);
        };
        let before = at.checked_sub(1).and_then(|at| all.get(at).copied());
        (before, all.get(at + 1).copied())
    }
}

/// Where `week` is when the live guide is for `now`. In the playoffs, every
/// week is over.
pub fn span_of(week: ArchiveWeek, now: Option<ArchiveWeek>) -> Span {
    match now {
        Some(now) if week == now => Span::Now,
        Some(now) if week > now => Span::Ahead,
        _ => Span::Past,
    }
}

/// How far the week of `guide` has come ([`words::status`]).
pub fn status(guide: &Rooting) -> String {
    let rows = kickoff_order(&guide.games, &guide.played);
    let first = rows.first().map_or_else(String::new, |row| {
        kickoff::day_label(row.id(), row.gameday(), row.gametime())
    });
    words::status(guide.played.len(), rows.len(), &first)
}

/// The bar: an arrow each way, the picker and the week's status.
#[component]
pub fn WeekBar(
    weeks: Weeks,
    /// The week being played, as the guide heads it.
    now_when: String,
    /// How far the picked week has come; empty until its guide is in.
    status: String,
    /// The picked week, or `None` for the one being played.
    picked: Option<ArchiveWeek>,
    showing: Signal<Option<ArchiveWeek>>,
) -> Element {
    let name = |week: Option<ArchiveWeek>| {
        week.map_or_else(
            || words::now_option(&now_when),
            |week| words::option(week.week),
        )
    };
    let (before, after) = weeks.beside(picked);
    let all = weeks.all();
    let selected = picked.map(ArchiveWeek::value).unwrap_or_default();
    let arrow = |to: Option<Option<ArchiveWeek>>, none: &str, icon: IconName| {
        let label = to.map_or_else(|| none.to_string(), |week| words::go_to(&name(week)));
        rsx! {
            button {
                r#type: "button",
                class: "week-step",
                aria_label: "{label}",
                disabled: to.is_none(),
                onclick: move |_| {
                    if let Some(week) = to {
                        view::show_week(showing, week);
                    }
                },
                Icon { name: icon }
            }
        }
    };
    rsx! {
        div { class: "week-bar",
            {arrow(before, words::NO_EARLIER, IconName::ChevronLeft)}
            select {
                class: "week-picker",
                aria_label: words::PICKER,
                value: "{selected}",
                onchange: move |event| {
                    view::show_week(showing, ArchiveWeek::from_value(&event.value()));
                },
                // A link can name a week that isn't offered.
                if let Some(week) = picked.filter(|_| !all.contains(&picked)) {
                    option { value: "{week.value()}", selected: true, {words::option(week.week)} }
                }
                for week in all.clone() {
                    option {
                        key: "{week.map(ArchiveWeek::value).unwrap_or_default()}",
                        value: "{week.map(ArchiveWeek::value).unwrap_or_default()}",
                        selected: week == picked,
                        "{name(week)}"
                    }
                }
            }
            {arrow(after, words::NO_LATER, IconName::ChevronRight)}
            span { class: "ds-num week-status", role: "status", "{status}" }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn week(week: u8) -> ArchiveWeek {
        ArchiveWeek { season: 2026, week }
    }

    fn index(weeks: &[ArchiveWeek]) -> ArchiveIndex {
        ArchiveIndex {
            weeks: weeks.to_vec(),
        }
    }

    #[test]
    fn the_weeks_go_in_order_around_the_one_being_played() {
        // The archive can already have this week, and /ahead still have it.
        let archive = index(&[week(11), week(2), week(12), week(2)]);
        let ahead = index(&[week(12), week(14), week(13)]);
        let weeks = Weeks::new(Some(week(12)), Some(&archive), Some(&ahead));
        assert_eq!(
            weeks.all(),
            [
                Some(week(2)),
                Some(week(11)),
                None,
                Some(week(13)),
                Some(week(14))
            ]
        );
        assert_eq!(
            weeks.beside(None),
            (Some(Some(week(11))), Some(Some(week(13))))
        );
        assert_eq!(weeks.beside(Some(week(13))).0, Some(None));
        assert_eq!(weeks.beside(Some(week(14))).1, None);
        assert_eq!(weeks.beside(Some(week(9))), (None, None));
        assert!(weeks.offers(week(11)) && weeks.offers(week(13)));
        // This week is the pages without one; week 9 has none.
        assert!(!weeks.offers(week(12)) && !weeks.offers(week(9)));
    }

    #[test]
    fn in_the_playoffs_every_week_is_over() {
        let archive = index(&[week(18)]);
        let weeks = Weeks::new(None, Some(&archive), Some(&index(&[])));
        assert_eq!(weeks.all(), [Some(week(18)), None]);
        assert_eq!(span_of(week(18), None), Span::Past);
        assert_eq!(span_of(week(17), Some(week(16))), Span::Ahead);
        assert_eq!(span_of(week(16), Some(week(16))), Span::Now);
    }
}
