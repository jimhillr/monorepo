//! Project planes (`standards/docs/planes.md`) and the product share that
//! `next-task` uses to keep at least half of the work on products (Jim,
//! 2026-11-28: "at least 50% of all of my claude credits are being used on
//! product work, not to let the platform work overwhelm it").
//!
//! A project's plane is `plane` in its `<project>/docs/project.toml`
//! (decision 0022). A folder with no such file, or no `plane` in it (the
//! root `issues/` folder, root files, dot folders), is in the root plane,
//! the dev plane, as the merge gate judges it.

use std::fs;
use std::path::Path;
use std::process::Command;

use serde::{Deserialize, Serialize};

/// Who a project serves (`standards/docs/planes.md`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Plane {
    Dev,
    Shared,
    Product,
}

impl Plane {
    /// The id used in `project.toml` and reports.
    pub fn id(self) -> &'static str {
        match self {
            Self::Dev => "dev",
            Self::Shared => "shared",
            Self::Product => "product",
        }
    }

    /// The half of Jim's split this plane is in.
    pub fn half(self) -> Half {
        if self == Self::Product {
            Half::Product
        } else {
            Half::Other
        }
    }
}

/// The two halves Jim balances in `genai/priorities.toml`: the product
/// plane, and other work (the dev and shared planes).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Half {
    Product,
    Other,
}

#[derive(Deserialize)]
struct ProjectToml {
    plane: Option<Plane>,
}

/// Which plane a top-level folder is in. `None` (the root `issues/`
/// folder, root files) is the dev plane.
pub fn plane(root: &Path, project: Option<&str>) -> Plane {
    project
        .and_then(|p| fs::read_to_string(root.join(p).join("docs/project.toml")).ok())
        .and_then(|t| toml::from_str::<ProjectToml>(&t).ok())
        .and_then(|p| p.plane)
        .unwrap_or(Plane::Dev)
}

/// Which half a top-level folder is in.
pub fn half(root: &Path, project: Option<&str>) -> Half {
    plane(root, project).half()
}

/// Which plane one change (a commit's file list) is in: the plane with
/// the most files; on a tie the stricter one (dev, then shared). Files at
/// the repo root or in dot folders are in the dev plane.
pub fn plane_of_files(root: &Path, files: &[String]) -> Plane {
    let mut counts = Counts::default();
    for f in files {
        let project = f.split_once('/').map(|(top, _)| top);
        let project = project.filter(|p| !p.starts_with('.') && *p != "issues");
        counts.add(plane(root, project));
    }
    counts.most()
}

/// How many threads or PRs are in each plane.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Counts {
    pub product: usize,
    pub dev: usize,
    pub shared: usize,
}

impl Counts {
    pub fn add(&mut self, plane: Plane) {
        match plane {
            Plane::Product => self.product += 1,
            Plane::Dev => self.dev += 1,
            Plane::Shared => self.shared += 1,
        }
    }

    /// Dev and shared together: the other half.
    pub fn other(self) -> usize {
        self.dev + self.shared
    }

    fn most(self) -> Plane {
        if self.product > self.dev.max(self.shared) {
            Plane::Product
        } else if self.shared > self.dev {
            Plane::Shared
        } else {
            Plane::Dev
        }
    }

    fn describe(self) -> String {
        format!(
            "{} product plane, {} dev plane, {} shared plane",
            self.product, self.dev, self.shared
        )
    }
}

/// The recent split of work, from the threads working now and the PRs
/// merged lately.
#[derive(Debug, Default, Clone, Serialize)]
pub struct Balance {
    pub working: Counts,
    pub merged: Counts,
    /// How many days of `main` history the merged counts cover.
    pub days: u32,
}

/// Jim's floor: at least this share of work on products.
pub const PRODUCT_FLOOR: f64 = 0.5;

fn share(c: Counts) -> Option<f64> {
    let total = c.product + c.other();
    #[allow(clippy::cast_precision_loss)]
    (total > 0).then_some(c.product as f64 / total as f64)
}

impl Balance {
    /// The product share: the mean of the working threads' share and the
    /// merged PRs' share, each counted only when it has any. Threads are
    /// where credits go now; merged PRs show where they went this week.
    pub fn product_share(&self) -> Option<f64> {
        let parts: Vec<f64> = [share(self.working), share(self.merged)]
            .into_iter()
            .flatten()
            .collect();
        #[allow(clippy::cast_precision_loss)]
        (!parts.is_empty()).then(|| parts.iter().sum::<f64>() / parts.len() as f64)
    }

    /// True when the next pick should be a product issue if one qualifies.
    pub fn wants_product(&self) -> bool {
        self.product_share().is_some_and(|s| s < PRODUCT_FLOOR)
    }

    /// Count a new pick as a working thread.
    pub fn add_working(&mut self, plane: Plane) {
        self.working.add(plane);
    }

    /// One line for the report.
    pub fn describe(&self) -> String {
        let pct = self
            .product_share()
            .map_or_else(|| "unknown".to_string(), |s| format!("{:.0}%", s * 100.0));
        format!(
            "product share {pct} (working threads: {}; PRs merged in the last {} days: {}; floor {:.0}%)",
            self.working.describe(),
            self.days,
            self.merged.describe(),
            PRODUCT_FLOOR * 100.0
        )
    }
}

/// Count working threads by plane from their projects (`repo` or an
/// `epic:` name means the root `issues/` folder, so the dev plane).
pub fn count_working(root: &Path, working: &[String], balance: &mut Balance) {
    for w in working {
        let w = w.trim().trim_end_matches('/');
        if w.is_empty() {
            continue;
        }
        let project = w.split('/').next().filter(|p| {
            !(p.starts_with("epic:") || *p == "repo" || *p == "issues" || p.starts_with('.'))
        });
        balance.add_working(plane(root, project));
    }
}

/// Count the commits on `HEAD` in the last `days` days by plane. Squash
/// merges make one commit per PR. A missing git or a shallow clone gives
/// smaller counts, never an error.
pub fn count_merged(root: &Path, days: u32, balance: &mut Balance) {
    balance.days = days;
    let Ok(out) = Command::new("git")
        .arg("-C")
        .arg(root)
        .args([
            "log",
            &format!("--since={days}.days"),
            "--no-merges",
            "--name-only",
            "--format=%x00",
        ])
        .output()
    else {
        return;
    };
    if !out.status.success() {
        return;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    for commit in text.split('\0') {
        let files: Vec<String> = commit
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .map(str::to_string)
            .collect();
        if files.is_empty() {
            continue;
        }
        balance.merged.add(plane_of_files(root, &files));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project(root: &Path, name: &str, toml: &str) -> anyhow::Result<()> {
        fs::create_dir_all(root.join(name).join("docs"))?;
        fs::write(root.join(name).join("docs/project.toml"), toml)?;
        Ok(())
    }

    #[test]
    fn planes_come_from_project_toml() -> anyhow::Result<()> {
        let dir = tempfile::tempdir()?;
        let root = dir.path();
        project(root, "cookbook", "plane = \"product\"\nkind = \"app\"\n")?;
        project(root, "auth_sdk", "plane = \"shared\"\n")?;
        project(root, "pane", "plane = \"dev\"\n")?;
        project(root, "old", "status = \"active\"\n")?;
        assert_eq!(plane(root, Some("cookbook")), Plane::Product);
        assert_eq!(plane(root, Some("auth_sdk")), Plane::Shared);
        assert_eq!(plane(root, Some("pane")), Plane::Dev);
        assert_eq!(plane(root, Some("old")), Plane::Dev);
        assert_eq!(plane(root, Some("missing")), Plane::Dev);
        assert_eq!(plane(root, None), Plane::Dev);
        assert_eq!(half(root, Some("cookbook")), Half::Product);
        assert_eq!(half(root, Some("auth_sdk")), Half::Other);
        Ok(())
    }

    #[test]
    fn a_change_takes_the_plane_with_more_files() -> anyhow::Result<()> {
        let dir = tempfile::tempdir()?;
        let root = dir.path();
        project(root, "cookbook", "plane = \"product\"\n")?;
        project(root, "auth_sdk", "plane = \"shared\"\n")?;
        let files = |v: &[&str]| v.iter().map(|s| (*s).to_string()).collect::<Vec<_>>();
        assert_eq!(
            plane_of_files(
                root,
                &files(&["cookbook/src/a.rs", "cookbook/README.md", "AGENTS.md"])
            ),
            Plane::Product
        );
        assert_eq!(
            plane_of_files(root, &files(&["cookbook/src/a.rs", "issues/x.md"])),
            Plane::Dev
        );
        assert_eq!(
            plane_of_files(root, &files(&["cookbook/issues/x.md"])),
            Plane::Product
        );
        assert_eq!(
            plane_of_files(root, &files(&["auth_sdk/a.rs", "auth_sdk/b.rs", "x.md"])),
            Plane::Shared
        );
        assert_eq!(
            plane_of_files(root, &files(&[".github/workflows/x.yml"])),
            Plane::Dev
        );
        Ok(())
    }

    #[test]
    fn share_is_the_mean_of_threads_and_prs() -> anyhow::Result<()> {
        let dir = tempfile::tempdir()?;
        let root = dir.path();
        project(root, "cookbook", "plane = \"product\"\n")?;
        project(root, "auth_sdk", "plane = \"shared\"\n")?;
        let mut b = Balance::default();
        assert_eq!(b.product_share(), None);
        assert!(!b.wants_product());
        count_working(
            root,
            &[
                "cookbook".into(),
                "auth_sdk".into(),
                "epic:Cost".into(),
                "repo".into(),
            ],
            &mut b,
        );
        assert_eq!(
            b.working,
            Counts {
                product: 1,
                dev: 2,
                shared: 1
            }
        );
        assert_eq!(b.product_share(), Some(0.25));
        b.merged.product = 6;
        b.merged.dev = 4;
        assert_eq!(b.product_share(), Some(0.425));
        assert!(b.wants_product());
        b.add_working(Plane::Product);
        b.add_working(Plane::Product);
        assert_eq!(b.product_share(), Some(0.55));
        assert!(!b.wants_product());
        let line = b.describe();
        assert!(line.contains("product share 55%"));
        assert!(line.contains("3 product plane, 2 dev plane, 1 shared plane"));
        Ok(())
    }
}
