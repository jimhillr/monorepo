//! The live resources inventory: every resource the repo declares
//! (`wrangler.toml` files, the `infra` stacks, `standards/resources.toml`)
//! beside what the weekly resource sweep found live, so Jim sees what
//! exists and where the two disagree (Jim, 2026-12-07: "we likely need a
//! live resources inventory as a part of pane so we can track what
//! exists").
//!
//! The snapshot collects the declared side at build time and, when it is
//! given the sweep's `report.json`, merges the live side in with
//! [`Resources::merge_live`]. The rules for claims, keeps and retirements
//! are in `standards/docs/resources.md`; this module only shows them.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Kinds the weekly sweep lists live (`SWEEP_KINDS` in
/// `standards/scripts/resources.sh`). A declared resource of any other kind
/// is never reported missing, because nothing looked for it.
pub const SWEEP_KINDS: &[&str] = &[
    "pages", "worker", "d1", "kv", "queue", "cron", "dns", "branch", "release", "cache",
];

/// How the repo declares a resource.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Declared {
    /// A `wrangler.toml` or an `infra` stack defines it.
    Iac,
    /// A `[[keep]]` entry in `standards/resources.toml`: wanted, but no
    /// infrastructure as code defines it.
    Keep,
    /// A `[[retired]]` entry: given up on purpose, to be deleted.
    Retired,
    /// Nothing in the repo names it; only the sweep found it.
    #[default]
    Undeclared,
}

impl Declared {
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Iac => "In IaC",
            Self::Keep => "Kept by hand",
            Self::Retired => "Retired",
            Self::Undeclared => "Not in the repo",
        }
    }
}

/// What the sweep says about a resource.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "state")]
pub enum Live {
    /// No sweep report was given to the snapshot, or the sweep doesn't list
    /// this kind.
    #[default]
    Unchecked,
    /// The sweep's token couldn't list this kind.
    Unlisted { why: String },
    /// Found live, with the sweep's status (`claimed`, `kept`, `orphan`,
    /// `retired-still-live`, ...) and note.
    Found { status: String, note: String },
    /// Declared in infrastructure as code or kept, of a kind the sweep lists, but not live.
    Missing,
}

/// Sweep statuses that need Jim (they fail the sweep).
pub const FAILING_STATUSES: &[&str] = &["orphan", "keep-overdue", "retired-still-live"];

impl Live {
    /// Whether the repo and the live account disagree about this resource.
    #[must_use]
    pub fn is_drift(&self, declared: Declared) -> bool {
        match self {
            Self::Missing => declared != Declared::Retired,
            Self::Found { status, .. } => FAILING_STATUSES.contains(&status.as_str()),
            Self::Unchecked | Self::Unlisted { .. } => false,
        }
    }

    #[must_use]
    pub fn label(&self) -> String {
        match self {
            Self::Unchecked => "Not checked".to_owned(),
            Self::Unlisted { .. } => "Can't list".to_owned(),
            Self::Found { status, .. } => format!("Live: {status}"),
            Self::Missing => "Not found live".to_owned(),
        }
    }
}

/// One resource, declared, live or both.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Resource {
    /// The sweep's kind (`worker`, `d1`, ...), `durable-object`, or the
    /// `OpenTofu` resource type for anything else an infra stack defines.
    pub kind: String,
    /// The live name, as the sweep names it (`<worker>/<binding>` for KV,
    /// `<worker>/<schedule>` for a Cron Trigger).
    pub name: String,
    /// Top-level folders whose files declare it. More than one means it is
    /// shared and needs a migration guide (decision 0026).
    #[serde(default)]
    pub projects: Vec<String>,
    /// The files that declare it, from the repo root.
    #[serde(default)]
    pub sources: Vec<String>,
    pub declared: Declared,
    #[serde(default)]
    pub live: Live,
}

impl Resource {
    #[must_use]
    pub fn is_shared(&self) -> bool {
        self.projects.len() > 1
    }

    #[must_use]
    pub fn is_drift(&self) -> bool {
        self.live.is_drift(self.declared)
    }

    /// The vendor a kind belongs to, for grouping the page.
    #[must_use]
    pub fn vendor(&self) -> &'static str {
        vendor(&self.kind)
    }
}

/// The vendor of a resource kind.
#[must_use]
pub fn vendor(kind: &str) -> &'static str {
    match kind {
        "pages" | "worker" | "d1" | "kv" | "queue" | "r2" | "cron" | "dns" | "durable-object" => {
            "Cloudflare"
        }
        "branch" | "release" | "cache" => "GitHub",
        "auth0-url" => "Auth0",
        k if k.starts_with("cloudflare_") => "Cloudflare",
        k if k.starts_with("github_") => "GitHub",
        k if k.starts_with("auth0_") => "Auth0",
        _ => "Other",
    }
}

/// Of two ways a resource is declared, the one shown: a retirement wins over
/// everything, then infrastructure as code over a keep entry.
fn stronger(a: Declared, b: Declared) -> Declared {
    let rank = |d: Declared| match d {
        Declared::Retired => 3,
        Declared::Iac => 2,
        Declared::Keep => 1,
        Declared::Undeclared => 0,
    };
    if rank(b) > rank(a) { b } else { a }
}

/// When the sweep ran and what it couldn't see.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LiveCheck {
    /// The sweep's date, `YYYY-MM-DD`.
    pub date: String,
    #[serde(default)]
    pub unlisted: Vec<Unlisted>,
    /// The sweep's infrastructure-as-code findings (`unmanaged`, `drift`,
    /// `drift-unchecked`, `exempt-overdue`).
    #[serde(default)]
    pub iac: Vec<IacFinding>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Unlisted {
    pub kind: String,
    pub why: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct IacFinding {
    pub kind: String,
    #[serde(default)]
    pub name: String,
    pub finding: String,
    #[serde(default)]
    pub level: String,
    #[serde(default)]
    pub note: String,
}

/// The sweep's `report.json` (`chores sweep --json`), as much as pane reads.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct SweepReport {
    pub today: String,
    #[serde(default)]
    pub rows: Vec<SweepRow>,
    #[serde(default)]
    pub unlisted: Vec<Unlisted>,
    #[serde(default)]
    pub iac: Vec<IacFinding>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct SweepRow {
    pub kind: String,
    pub name: String,
    pub status: String,
    #[serde(default)]
    pub note: String,
}

/// The whole inventory.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Resources {
    /// Sorted by kind, then name.
    #[serde(default)]
    pub rows: Vec<Resource>,
    /// `None` when the snapshot was built without a sweep report.
    #[serde(default)]
    pub live: Option<LiveCheck>,
}

/// Counts for the summary line and the Today tile.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Counts {
    pub total: usize,
    pub declared: usize,
    pub shared: usize,
    pub drift: usize,
}

impl Resources {
    /// Record that `project` declares `kind`/`name` in the file `source`. A resource
    /// declared twice keeps one row, with both projects and files.
    pub fn declare(
        &mut self,
        kind: &str,
        name: &str,
        declared: Declared,
        (project, source): (&str, &str),
    ) {
        let at = if let Some(i) = self
            .rows
            .iter()
            .position(|r| r.kind == kind && r.name == name)
        {
            i
        } else {
            self.rows.push(Resource {
                kind: kind.to_owned(),
                name: name.to_owned(),
                declared,
                ..Resource::default()
            });
            self.rows.len() - 1
        };
        let row = &mut self.rows[at];
        row.declared = stronger(row.declared, declared);
        if !project.is_empty() && !row.projects.iter().any(|p| p == project) {
            row.projects.push(project.to_owned());
            row.projects.sort();
        }
        if !source.is_empty() && !row.sources.iter().any(|s| s == source) {
            row.sources.push(source.to_owned());
            row.sources.sort();
        }
    }

    /// Sort the rows by vendor, kind and name.
    pub fn sort(&mut self) {
        self.rows
            .sort_by(|a, b| (a.vendor(), &a.kind, &a.name).cmp(&(b.vendor(), &b.kind, &b.name)));
    }

    /// Merge the sweep's report: each live row sets its resource's state
    /// (adding the resource when nothing declares it), and each declared
    /// resource of a kind the sweep lists that it didn't find is missing.
    pub fn merge_live(&mut self, report: SweepReport) {
        let unlisted: BTreeMap<&str, &str> = report
            .unlisted
            .iter()
            .map(|u| (u.kind.as_str(), u.why.as_str()))
            .collect();
        for row in &mut self.rows {
            row.live = if let Some(why) = unlisted.get(row.kind.as_str()) {
                Live::Unlisted {
                    why: (*why).to_owned(),
                }
            } else if SWEEP_KINDS.contains(&row.kind.as_str()) {
                Live::Missing
            } else {
                Live::Unchecked
            };
        }
        for found in report.rows {
            let live = Live::Found {
                status: found.status,
                note: found.note,
            };
            if let Some(row) = self
                .rows
                .iter_mut()
                .find(|r| r.kind == found.kind && r.name == found.name)
            {
                row.live = live;
            } else {
                self.rows.push(Resource {
                    kind: found.kind,
                    name: found.name,
                    live,
                    ..Resource::default()
                });
            }
        }
        self.sort();
        self.live = Some(LiveCheck {
            date: report.today,
            unlisted: report.unlisted,
            iac: report.iac,
        });
    }

    #[must_use]
    pub fn counts(&self) -> Counts {
        Counts {
            total: self.rows.len(),
            declared: self
                .rows
                .iter()
                .filter(|r| matches!(r.declared, Declared::Iac | Declared::Keep))
                .count(),
            shared: self.rows.iter().filter(|r| r.is_shared()).count(),
            drift: self.rows.iter().filter(|r| r.is_drift()).count()
                + self
                    .live
                    .as_ref()
                    .map_or(0, |l| l.iac.iter().filter(|f| f.finding == "drift").count()),
        }
    }

    /// The vendors in the inventory, in order.
    pub fn vendors(&self) -> Vec<&'static str> {
        let mut v: Vec<&'static str> = self.rows.iter().map(Resource::vendor).collect();
        v.sort_unstable();
        v.dedup();
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get<'a>(r: &'a Resources, name: &str) -> &'a Resource {
        r.rows
            .iter()
            .find(|x| x.name == name)
            .unwrap_or_else(|| panic!("no {name}"))
    }

    fn declared() -> Resources {
        let mut r = Resources::default();
        r.declare(
            "worker",
            "jimhillr-pane",
            Declared::Iac,
            ("pane", "pane/cloudflare/wrangler.toml"),
        );
        r.declare(
            "d1",
            "jimhillr-store",
            Declared::Iac,
            ("pane", "pane/cloudflare/wrangler.toml"),
        );
        r.declare(
            "d1",
            "jimhillr-store",
            Declared::Iac,
            ("cookbook", "cookbook/cloudflare/wrangler.toml"),
        );
        r.declare(
            "durable-object",
            "jimhillr-merger/Coordinator",
            Declared::Iac,
            ("forge", "forge/merger/wrangler.toml"),
        );
        r.declare(
            "pages",
            "old-site",
            Declared::Retired,
            ("", "standards/resources.toml"),
        );
        r.sort();
        r
    }

    #[test]
    fn a_resource_two_projects_declare_is_shared() {
        let r = declared();
        let store = get(&r, "jimhillr-store");
        assert_eq!(store.projects, ["cookbook", "pane"]);
        assert!(store.is_shared());
        assert_eq!(r.counts().shared, 1);
    }

    #[test]
    fn retired_wins_over_iac() {
        let mut r = Resources::default();
        r.declare("pages", "x", Declared::Iac, ("a", "a/wrangler.toml"));
        r.declare(
            "pages",
            "x",
            Declared::Retired,
            ("", "standards/resources.toml"),
        );
        assert_eq!(r.rows[0].declared, Declared::Retired);
        r.declare(
            "pages",
            "y",
            Declared::Keep,
            ("", "standards/resources.toml"),
        );
        r.declare("pages", "y", Declared::Iac, ("a", "a/wrangler.toml"));
        assert_eq!(r.rows[1].declared, Declared::Iac);
    }

    #[test]
    fn without_a_sweep_nothing_is_drift() {
        let r = declared();
        assert!(r.live.is_none());
        assert!(r.rows.iter().all(|r| r.live == Live::Unchecked));
        assert_eq!(r.counts().drift, 0);
    }

    #[test]
    fn merge_marks_found_missing_orphan_and_unlisted() {
        let mut r = declared();
        r.declare(
            "kv",
            "jimhillr-pane/CACHE",
            Declared::Iac,
            ("pane", "pane/cloudflare/wrangler.toml"),
        );
        r.merge_live(SweepReport {
            today: "2026-12-07".into(),
            rows: vec![
                SweepRow {
                    kind: "worker".into(),
                    name: "jimhillr-pane".into(),
                    status: "claimed".into(),
                    note: String::new(),
                },
                SweepRow {
                    kind: "worker".into(),
                    name: "stray".into(),
                    status: "orphan".into(),
                    note: "no claim".into(),
                },
            ],
            unlisted: vec![Unlisted {
                kind: "kv".into(),
                why: "token can't read KV".into(),
            }],
            iac: vec![IacFinding {
                kind: "stack".into(),
                name: "cloudflare".into(),
                finding: "drift".into(),
                level: "warning".into(),
                note: String::new(),
            }],
        });
        assert_eq!(get(&r, "jimhillr-pane").live.label(), "Live: claimed");
        assert_eq!(get(&r, "jimhillr-store").live, Live::Missing);
        assert_eq!(get(&r, "stray").declared, Declared::Undeclared);
        assert!(get(&r, "stray").is_drift());
        assert!(matches!(
            get(&r, "jimhillr-pane/CACHE").live,
            Live::Unlisted { .. }
        ));
        assert_eq!(get(&r, "jimhillr-merger/Coordinator").live, Live::Unchecked);
        // A retired resource that is gone is not drift.
        assert!(!get(&r, "old-site").is_drift());
        // stray + jimhillr-store missing + the stack drift.
        assert_eq!(r.counts().drift, 3);
        assert_eq!(r.live.as_ref().map(|l| l.date.as_str()), Some("2026-12-07"));
    }

    #[test]
    fn vendors_group_kinds() {
        assert_eq!(
            vendor("cloudflare_zero_trust_access_application"),
            "Cloudflare"
        );
        assert_eq!(vendor("github_repository_ruleset"), "GitHub");
        assert_eq!(vendor("auth0_client"), "Auth0");
        assert_eq!(declared().vendors(), ["Cloudflare"]);
    }
}
