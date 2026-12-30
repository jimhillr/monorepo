//! The site's one menu (decision 0021): the same nine places, in the same
//! order and words, on every page. The web app draws it from [`ITEMS`];
//! the prerendered guide and the static pages (standings, matchups, injuries,
//! stats, help, money) write it with [`html`], so the menu never differs between
//! them.

use crate::{BEARS, names};

/// A place the menu links to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// This week's rooting guide, the page the site opens on.
    Picks,
    /// The team's rivals in one list, the biggest threat first.
    Threats,
    /// Every game of the week, in kickoff order.
    Schedule,
    /// The cheapest way to watch the team's remaining games.
    Watch,
    /// The standings page.
    Standings,
    /// Who the team can still meet in the playoffs, or every team's page
    /// when no team is known.
    Matchups,
    /// The injury reports page.
    Injuries,
    /// The team's stats page, or the league's when no team is known.
    Stats,
    /// What the model uses, what it can't see and how accurate it has been.
    How,
}

/// Every place, in the menu's order.
pub const ITEMS: [Place; 9] = [
    Place::Picks,
    Place::Threats,
    Place::Schedule,
    Place::Watch,
    Place::Standings,
    Place::Matchups,
    Place::Injuries,
    Place::Stats,
    Place::How,
];

impl Place {
    /// The menu's word for the place.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Picks => "Picks",
            Self::Threats => "Threats",
            Self::Schedule => "Schedule",
            Self::Watch => "Watch",
            Self::Standings => "Standings",
            Self::Matchups => "Matchups",
            Self::Injuries => "Injuries",
            Self::Stats => "Stats",
            Self::How => "How it works",
        }
    }

    /// The `?view=` value older links used for a place inside the web app,
    /// before each had a page of its own (decision 0021, step 5); `None`
    /// for the rooting guide and the static pages. Those links still work.
    #[must_use]
    pub fn view(self) -> Option<&'static str> {
        match self {
            Self::Threats => Some("threats"),
            Self::Schedule => Some("schedule"),
            Self::Watch => Some("watch"),
            Self::How => Some("how"),
            Self::Picks | Self::Standings | Self::Matchups | Self::Injuries | Self::Stats => None,
        }
    }

    /// The place's address, without the team.
    #[must_use]
    pub fn path(self) -> &'static str {
        match self {
            Self::Picks => "/",
            Self::Threats => "/threats",
            Self::Schedule => "/schedule",
            Self::Watch => "/watch",
            Self::Standings => "/standings",
            Self::Matchups => "/matchups",
            Self::Injuries => "/injuries",
            Self::Stats => "/stats",
            Self::How => "/how-it-works",
        }
    }

    /// The file `bear_down page` writes for one of the app's own places,
    /// with the place prerendered (`schedule.html`, served at `/schedule`);
    /// `None` for the rooting guide, which is `index.html`, and for the
    /// static pages.
    #[must_use]
    pub fn file(self) -> Option<&'static str> {
        match self {
            Self::Threats => Some("threats.html"),
            Self::Schedule => Some("schedule.html"),
            Self::Watch => Some("watch.html"),
            Self::How => Some("how-it-works.html"),
            Self::Picks | Self::Standings | Self::Matchups | Self::Injuries | Self::Stats => None,
        }
    }

    /// The app's own place at the address `path`, with or without `.html`
    /// or a trailing slash; `None` for any other address. A team's own page
    /// (`/teams/DET`) is its rooting guide.
    #[must_use]
    pub fn from_path(path: &str) -> Option<Self> {
        if team_from_path(path).is_some() {
            return Some(Self::Picks);
        }
        let path = path.strip_suffix(".html").unwrap_or(path);
        let path = match path.trim_end_matches('/') {
            "" | "/index" => "/",
            path => path,
        };
        ITEMS
            .into_iter()
            .find(|place| place.in_app() && place.path() == path)
    }

    /// Whether the web app shows the place itself, without loading a page.
    #[must_use]
    pub fn in_app(self) -> bool {
        matches!(
            self,
            Self::Picks | Self::Threats | Self::Schedule | Self::Watch | Self::How
        )
    }

    /// Where the place is, for `team`'s fan: the rooting guide is the
    /// team's own page, every other place keeps the team in
    /// the address (none for the Bears, the default), the injuries page
    /// opens on the team's game and the stats page on the team. With no
    /// team (a page for the whole league) the links are the plain ones. The
    /// matchups page is the team's own, as the stats page is.
    #[must_use]
    pub fn href(self, team: Option<&str>) -> String {
        match (self, team) {
            (Self::Picks, Some(team)) => team_path(team),
            (Self::Injuries, Some(team)) => {
                let game = format!("{}#{}", self.path(), team.to_ascii_lowercase());
                keep_team(&game, Some(team))
            }
            (Self::Stats | Self::Matchups, Some(team)) => format!("{}/{team}", self.path()),
            _ => keep_team(self.path(), team),
        }
    }

    /// [`Self::href`] for the picked `week` ("2026-15", BEAR-025). The app's
    /// own places take it as `?week=`; the static ones have a page for each
    /// week.
    #[must_use]
    pub fn href_in(self, team: Option<&str>, week: Option<&str>) -> String {
        let Some(week) = week else {
            return self.href(team);
        };
        match (self, team) {
            (Self::Stats, Some(team)) => format!("{}/{team}/{week}", self.path()),
            (Self::Injuries, Some(team)) => {
                let game = format!("{}/{week}#{}", self.path(), team.to_ascii_lowercase());
                keep_team(&game, Some(team))
            }
            (Self::Standings | Self::Injuries | Self::Stats, _) => {
                keep_team(&format!("{}/{week}", self.path()), team)
            }
            _ => {
                let href = self.href(team);
                let joiner = if href.contains('?') { '&' } else { '?' };
                format!("{href}{joiner}week={week}")
            }
        }
    }
}

/// `team`'s rooting guide: a page of its own (`/teams/DET`), written by
/// `bear_down page` with the team's name, colors and picks in it, so a
/// shared link shows them before the app runs. The Bears' is the site's
/// front page.
#[must_use]
pub fn team_path(team: &str) -> String {
    if team == BEARS {
        Place::Picks.path().to_string()
    } else {
        format!("/teams/{team}")
    }
}

/// The team whose rooting guide is at `path` (`/teams/DET`, in any case,
/// with or without `.html` or a trailing slash); `None` for any other
/// address.
#[must_use]
pub fn team_from_path(path: &str) -> Option<&'static str> {
    let path = path.strip_suffix(".html").unwrap_or(path);
    let asked = path.trim_end_matches('/').strip_prefix("/teams/")?;
    names::ALL
        .into_iter()
        .find(|team| team.eq_ignore_ascii_case(asked))
}

/// `address`, one of the site's own with or without a `#section`, with
/// `team` in its query, so the page it opens can lead back to the team's
/// guide: `/help#privacy` is `/help?team=DET#privacy`. As it is for the
/// Bears, the default, and for no team.
#[must_use]
pub fn keep_team(address: &str, team: Option<&str>) -> String {
    let Some(team) = team.filter(|team| *team != BEARS) else {
        return address.to_string();
    };
    match address.split_once('#') {
        Some((path, section)) => format!("{path}?team={team}#{section}"),
        None => format!("{address}?team={team}"),
    }
}

/// The menu as HTML, with `current` marked as the page being read, for the
/// picked `week` ([`Place::href_in`]).
#[must_use]
pub fn html(current: Option<Place>, team: Option<&str>, week: Option<&str>) -> String {
    let mut html = String::from("<nav class=\"site-nav\" aria-label=\"Site menu\"><ul>");
    for place in ITEMS {
        let here = if current == Some(place) {
            " aria-current=\"page\""
        } else {
            ""
        };
        html += &format!(
            "<li><a href=\"{}\"{here}>{}</a></li>",
            place.href_in(team, week),
            place.label()
        );
    }
    html += "</ul></nav>";
    html
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bears_links_are_the_plain_ones() {
        assert_eq!(Place::Picks.href(Some("CHI")), "/");
        assert_eq!(Place::Schedule.href(Some("CHI")), "/schedule");
        assert_eq!(Place::Threats.href(Some("CHI")), "/threats");
        assert_eq!(Place::Watch.href(None), "/watch");
        assert_eq!(Place::How.href(None), "/how-it-works");
        assert_eq!(Place::Standings.href(Some("CHI")), "/standings");
        assert_eq!(Place::Injuries.href(Some("CHI")), "/injuries#chi");
        assert_eq!(Place::Stats.href(Some("CHI")), "/stats/CHI");
        assert_eq!(Place::Matchups.href(Some("CHI")), "/matchups/CHI");
        assert_eq!(Place::Matchups.href(None), "/matchups");
        assert_eq!(Place::Injuries.href(None), "/injuries");
        assert_eq!(Place::Stats.href(None), "/stats");
    }

    #[test]
    fn another_teams_links_keep_the_team() {
        assert_eq!(Place::Picks.href(Some("DET")), "/teams/DET");
        assert_eq!(Place::Watch.href(Some("DET")), "/watch?team=DET");
        assert_eq!(Place::Threats.href(Some("DET")), "/threats?team=DET");
        assert_eq!(Place::Stats.href(Some("DET")), "/stats/DET");
        assert_eq!(Place::Matchups.href(Some("DET")), "/matchups/DET");
        assert_eq!(Place::Standings.href(Some("DET")), "/standings?team=DET");
        assert_eq!(Place::Injuries.href(Some("DET")), "/injuries?team=DET#det");
        assert_eq!(
            keep_team("/help#privacy", Some("DET")),
            "/help?team=DET#privacy"
        );
        assert_eq!(keep_team("/money", Some("CHI")), "/money");
        assert_eq!(keep_team("/help#privacy", None), "/help#privacy");
    }

    #[test]
    fn the_picked_week_is_in_every_places_link() {
        let to = |place: Place, team| place.href_in(team, Some("2026-15"));
        assert_eq!(to(Place::Picks, None), "/?week=2026-15");
        assert_eq!(to(Place::Picks, Some("DET")), "/teams/DET?week=2026-15");
        assert_eq!(
            to(Place::Watch, Some("DET")),
            "/watch?team=DET&week=2026-15"
        );
        assert_eq!(to(Place::Standings, Some("CHI")), "/standings/2026-15");
        assert_eq!(
            to(Place::Standings, Some("DET")),
            "/standings/2026-15?team=DET"
        );
        assert_eq!(
            to(Place::Injuries, Some("DET")),
            "/injuries/2026-15?team=DET#det"
        );
        assert_eq!(to(Place::Injuries, None), "/injuries/2026-15");
        assert_eq!(to(Place::Stats, Some("DET")), "/stats/DET/2026-15");
        assert_eq!(to(Place::Stats, None), "/stats/2026-15");
        for place in ITEMS {
            assert_eq!(place.href_in(Some("DET"), None), place.href(Some("DET")));
        }
    }

    #[test]
    fn every_teams_guide_has_an_address_that_names_it() {
        for team in names::ALL.into_iter().filter(|team| *team != BEARS) {
            assert_eq!(team_from_path(&team_path(team)), Some(team));
            assert_eq!(Place::from_path(&team_path(team)), Some(Place::Picks));
        }
        assert_eq!(team_path(BEARS), "/");
        for path in ["/teams/det", "/teams/DET.html", "/teams/DET/"] {
            assert_eq!(team_from_path(path), Some("DET"), "{path}");
        }
        for path in ["/", "/teams", "/teams/", "/teams/XYZ", "/stats/DET"] {
            assert_eq!(team_from_path(path), None, "{path}");
        }
    }

    #[test]
    fn each_of_the_apps_places_has_a_page_of_its_own() {
        for place in ITEMS {
            let own_page = place.file().is_some();
            assert_eq!(
                own_page,
                place.in_app() && place != Place::Picks,
                "{place:?}"
            );
            if let Some(file) = place.file() {
                assert_eq!(format!("/{file}"), format!("{}.html", place.path()));
                assert_eq!(Place::from_path(place.path()), Some(place));
                assert_eq!(Place::from_path(&format!("/{file}")), Some(place));
                assert_eq!(Place::from_path(&format!("{}/", place.path())), Some(place));
            }
        }
        assert_eq!(Place::from_path("/"), Some(Place::Picks));
        assert_eq!(Place::from_path(""), Some(Place::Picks));
        assert_eq!(Place::from_path("/index.html"), Some(Place::Picks));
        assert_eq!(Place::from_path("/standings"), None);
        assert_eq!(Place::from_path("/elsewhere"), None);
    }

    #[test]
    fn the_menu_lists_every_place_once_and_marks_the_current_one() {
        let menu = html(Some(Place::Standings), None, None);
        for place in ITEMS {
            assert_eq!(menu.matches(&format!(">{}</a>", place.label())).count(), 1);
        }
        assert_eq!(menu.matches("aria-current=\"page\"").count(), 1);
        assert!(menu.contains("<a href=\"/standings\" aria-current=\"page\">Standings</a>"));
        assert_eq!(html(None, None, None).matches("aria-current").count(), 0);
    }

    #[test]
    fn only_the_apps_own_views_are_in_app() {
        let in_app: Vec<Place> = ITEMS.into_iter().filter(|p| p.in_app()).collect();
        assert_eq!(
            in_app,
            [
                Place::Picks,
                Place::Threats,
                Place::Schedule,
                Place::Watch,
                Place::How
            ]
        );
    }
}
