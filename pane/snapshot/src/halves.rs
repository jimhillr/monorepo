//! Which half of agent effort, product work or other work, a top-level
//! folder is in, for the backlog's split.
//!
//! A folder's `docs/project.toml` decides: `plane = "product"` is product
//! work, the dev and shared planes are other work
//! (`standards/docs/planes.md`). A folder with no `project.toml` or no
//! `plane` (the root `issues/` folder, root files) is in the root plane,
//! the dev plane, so other work.

use std::fs;
use std::path::Path;

use pane_model::backlog::Half;
use serde::Deserialize;

#[derive(Deserialize)]
struct ProjectToml {
    plane: Option<String>,
}

/// The half `contents` (a `docs/project.toml`) puts its project in, or
/// `None` when it names no plane.
pub fn from_project_toml(contents: &str) -> Option<Half> {
    let p: ProjectToml = toml::from_str(contents).ok()?;
    let value = p.plane?;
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
        .unwrap_or(Half::Other)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_plane_decides() {
        assert_eq!(
            from_project_toml("plane = \"product\"\nkind = \"app\"\n"),
            Some(Half::Product)
        );
        assert_eq!(from_project_toml("plane = \"shared\"\n"), Some(Half::Other));
        assert_eq!(from_project_toml("plane = \"dev\"\n"), Some(Half::Other));
        assert_eq!(from_project_toml("name = \"x\"\n"), None);
    }

    #[test]
    fn no_project_toml_is_other_work() -> Result<(), Box<dyn std::error::Error>> {
        let root = std::env::temp_dir().join(format!("pane-halves-{}", std::process::id()));
        fs::create_dir_all(root.join("bear_down/docs"))?;
        fs::write(
            root.join("bear_down/docs/project.toml"),
            "plane = \"product\"\n",
        )?;
        assert_eq!(half(&root, "bear_down"), Half::Product);
        assert_eq!(half(&root, "pane"), Half::Other);
        assert_eq!(half(&root, "repo-wide"), Half::Other);
        fs::remove_dir_all(&root)?;
        Ok(())
    }
}
