//! Each team's fan rallying cry, shown as the page's heading and title when
//! the fan picks that team (decision 0014). The Bears' is the app's own
//! name. Where each cry comes from, with sources and trademark notes, is in
//! `docs/team-cries.md`; keep the two in step (a test checks it).

/// One team's cry.
#[derive(Clone, Copy, Debug)]
pub struct Cry {
    /// The nflverse abbreviation, as in `teams::ALL`.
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
    cry("MIN", "Skol"),
    cry("NE", "Let\u{2019}s Go Pats"),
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

/// The page title for `team`: its cry, then what the page is for. The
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
    use crate::teams;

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
