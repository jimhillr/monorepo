//! The site's one menu (decision 0021): the same seven places, in the same
//! order and words, on every page. The web app draws it from [`ITEMS`];
//! the prerendered guide and the static pages (standings, injuries, stats,
//! help, money) write it with [`html`], so the menu never differs between
//! them.

use crate::BEARS;

/// A place the menu links to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// This week's rooting guide, the page the site opens on.
    Picks,
    /// Every game of the week, in kickoff order.
    Schedule,
    /// The cheapest way to watch the team's remaining games.
    Watch,
    /// The standings page.
    Standings,
    /// The injury reports page.
    Injuries,
    /// The team's stats page, or the league's when no team is known.
    Stats,
    /// What the model uses, what it can't see and how accurate it has been.
    How,
}

/// Every place, in the menu's order.
pub const ITEMS: [Place; 7] = [
    Place::Picks,
    Place::Schedule,
    Place::Watch,
    Place::Standings,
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
            Self::Schedule => "Schedule",
            Self::Watch => "Watch",
            Self::Standings => "Standings",
            Self::Injuries => "Injuries",
            Self::Stats => "Stats",
            Self::How => "How it works",
        }
    }

    /// The `?view=` value of a place inside the web app; `None` for the
    /// rooting guide, the app's default, for the schedule, which has its
    /// own address ([`Place::path`]), and for the static pages.
    #[must_use]
    pub fn view(self) -> Option<&'static str> {
        match self {
            Self::Watch => Some("watch"),
            Self::How => Some("how"),
            Self::Picks | Self::Schedule | Self::Standings | Self::Injuries | Self::Stats => None,
        }
    }

    /// The page the web app shows an in-app place on: `/schedule` for the
    /// schedule, whose page has the week ahead written in (WEB-201,
    /// decision 0021 step 5), and `/` for the rest.
    #[must_use]
    pub fn path(self) -> &'static str {
        match self {
            Self::Schedule => "/schedule",
            _ => "/",
        }
    }

    /// The place an old `?view=` value named: `schedule` was the schedule's
    /// address before it had its own page, and its links still work.
    #[must_use]
    pub fn from_view(view: &str) -> Option<Self> {
        if view == "schedule" {
            return Some(Self::Schedule);
        }
        ITEMS.into_iter().find(|place| place.view() == Some(view))
    }

    /// Whether the web app shows the place itself, without loading a page.
    #[must_use]
    pub fn in_app(self) -> bool {
        matches!(self, Self::Picks | Self::Schedule | Self::Watch | Self::How)
    }

    /// Where the place is, for `team`'s fan: the app's views keep the team
    /// in the address (none for the Bears, the default), the injuries page
    /// opens on the team's game and the stats page on the team. With no
    /// team (a page for the whole league) the links are the plain ones.
    #[must_use]
    pub fn href(self, team: Option<&str>) -> String {
        let other = team.filter(|team| *team != BEARS);
        match self {
            Self::Standings => "/standings".to_string(),
            Self::Injuries => match team {
                Some(team) => format!("/injuries#{}", team.to_ascii_lowercase()),
                None => "/injuries".to_string(),
            },
            Self::Stats => match team {
                Some(team) => format!("/stats/{team}"),
                None => "/stats".to_string(),
            },
            Self::Picks | Self::Schedule | Self::Watch | Self::How => {
                let mut pairs = Vec::new();
                if let Some(team) = other {
                    pairs.push(format!("team={team}"));
                }
                if let Some(view) = self.view() {
                    pairs.push(format!("view={view}"));
                }
                if pairs.is_empty() {
                    self.path().to_string()
                } else {
                    format!("{}?{}", self.path(), pairs.join("&"))
                }
            }
        }
    }
}

/// The menu as HTML, with `current` marked as the page being read.
#[must_use]
pub fn html(current: Option<Place>, team: Option<&str>) -> String {
    let mut html = String::from("<nav class=\"site-nav\" aria-label=\"Site menu\"><ul>");
    for place in ITEMS {
        let here = if current == Some(place) {
            " aria-current=\"page\""
        } else {
            ""
        };
        html += &format!(
            "<li><a href=\"{}\"{here}>{}</a></li>",
            place.href(team),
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
        assert_eq!(Place::Watch.href(None), "/?view=watch");
        assert_eq!(Place::How.href(None), "/?view=how");
        assert_eq!(Place::Standings.href(Some("CHI")), "/standings");
        assert_eq!(Place::Injuries.href(Some("CHI")), "/injuries#chi");
        assert_eq!(Place::Stats.href(Some("CHI")), "/stats/CHI");
        assert_eq!(Place::Injuries.href(None), "/injuries");
        assert_eq!(Place::Stats.href(None), "/stats");
    }

    #[test]
    fn another_teams_links_keep_the_team() {
        assert_eq!(Place::Picks.href(Some("DET")), "/?team=DET");
        assert_eq!(Place::Watch.href(Some("DET")), "/?team=DET&view=watch");
        assert_eq!(Place::Schedule.href(Some("DET")), "/schedule?team=DET");
        assert_eq!(Place::Stats.href(Some("DET")), "/stats/DET");
    }

    #[test]
    fn the_menu_lists_every_place_once_and_marks_the_current_one() {
        let menu = html(Some(Place::Standings), None);
        for place in ITEMS {
            assert_eq!(menu.matches(&format!(">{}</a>", place.label())).count(), 1);
        }
        assert_eq!(menu.matches("aria-current=\"page\"").count(), 1);
        assert!(menu.contains("<a href=\"/standings\" aria-current=\"page\">Standings</a>"));
        assert_eq!(html(None, None).matches("aria-current").count(), 0);
    }

    #[test]
    fn old_view_links_still_name_their_place() {
        assert_eq!(Place::from_view("schedule"), Some(Place::Schedule));
        assert_eq!(Place::from_view("watch"), Some(Place::Watch));
        assert_eq!(Place::from_view("how"), Some(Place::How));
        assert_eq!(Place::from_view("standings"), None);
        assert_eq!(Place::Schedule.path(), "/schedule");
        assert_eq!(Place::Watch.path(), "/");
    }

    #[test]
    fn only_the_apps_own_views_are_in_app() {
        let in_app: Vec<Place> = ITEMS.into_iter().filter(|p| p.in_app()).collect();
        assert_eq!(
            in_app,
            [Place::Picks, Place::Schedule, Place::Watch, Place::How]
        );
    }
}
