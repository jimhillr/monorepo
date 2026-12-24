//! Each team's fan rallying cry (decision 0014), from `bear_down_core`,
//! which the prerendered page shares. The tests that check them against
//! the team list, `Dioxus.toml` and `docs/team-cries.md` stay here.

pub use bear_down_core::cries::{place_title, words};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::teams;
    use bear_down_core::cries::{ALL, title};

    #[test]
    fn every_team_has_one_cry_in_picker_order() {
        let order: Vec<&str> = ALL.iter().map(|cry| cry.team).collect();
        assert_eq!(order, teams::ALL);
        assert!(ALL.iter().all(|cry| !cry.words.trim().is_empty()));
    }

    #[test]
    fn the_bears_keep_the_app_title() {
        assert_eq!(words("CHI"), "Bear Down");
        assert_eq!(
            title("CHI"),
            "Bear Down: which NFL games to root for this week"
        );
        assert!(include_str!("../Dioxus.toml").contains(&format!("title = \"{}\"", title("CHI"))));
        assert_eq!(words("XYZ"), "Bear Down");
    }

    #[test]
    fn titles_read_as_a_sentence() {
        assert_eq!(
            title("CIN"),
            "Who Dey: which NFL games to root for this week"
        );
        assert_eq!(
            title("LA"),
            "Whose House? Rams House! Which NFL games to root for this week"
        );
    }

    #[test]
    fn every_cry_is_sourced_in_the_docs() {
        let doc = include_str!("../../docs/team-cries.md");
        for cry in ALL {
            let row = format!("| {} | {} |", teams::name(cry.team), cry.words);
            assert!(doc.contains(&row), "docs/team-cries.md has no row {row}");
        }
    }

    #[test]
    fn fans_cries_are_most_of_them() {
        // decision 0014: fans' own cries first, a team slogan last.
        let doc = include_str!("../../docs/team-cries.md");
        let fans = doc.lines().filter(|l| l.contains("| Fans | [")).count();
        let team = doc.lines().filter(|l| l.contains("| Team | [")).count();
        assert!(fans > ALL.len() / 2, "only {fans} cries are the fans' own");
        assert!(team <= 4, "{team} cries are team slogans");
    }
}
