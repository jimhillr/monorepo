//! How the filter bar reads the map (pane decision 0007, item 8): the level
//! a scope opens, and which boxes of a level it shows. The map keeps its
//! own levels, so a level is never cut down: the page fades what is outside
//! the scope.

use std::collections::BTreeSet;

use super::levels::NO_PROJECT;
use super::page::{Level, MapBox, MapPage, TOP};
use crate::scope::{Choice, REPO_WIDE, Scope};

/// What a scope shows of one level.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Shows {
    /// The IDs of the boxes shown. The others fade.
    pub boxes: BTreeSet<String>,
    /// The projects shown that deploy nothing, so they have no box.
    pub idle: Vec<String>,
}

impl Shows {
    #[must_use]
    pub fn has(&self, id: &str) -> bool {
        self.boxes.contains(id)
    }
}

/// The projects `scope` shows, by the map's names.
fn names<'a>(scope: &Scope, choices: &'a [Choice]) -> BTreeSet<&'a str> {
    let shown = scope.shown(choices).into_iter();
    shown
        .map(|name| if name == REPO_WIDE { NO_PROJECT } else { name })
        .collect()
}

/// The planes `scope` shows something of.
fn planes<'a>(scope: &Scope, choices: &'a [Choice]) -> BTreeSet<&'a str> {
    let shown = choices.iter().filter(|c| scope.has(&c.name, &c.plane));
    shown.map(|c| c.plane.as_str()).collect()
}

impl MapPage {
    /// The level the map opens on when the address names none: the one
    /// project chosen, else the one plane everything shown is in, else the
    /// planes. A project that deploys nothing has no level, so its plane
    /// opens and says so.
    #[must_use]
    pub fn opens_on(&self, scope: &Scope, choices: &[Choice]) -> &str {
        let planes = planes(scope, choices);
        let (Some(plane), 1) = (planes.first(), planes.len()) else {
            return TOP;
        };
        let names = names(scope, choices);
        let project = match (names.first(), names.len()) {
            (Some(name), 1) if !scope.projects.is_empty() => self.level(&format!("{plane}/{name}")),
            _ => None,
        };
        let level = project.or_else(|| self.level(plane));
        level.map_or(TOP, |l| l.id.as_str())
    }
}

impl Level {
    /// What `scope` shows here. When that is everything the level has of its
    /// own, the boxes next door show too: they are what it calls, and are
    /// drawn as somebody else's already.
    #[must_use]
    pub fn shows(&self, scope: &Scope, choices: &[Choice]) -> Shows {
        let names = names(scope, choices);
        let planes = planes(scope, choices);
        let inside = |b: &MapBox| {
            if self.id == TOP {
                planes.contains(b.id.as_str())
            } else {
                self.projects(b).iter().any(|p| names.contains(p))
            }
        };
        let mut own = self.boxes.iter().filter(|b| b.elsewhere.is_none());
        let whole = scope.is_all() || own.all(inside);
        let shown = self.boxes.iter().filter(|b| whole || inside(b));
        let idle = self.idle.iter().filter(|p| names.contains(p.as_str()));
        Shows {
            boxes: shown.map(|b| b.id.clone()).collect(),
            idle: idle.cloned().collect(),
        }
    }

    /// The projects a box below the planes belongs to.
    fn projects<'a>(&'a self, b: &'a MapBox) -> Vec<&'a str> {
        if let Some(part) = &b.part
            && !part.projects.is_empty()
        {
            return part.projects.iter().map(String::as_str).collect();
        }
        // A project's ID is its level. Anything else is on its home's level.
        let home = b.elsewhere.as_ref().map_or(&self.id, |home| &home.level);
        let level = if b.opens { &b.id } else { home };
        level.split_once('/').map(|(_, p)| p).into_iter().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::super::page::{Home, PartFacts};
    use super::*;

    fn a_box(id: &str, opens: bool, home: Option<&str>, projects: &[&str]) -> MapBox {
        MapBox {
            id: id.into(),
            opens,
            elsewhere: home.map(|level| Home {
                level: level.into(),
                title: level.into(),
            }),
            part: (!projects.is_empty()).then(|| PartFacts {
                projects: projects.iter().map(|p| (*p).to_owned()).collect(),
                ..PartFacts::default()
            }),
            ..MapBox::default()
        }
    }

    fn level(id: &str, boxes: Vec<MapBox>, idle: &[&str]) -> Level {
        Level {
            id: id.into(),
            boxes,
            idle: idle.iter().map(|p| (*p).to_owned()).collect(),
            ..Level::default()
        }
    }

    /// Two products and a shared service `bear` calls; `chores` deploys
    /// nothing, and one part belongs to no project.
    fn page() -> MapPage {
        let opens = |id: &str| a_box(id, true, None, &[]);
        MapPage {
            levels: vec![
                level(TOP, ["product", "shared", "dev"].map(opens).into(), &[]),
                level(
                    "product",
                    vec![
                        opens("product/bear"),
                        opens("product/cook"),
                        a_box("shared/auth", true, Some("shared"), &[]),
                    ],
                    &[],
                ),
                level(
                    "product/bear",
                    vec![
                        a_box("worker:bear", false, None, &["bear"]),
                        a_box("d1:both", false, None, &["bear", "cook"]),
                        a_box("outside:bear/scores", false, None, &[]),
                        a_box("worker:auth", false, Some("shared/auth"), &["auth"]),
                        a_box("outside:auth/mail", false, Some("shared/auth"), &[]),
                    ],
                    &[],
                ),
                level("shared", vec![opens("shared/auth")], &[]),
                level("dev", vec![opens("dev/no-project")], &["chores", "cost"]),
                level(
                    "dev/no-project",
                    vec![a_box("r2:kept", false, None, &[])],
                    &[],
                ),
            ],
            ..MapPage::default()
        }
    }

    fn choices() -> Vec<Choice> {
        [
            ("auth", "shared"),
            ("bear", "product"),
            ("chores", "dev"),
            ("cook", "product"),
            ("cost", "dev"),
            (REPO_WIDE, "dev"),
        ]
        .map(|(name, plane)| Choice {
            name: name.into(),
            plane: plane.into(),
        })
        .into()
    }

    fn scope(planes: &[&str], projects: &[&str]) -> Scope {
        Scope {
            planes: planes.iter().map(|p| (*p).to_owned()).collect(),
            projects: projects.iter().map(|p| (*p).to_owned()).collect(),
        }
    }

    #[test]
    fn a_scope_opens_the_narrowest_level_that_holds_it() {
        let (page, choices) = (page(), choices());
        let on = |planes: &[&str], projects: &[&str]| {
            page.opens_on(&scope(planes, projects), &choices).to_owned()
        };
        assert_eq!(on(&[], &[]), TOP);
        assert_eq!(on(&["product"], &[]), "product");
        assert_eq!(on(&["product", "dev"], &[]), TOP);
        assert_eq!(on(&[], &["bear"]), "product/bear");
        assert_eq!(on(&["product"], &["bear"]), "product/bear");
        assert_eq!(on(&[], &["bear", "cook"]), "product");
        assert_eq!(on(&[], &["bear", "auth"]), TOP);
        // A plane of one project is still a plane.
        assert_eq!(on(&["shared"], &[]), "shared");
        // It deploys nothing, so its plane says so.
        assert_eq!(on(&[], &["chores"]), "dev");
        assert_eq!(on(&[], &[REPO_WIDE]), "dev/no-project");
        // A project that is gone.
        assert_eq!(on(&[], &["gone"]), TOP);
    }

    fn shown(level: &str, planes: &[&str], projects: &[&str]) -> Vec<String> {
        let page = page();
        let level = page.level(level).cloned().unwrap_or_default();
        let shows = level.shows(&scope(planes, projects), &choices());
        shows.boxes.into_iter().collect()
    }

    #[test]
    fn a_level_shows_only_the_projects_chosen() {
        assert_eq!(shown(TOP, &[], &[]).len(), 3);
        assert_eq!(shown(TOP, &["shared"], &[]), ["shared"]);
        assert_eq!(shown(TOP, &[], &["bear", "chores"]), ["dev", "product"]);
        assert_eq!(shown("product", &[], &["bear"]), ["product/bear"]);
        assert_eq!(
            shown("product", &[], &["bear", "auth"]),
            ["product/bear", "shared/auth"]
        );
        assert!(shown("product", &["dev"], &[]).is_empty());
        assert_eq!(shown("dev", &[], &[REPO_WIDE]), ["dev/no-project"]);
        assert_eq!(shown("dev/no-project", &[], &[REPO_WIDE]), ["r2:kept"]);
    }

    #[test]
    fn a_level_shown_whole_keeps_what_it_calls_next_door() {
        assert_eq!(shown("product", &["product"], &[]).len(), 3);
        assert_eq!(shown("product/bear", &[], &["bear"]).len(), 5);
        // Seen from another project, only what it shares or owns shows.
        assert_eq!(shown("product/bear", &[], &["cook"]), ["d1:both"]);
        assert_eq!(
            shown("product/bear", &[], &["auth"]),
            ["outside:auth/mail", "worker:auth"]
        );
    }

    #[test]
    fn it_names_the_projects_shown_that_deploy_nothing() {
        let page = page();
        let dev = page.level("dev").cloned().unwrap_or_default();
        let chores = dev.shows(&scope(&[], &["chores"]), &choices());
        assert_eq!(chores.idle, ["chores"]);
        assert!(chores.boxes.is_empty());
        assert_eq!(dev.shows(&Scope::default(), &choices()).idle, dev.idle);
    }
}
