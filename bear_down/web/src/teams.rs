//! Team names for the nflverse abbreviations in `rooting.json`, and which
//! team's guide the page shows (decision 0011).

/// Where this browser used to remember every team it picked; the page now
/// only clears it.
pub const OLD_STORAGE_KEY: &str = "bear_down.team";

/// Where this browser keeps the team the fan starred to open on.
pub const STAR_KEY: &str = "bear_down.star";

/// The team a value names, as one of [`ALL`]: an abbreviation in any case,
/// such as `det` from `?team=det`. `None` for
/// anything else.
pub fn known(value: &str) -> Option<&'static str> {
    let value = value.trim();
    ALL.into_iter()
        .find(|team| team.eq_ignore_ascii_case(value))
}

/// The team named by `?team=` in a page's query string (`location.search`).
pub fn from_query(search: &str) -> Option<&'static str> {
    search
        .trim_start_matches('?')
        .split('&')
        .find_map(|pair| pair.strip_prefix("team="))
        .and_then(known)
}

/// The team the page opens on: the one its query string names, then the one
/// the fan `starred`, then the Bears (Jim, 2026-12-05).
pub fn opening(search: &str, starred: Option<&str>) -> &'static str {
    from_query(search)
        .or_else(|| starred.and_then(known))
        .unwrap_or(bear_down_core::BEARS)
}

/// The team's guide on this site: `/rooting.json` for the Bears, whose
/// guide it has always been, and `/teams/<team>.json` for every other team.
pub fn guide_path(team: &str) -> String {
    if team == bear_down_core::BEARS {
        "/rooting.json".to_string()
    } else {
        format!("/teams/{team}.json")
    }
}

/// The query string that links to `team`'s guide: none for the Bears, the
/// page's default, unless the fan `starred` another team, which a plain
/// address would open on.
pub fn query(team: &str, starred: Option<&str>) -> String {
    if team == bear_down_core::BEARS && opening("", starred) == team {
        String::new()
    } else {
        format!("?team={team}")
    }
}

/// The team's color variant of the "bears" theme, set as `data-variant` on
/// `<html>`: the lowercase abbreviation, or `None` for the Bears, whose
/// colors are the theme itself (`design/theme.toml`, decision 0012).
pub fn variant(team: &str) -> Option<String> {
    (team != bear_down_core::BEARS).then(|| team.to_ascii_lowercase())
}

pub use bear_down_core::names::{ALL, name, nickname};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_known_teams() {
        assert_eq!(name("CHI"), "Chicago Bears");
        assert_eq!(name("LA"), "Los Angeles Rams");
        assert_eq!(nickname("GB"), "Packers");
        assert_eq!(nickname("SF"), "49ers");
    }

    #[test]
    fn every_team_can_be_picked_in_name_order() {
        let names: Vec<&str> = ALL.iter().map(|team| name(team)).collect();
        let mut sorted = names.clone();
        sorted.sort_unstable();
        assert_eq!(names, sorted);
        sorted.dedup();
        assert_eq!(sorted.len(), 32);
        assert!(ALL.iter().all(|team| name(team) != *team));
    }

    #[test]
    fn the_team_comes_from_the_query_and_has_its_own_file() {
        assert_eq!(from_query("?team=det"), Some("DET"));
        assert_eq!(from_query("?arm=b&team=KC"), Some("KC"));
        assert_eq!(from_query("?team=XYZ"), None);
        assert_eq!(from_query("?team=../rooting"), None);
        assert_eq!(from_query(""), None);
        assert_eq!(known(" gb "), Some("GB"));
        assert_eq!(guide_path("CHI"), "/rooting.json");
        assert_eq!(guide_path("DET"), "/teams/DET.json");
        assert_eq!(query("CHI", None), "");
        assert_eq!(query("CHI", Some("CHI")), "");
        assert_eq!(query("CHI", Some("GB")), "?team=CHI");
        assert_eq!(query("SF", None), "?team=SF");
        assert_eq!(query("SF", Some("SF")), "?team=SF");
    }

    #[test]
    fn a_link_wins_over_a_star_and_anything_unknown_opens_on_the_bears() {
        assert_eq!(opening("?team=det", None), "DET");
        assert_eq!(opening("?arm=a&team=KC", Some("GB")), "KC");
        assert_eq!(opening("?arm=a", Some("GB")), "GB");
        assert_eq!(opening("?team=XYZ", Some("GB")), "GB");
        assert_eq!(opening("?team=XYZ", None), "CHI");
        assert_eq!(opening("", Some("XYZ")), "CHI");
        assert_eq!(opening("", None), "CHI");
    }

    #[test]
    fn every_other_team_has_its_own_colors() {
        let theme = include_str!("../design/theme.toml");
        assert_eq!(variant("CHI"), None);
        for team in ALL.into_iter().filter(|t| *t != bear_down_core::BEARS) {
            let id = variant(team).unwrap();
            assert!(
                theme.contains(&format!("[variants.{id}]\nlabel = \"{}\"", name(team))),
                "{team} has no [variants.{id}] in design/theme.toml"
            );
        }
    }

    #[test]
    fn falls_back_to_the_abbreviation() {
        assert_eq!(name("XYZ"), "XYZ");
        assert_eq!(nickname("XYZ"), "XYZ");
    }
}
