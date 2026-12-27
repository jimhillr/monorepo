//! The scope in an address (pane decision 0007): `?plane=product` or
//! `?project=bear_down&project=pane`, so a link opens pane already
//! narrowed. Each plane and project is its own field. The names are folder
//! names, which need no escaping, and every other field is left as it is.

use crate::scope::{PLANES, Scope};

const PLANE: &str = "plane";
const PROJECT: &str = "project";

/// An address as its path, its fields and its `#` part, which is empty or
/// starts with the `#`.
fn parts(address: &str) -> (&str, impl Iterator<Item = &str>, &str) {
    let hash = address.find('#').unwrap_or(address.len());
    let (rest, hash) = address.split_at(hash);
    let (path, query) = rest.split_once('?').unwrap_or((rest, ""));
    (path, query.split('&').filter(|f| !f.is_empty()), hash)
}

/// Whether `field` is one of the scope's.
fn is_scope(field: &str) -> bool {
    matches!(field.split('=').next(), Some(PLANE | PROJECT))
}

impl Scope {
    /// The scope an address asks for, or `None` when it names no plane pane
    /// knows and no project.
    #[must_use]
    pub fn from_address(address: &str) -> Option<Self> {
        let mut scope = Self::default();
        for field in parts(address).1 {
            match field.split_once('=') {
                Some((PLANE, plane)) if PLANES.contains(&plane) => {
                    scope.planes.insert(plane.to_owned());
                }
                Some((PROJECT, project)) if !project.is_empty() => {
                    scope.projects.insert(project.to_owned());
                }
                _ => {}
            }
        }
        (!scope.is_all()).then_some(scope)
    }

    /// `address` asking for this scope and no other. The roll-up of
    /// everything needs no field.
    #[must_use]
    pub fn in_address(&self, address: &str) -> String {
        let (path, fields, hash) = parts(address);
        let mut query: Vec<String> = fields.filter(|f| !is_scope(f)).map(str::to_owned).collect();
        query.extend(self.planes.iter().map(|p| format!("{PLANE}={p}")));
        query.extend(self.projects.iter().map(|p| format!("{PROJECT}={p}")));
        let mark = if query.is_empty() { "" } else { "?" };
        format!("{path}{mark}{}{hash}", query.join("&"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scope(planes: &[&str], projects: &[&str]) -> Scope {
        Scope {
            planes: planes.iter().map(|p| (*p).to_owned()).collect(),
            projects: projects.iter().map(|p| (*p).to_owned()).collect(),
        }
    }

    #[test]
    fn an_address_says_what_to_show() {
        assert_eq!(
            Scope::from_address("/backlog?plane=product&project=bear_down"),
            Some(scope(&["product"], &["bear_down"]))
        );
        assert_eq!(
            Scope::from_address("/?project=pane&project=repo-wide#x"),
            Some(scope(&[], &["pane", "repo-wide"]))
        );
    }

    #[test]
    fn an_address_without_the_fields_leaves_it_to_the_browser() {
        for address in [
            "/",
            "/system?at=dev/pane",
            "/?plane=&project=",
            "/?plane=nowhere",
            "/#project=pane",
        ] {
            assert_eq!(Scope::from_address(address), None, "{address}");
        }
    }

    #[test]
    fn an_address_carries_the_scope_and_keeps_the_rest() {
        let pane = scope(&["dev"], &["chores", "pane"]);
        for (address, carried) in [
            ("/", "/?plane=dev&project=chores&project=pane"),
            (
                "/system?at=dev&vendor=Some%20Vendor",
                "/system?at=dev&vendor=Some%20Vendor&plane=dev&project=chores&project=pane",
            ),
            (
                "/health?project=cost#lights",
                "/health?plane=dev&project=chores&project=pane#lights",
            ),
        ] {
            assert_eq!(pane.in_address(address), carried);
            // Carrying it again changes nothing, and it reads back.
            assert_eq!(pane.in_address(carried), carried);
            assert_eq!(Scope::from_address(carried).as_ref(), Some(&pane));
        }
    }

    #[test]
    fn everything_takes_the_fields_out() {
        let all = Scope::default();
        assert_eq!(all.in_address("/work?plane=dev&project=pane"), "/work");
        assert_eq!(
            all.in_address("/system?project=a&at=dev#b"),
            "/system?at=dev#b"
        );
    }
}
