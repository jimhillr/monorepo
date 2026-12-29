//! Where a fan can follow a game play by play (BEAR-028): the picked team's
//! own site for its games, home or away, the home team's for the rest, and
//! NFL.com where the club's site has no page we know the address of.
//!
//! We only link: nothing here reads those sites, whose terms rule them out
//! as a source (decision 0015). Clubs name their pages by hand, each its own
//! way, so [`club_page`] holds only addresses seen on that club's 2026 pages,
//! and other seasons go to NFL.com until someone looks again
//! (`issues/play-by-play-links-each-season.md`). Shared with the prerendered
//! pages (`cli/src/main.rs`).

use bear_down_core::names::nickname;

/// The link's words, on every game.
pub const LABEL: &str = "Play by play";

/// The season whose club pages [`club_page`] knows.
const SEASON: u16 = 2026;
/// The regular season's last week; the playoffs' rounds count on from it.
const LAST_WEEK: u8 = 18;

/// A game's link.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Link {
    pub url: String,
    /// Its name for a screen reader, which hears one a game.
    pub name: String,
}

/// The link of game `id` (`2026_17_DET_CHI`) for a fan of `team`, or `None`
/// when the id names no season, week and teams.
pub fn link(id: &str, team: &str) -> Option<Link> {
    let mut parts = id.split('_');
    let season: u16 = parts.next()?.parse().ok()?;
    let week: u8 = parts.next()?.parse().ok()?;
    let (away, home) = (parts.next()?, parts.next()?);
    let club = if team == away { away } else { home };
    let page = (season == SEASON && week <= LAST_WEEK)
        .then(|| club_page(club, week, &slug(away), &slug(home), club == home))
        .flatten();
    Some(Link {
        url: page.unwrap_or_else(|| league_page(season, week, &slug(away), &slug(home))),
        name: format!("{LABEL}, {} at {}", nickname(away), nickname(home)),
    })
}

/// A team's name in an address: "bears", "49ers".
fn slug(team: &str) -> String {
    nickname(team).to_lowercase()
}

/// The game's page on NFL.com.
fn league_page(season: u16, week: u8, away: &str, home: &str) -> String {
    let part = match week.checked_sub(LAST_WEEK) {
        Some(round) if round > 0 => format!("post-{round}"),
        _ => format!("reg-{week}"),
    };
    format!("https://www.nfl.com/games/{away}-at-{home}-{season}-{part}")
}

/// The game's page on `club`'s site, `at_home` or away. `None` where we have
/// not seen this season's address: the Giants' and Commanders' at all, and
/// some clubs' for only one of the two.
fn club_page(club: &str, week: u8, away: &str, home: &str, at_home: bool) -> Option<String> {
    let at = format!("{away}-at-{home}");
    let (own, other) = if at_home { (home, away) } else { (away, home) };
    let own_first = format!("{own}-{}-{other}", if at_home { "vs" } else { "at" });
    let page = match (club, at_home) {
        ("ARI", _) => format!("azcardinals.com/game-day/2026/week{week}/{at}/"),
        ("ATL", _) => {
            format!("atlantafalcons.com/game-day/2026/reg-week{week}/{own_first}/play-by-play")
        }
        ("BAL", _) => format!("baltimoreravens.com/game-day/2026/reg-week{week}/{at}/play-by-play"),
        ("BUF", _) => format!("buffalobills.com/game-day/2026/reg-week{week}/{at}/"),
        ("CAR", _) => format!("panthers.com/gameday/2026/week{week}"),
        ("CHI", _) => format!("chicagobears.com/game-day/2026/reg-week{week}/{at}/"),
        ("CIN", _) => {
            format!("bengals.com/game-day/2026/regular-season/week-{week}-{other}/play-by-play")
        }
        ("CLE", _) => {
            format!("clevelandbrowns.com/game-day/2026/reg-week{week}/{own_first}/play-by-play")
        }
        ("DAL", _) => format!("dallascowboys.com/game-day/2026/season/{at}/"),
        ("DEN", _) => format!("denverbroncos.com/game-day/2026/reg/{at}"),
        ("DET", true) => {
            format!("detroitlions.com/game-day/2026/reg-week{week}/{away}-vs-{home}/")
        }
        ("DET", false) => format!("detroitlions.com/game-day/2026/reg-week{week}/{at}/"),
        ("GB", _) => format!("packers.com/game-day/2026/reg-week{week}/{own_first}/play-by-play"),
        ("HOU", _) => {
            format!("houstontexans.com/gameday/2026/week-{week}-{own_first}/play-by-play")
        }
        ("IND", _) => format!("colts.com/game-day/2026/reg-week{week}/{at}/"),
        ("JAX", _) => format!("jaguars.com/game-day/2026/reg-week{week}/{at}/"),
        ("KC", false) => format!("chiefs.com/game-day/2026/reg-week{week}/{at}/"),
        ("LA", _) => format!("therams.com/game-day/2026/reg-week-{week}/{at}/"),
        ("LAC", false) => format!("chargers.com/game-day/2026/reg-week{week}/{at}/"),
        ("LV", false) => format!("raiders.com/game-day/2026/reg-week{week}/{at}/"),
        ("MIA", false) => format!("miamidolphins.com/game-day/2026/regular/{at}/"),
        ("MIN", _) => format!("vikings.com/game-day/2026/{other}-reg-week{week}/"),
        ("NE", _) => format!("patriots.com/game-day/2026/reg-week{week}/{at}/play-by-play"),
        // The Saints put a home opponent "at" and an away one "vs".
        ("NO", true) => {
            format!("neworleanssaints.com/game-day/2026/reg-week{week}/{at}/play-by-play")
        }
        ("NO", false) => format!(
            "neworleanssaints.com/game-day/2026/reg-week{week}/{home}-vs-{away}/play-by-play"
        ),
        ("NYJ", _) => format!("newyorkjets.com/game-day/2026/reg-week{week}/{at}/"),
        ("PHI", true) => {
            format!("philadelphiaeagles.com/game-day/2026/reg-week{week}/{at}/play-by-play")
        }
        ("PIT", true) => format!("steelers.com/game-day/2026/week{week}/{at}/"),
        ("SEA", _) => format!("seahawks.com/game-day/2026/reg-week{week}/{own_first}/play-by-play"),
        ("SF", _) => format!("49ers.com/game-day/2026/reg-week{week}/{at}/"),
        ("TB", true) => format!("buccaneers.com/game-day/2026/reg-week{week}/{at}/"),
        ("TEN", _) => format!("tennesseetitans.com/game-day/2026/reg-week{week}/{at}/"),
        _ => return None,
    };
    Some(format!("https://www.{page}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn url(id: &str, team: &str) -> String {
        link(id, team).map_or_else(String::new, |link| link.url)
    }

    #[test]
    fn play_by_play_is_the_picked_teams_then_the_home_teams_then_the_leagues() {
        // Its own game, home and away.
        assert_eq!(
            url("2026_17_DET_CHI", "CHI"),
            "https://www.chicagobears.com/game-day/2026/reg-week17/lions-at-bears/"
        );
        assert_eq!(
            url("2026_18_CHI_MIN", "CHI"),
            "https://www.chicagobears.com/game-day/2026/reg-week18/bears-at-vikings/"
        );
        // Somebody else's: the home team's.
        assert_eq!(
            url("2026_18_CHI_MIN", "GB"),
            "https://www.vikings.com/game-day/2026/bears-reg-week18/"
        );
        // No page we know on the club's site.
        assert_eq!(
            url("2026_18_PHI_NYG", "CHI"),
            "https://www.nfl.com/games/eagles-at-giants-2026-reg-18"
        );
        assert_eq!(
            url("2026_17_WAS_JAX", "WAS"),
            "https://www.nfl.com/games/commanders-at-jaguars-2026-reg-17"
        );
    }

    #[test]
    fn play_by_play_addresses_are_ones_seen_on_the_clubs_sites() {
        for (id, team, seen) in [
            (
                "2026_16_ARI_NO",
                "ARI",
                "azcardinals.com/game-day/2026/week16/cardinals-at-saints/",
            ),
            (
                "2026_16_TB_ATL",
                "ATL",
                "atlantafalcons.com/game-day/2026/reg-week16/falcons-vs-buccaneers/play-by-play",
            ),
            (
                "2026_16_CLE_BAL",
                "BAL",
                "baltimoreravens.com/game-day/2026/reg-week16/browns-at-ravens/play-by-play",
            ),
            (
                "2026_17_BUF_MIA",
                "BUF",
                "buffalobills.com/game-day/2026/reg-week17/bills-at-dolphins/",
            ),
            ("2026_09_DEN_CAR", "CAR", "panthers.com/gameday/2026/week9"),
            (
                "2026_17_BAL_CIN",
                "CIN",
                "bengals.com/game-day/2026/regular-season/week-17-ravens/play-by-play",
            ),
            (
                "2026_13_CIN_CLE",
                "CLE",
                "clevelandbrowns.com/game-day/2026/reg-week13/browns-vs-bengals/play-by-play",
            ),
            (
                "2026_18_DAL_WAS",
                "DAL",
                "dallascowboys.com/game-day/2026/season/cowboys-at-commanders/",
            ),
            (
                "2026_13_MIA_DEN",
                "DEN",
                "denverbroncos.com/game-day/2026/reg/dolphins-at-broncos",
            ),
            (
                "2026_07_GB_DET",
                "DET",
                "detroitlions.com/game-day/2026/reg-week7/packers-vs-lions/",
            ),
            (
                "2026_12_GB_LA",
                "GB",
                "packers.com/game-day/2026/reg-week12/packers-at-rams/play-by-play",
            ),
            (
                "2026_16_HOU_PHI",
                "HOU",
                "houstontexans.com/gameday/2026/week-16-texans-at-eagles/play-by-play",
            ),
            (
                "2026_18_JAX_IND",
                "IND",
                "colts.com/game-day/2026/reg-week18/jaguars-at-colts/",
            ),
            (
                "2026_17_WAS_JAX",
                "JAX",
                "jaguars.com/game-day/2026/reg-week17/commanders-at-jaguars/",
            ),
            (
                "2026_17_KC_LAC",
                "KC",
                "chiefs.com/game-day/2026/reg-week17/chiefs-at-chargers/",
            ),
            (
                "2026_17_LA_TB",
                "LA",
                "therams.com/game-day/2026/reg-week-17/rams-at-buccaneers/",
            ),
            (
                "2026_16_WAS_MIN",
                "MIN",
                "vikings.com/game-day/2026/commanders-reg-week16/",
            ),
            (
                "2026_17_DEN_NE",
                "NE",
                "patriots.com/game-day/2026/reg-week17/broncos-at-patriots/play-by-play",
            ),
            (
                "2026_16_ARI_NO",
                "NO",
                "neworleanssaints.com/game-day/2026/reg-week16/cardinals-at-saints/play-by-play",
            ),
            (
                "2026_15_NO_TB",
                "NO",
                "neworleanssaints.com/game-day/2026/reg-week15/buccaneers-vs-saints/play-by-play",
            ),
            (
                "2026_07_DAL_PHI",
                "PHI",
                "philadelphiaeagles.com/game-day/2026/reg-week7/cowboys-at-eagles/play-by-play",
            ),
            (
                "2026_03_CIN_PIT",
                "PIT",
                "steelers.com/game-day/2026/week3/bengals-at-steelers/",
            ),
            (
                "2026_17_SEA_CAR",
                "SEA",
                "seahawks.com/game-day/2026/reg-week17/seahawks-at-panthers/play-by-play",
            ),
            (
                "2026_17_PHI_SF",
                "SF",
                "49ers.com/game-day/2026/reg-week17/eagles-at-49ers/",
            ),
            (
                "2026_17_LA_TB",
                "TB",
                "buccaneers.com/game-day/2026/reg-week17/rams-at-buccaneers/",
            ),
        ] {
            assert_eq!(url(id, team), format!("https://www.{seen}"), "{id}");
        }
    }

    #[test]
    fn play_by_play_in_the_playoffs_and_other_seasons_is_on_nfl_com() {
        assert_eq!(
            url("2026_19_GB_CHI", "CHI"),
            "https://www.nfl.com/games/packers-at-bears-2026-post-1"
        );
        assert_eq!(
            url("2027_01_GB_CHI", "CHI"),
            "https://www.nfl.com/games/packers-at-bears-2027-reg-1"
        );
        assert_eq!(link("not a game", "CHI"), None);
    }

    #[test]
    fn the_link_names_its_game() {
        let name = link("2026_17_DET_CHI", "GB").map(|link| link.name);
        assert_eq!(name.as_deref(), Some("Play by play, Lions at Bears"));
    }
}
