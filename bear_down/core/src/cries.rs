//! Each team's fan rallying cry, shown as the page's heading and title when
//! the fan picks that team (decision 0014). The Bears' is the app's own
//! name. Where each cry comes from, with sources and trademark notes, is in
//! `docs/team-cries.md`; keep the two in step (a test in the web app
//! checks it). Here so the web app and the prerendered page share them.

use crate::nav::Place;

/// One team's cry.
#[derive(Clone, Copy, Debug)]
pub struct Cry {
    /// The nflverse abbreviation, as in the web app's `teams::ALL`.
    pub team: &'static str,
    /// The cry as fans write it.
    pub words: &'static str,
}

const fn cry(team: &'static str, words: &'static str) -> Cry {
    Cry { team, words }
}

/// Every team's cry, in the order of `teams::ALL`.
pub const ALL: [Cry; 32] = [
    cry("ARI", "Bird Gang"),
    cry("ATL", "Dirty Birds"),
    cry("BAL", "Ca-Caw!"),
    cry("BUF", "Bills Mafia"),
    cry("CAR", "Keep Pounding"),
    cry("CHI", "Bear Down"),
    cry("CIN", "Who Dey"),
    cry("CLE", "Dawg Pound"),
    cry("DAL", "How \u{2019}Bout Them Cowboys!"),
    cry("DEN", "Broncos Country"),
    cry("DET", "Restore the Roar"),
    cry("GB", "Go Pack Go"),
    cry("HOU", "Bulls on Parade"),
    cry("IND", "For the Shoe"),
    cry("JAX", "DUUUVAL"),
    cry("KC", "Chiefs Kingdom"),
    cry("LV", "Raider Nation"),
    cry("LAC", "Bolt Up"),
    cry("LA", "Whose House? Rams House!"),
    cry("MIA", "Fins Up"),
    // SKOL in Younger Futhark runes (sól, kaun, úr, lögr), as on the
    // Vikings' Rivalries uniform and the stadium runestones.
    cry("MIN", "\u{16CB}\u{16B4}\u{16A2}\u{16DA}"),
    cry("NE", "#LFG"),
    cry("NO", "Who Dat"),
    cry("NYG", "Go Big Blue"),
    cry("NYJ", "J-E-T-S! Jets! Jets! Jets!"),
    cry("PHI", "Go Birds"),
    cry("PIT", "Here We Go"),
    cry("SF", "Who\u{2019}s Got It Better Than Us?"),
    cry("SEA", "Go Hawks"),
    cry("TB", "Fire the Cannons"),
    cry("TEN", "Titan Up"),
    cry("WAS", "Hail to the Commanders"),
];

/// What a team's fans shout: the page's heading for that team. The app's
/// own name for the Bears and for an unknown team.
pub fn words(team: &str) -> &'static str {
    ALL.iter()
        .find(|cry| cry.team == team)
        .map_or("Bear Down", |cry| cry.words)
}

/// The tab's title at `place` for `team`: the rooting guide's own title
/// ([`title`]), and elsewhere the place first, so tabs, history and
/// bookmarks tell the places apart (WEB-101): "Schedule: Bear Down".
#[must_use]
pub fn place_title(place: Place, team: &str) -> String {
    if place == Place::Picks {
        title(team)
    } else {
        format!("{}: {}", place.label(), words(team))
    }
}

/// The rooting guide's title for `team`: its cry, then what the page is for. The
/// Bears' is the title the page ships with (`Dioxus.toml`).
pub fn title(team: &str) -> String {
    let words = words(team);
    if words.ends_with(['!', '?']) {
        format!("{words} Which NFL games to root for this week")
    } else {
        format!("{words}: which NFL games to root for this week")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::nav::ITEMS;

    #[test]
    fn every_place_names_itself_in_the_title() {
        assert_eq!(
            place_title(Place::Picks, "CHI"),
            "Bear Down: which NFL games to root for this week"
        );
        assert_eq!(place_title(Place::Schedule, "CHI"), "Schedule: Bear Down");
        assert_eq!(place_title(Place::Threats, "CHI"), "Threats: Bear Down");
        assert_eq!(place_title(Place::Watch, "KC"), "Watch: Chiefs Kingdom");
        assert_eq!(place_title(Place::How, "XYZ"), "How it works: Bear Down");
        for cry in ALL {
            let mut titles: Vec<String> = ITEMS
                .into_iter()
                .map(|place| place_title(place, cry.team))
                .collect();
            titles.sort();
            titles.dedup();
            assert_eq!(titles.len(), ITEMS.len(), "{}", cry.team);
        }
    }
}
