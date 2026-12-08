//! Which half of agent effort, product work or other work, a top-level
//! folder is in, for the backlog's split.
//!
//! A folder's `docs/project.toml` decides: `plane = "product"` or
//! `tier = "product"` is product work, any other plane or tier is other
//! work. Most folders have no `project.toml` yet, so until they do the
//! product tier comes from the table in decision 0019, the same list
//! `chores next-task` uses (`chores/src/tiers.rs`). Both copies go when
//! every project has its `project.toml` (product strategy phase 1).

use std::fs;
use std::path::Path;

use pane_model::backlog::Half;
use serde::Deserialize;

/// Decision 0019's product tier.
const FALLBACK_PRODUCTS: &[&str] = &[
    "bear_down",
    "blueeel",
    "bogan",
    "cahokia",
    "controlled_chaos",
    "cookbook",
    "homer",
    "luggage",
    "my_lang",
    "profiles",
    "psy_ents",
    "sparkhill",
    "starcraft",
];

#[derive(Deserialize)]
struct ProjectToml {
    plane: Option<String>,
    tier: Option<String>,
}

/// The half `contents` (a `docs/project.toml`) puts its project in, or
/// `None` when it says neither a plane nor a tier.
pub fn from_project_toml(contents: &str) -> Option<Half> {
    let p: ProjectToml = toml::from_str(contents).ok()?;
    let value = p.plane.or(p.tier)?;
    Some(if value == "product" {
        Half::Product
    } else {
        Half::Other
    })
}

/// The half of top-level folder `project` in the checkout at `root`.
pub fn half(root: &Path, project: &str) -> Half {
    fs::read_to_string(root.join(project).join("docs/project.toml"))
        .ok()
        .and_then(|t| from_project_toml(&t))
        .unwrap_or(if FALLBACK_PRODUCTS.contains(&project) {
            Half::Product
        } else {
            Half::Other
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plane_wins_over_tier_and_the_fallback() {
        assert_eq!(
            from_project_toml("plane = \"product\"\ntier = \"x\"\n"),
            Some(Half::Product)
        );
        assert_eq!(
            from_project_toml("tier = \"software-development-platform\"\n"),
            Some(Half::Other)
        );
        assert_eq!(from_project_toml("name = \"x\"\n"), None);
    }

    #[test]
    fn falls_back_to_the_product_tier_list() {
        let none = Path::new("/nonexistent");
        assert_eq!(half(none, "bear_down"), Half::Product);
        assert_eq!(half(none, "pane"), Half::Other);
        assert_eq!(half(none, "repo-wide"), Half::Other);
    }
}
