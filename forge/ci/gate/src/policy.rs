//! `standards/reviewers.toml` (decision 0019's matrix) and the rules every
//! host shares: which cells a change touches, who may satisfy each, and the
//! verdict.

use std::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;

use crate::{Result, no};

#[derive(Debug, Clone, Deserialize)]
pub struct Policy {
    #[serde(default)]
    pub never: Vec<String>,
    /// Person -> host kind -> login.
    #[serde(default)]
    pub people: BTreeMap<String, BTreeMap<String, String>>,
    pub planes: BTreeMap<String, Plane>,
    #[serde(default)]
    pub domains: BTreeMap<String, Domain>,
    #[serde(default)]
    pub grants: Vec<Grant>,
    /// Narrow auto-reviewer logins per host (forge decision 0008). Never
    /// granted any role in `grants`; counted only when a change passes the
    /// hard-coded auto-review scope checks.
    #[serde(default)]
    pub auto_reviewer: BTreeMap<String, Vec<String>>,
    /// Generated-change identities and the data paths each may write
    /// (forge decision 0010, [`crate::generated`]). Never granted a role.
    #[serde(default)]
    pub generators: BTreeMap<String, crate::generated::Generator>,
    /// Each project's plane, read from its own `docs/project.toml` on main
    /// ([`Policy::set_project_file`]). `None` means main has no such file,
    /// so the project is in the root plane, the strictest. A project
    /// missing from the map was never read, and the gate refuses it.
    #[serde(skip)]
    pub project_planes: BTreeMap<String, Option<String>>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Plane {
    /// Root files, dot folders and every folder with no
    /// `docs/project.toml` on main are in this plane.
    #[serde(default)]
    pub root: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Domain {
    pub paths: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Grant {
    pub role: String,
    pub members: Vec<String>,
    pub scope: String,
}

/// One (domain, project) cell. Project `None` is the repo's root files.
pub type Cell = (String, Option<String>);

const DOCS: [&str; 2] = ["**/*.md", "**/docs/**"];

impl Policy {
    pub fn parse(text: &str) -> Result<Self> {
        toml::from_str(text).or_else(|e| no(format!("standards/reviewers.toml: {e}")))
    }

    /// The plane of a top-level folder (`None` for root files). Root files
    /// and dot folders are in the root plane. A project is in the plane its
    /// own `docs/project.toml` on main names, or the root plane (the
    /// strictest) when main has no such file, so a new project needs no
    /// central list and can't pick its own plane in the change that adds
    /// it. A project whose file was never read fails closed.
    ///
    /// # Errors
    ///
    /// When the project's file was never read, or no plane is the root.
    pub fn plane_of(&self, project: Option<&str>) -> Result<&str> {
        match project {
            None => self.root_plane(),
            Some(p) if p.starts_with('.') => self.root_plane(),
            Some(p) => match self.project_planes.get(p) {
                Some(Some(plane)) => Ok(plane),
                Some(None) => self.root_plane(),
                None => no(format!("{p}'s plane was not read from {}", project_file(p))),
            },
        }
    }

    fn root_plane(&self) -> Result<&str> {
        let mut roots = self.planes.iter().filter(|(_, p)| p.root);
        match (roots.next(), roots.next()) {
            (Some((name, _)), None) => Ok(name),
            _ => no("standards/reviewers.toml needs exactly one plane with root = true"),
        }
    }

    /// The projects in `paths` whose `docs/project.toml` hasn't been read
    /// from main yet. The caller reads each one from main, never from the
    /// change, and hands it to [`Policy::set_project_file`].
    #[must_use]
    pub fn unread_projects<S: AsRef<str>>(&self, paths: &[S]) -> Vec<String> {
        let mut out: BTreeSet<String> = BTreeSet::new();
        for path in paths.iter().map(AsRef::as_ref) {
            // A name that can't be a project is never read, so it fails closed.
            if let Some(p) = project_of(path)
                .filter(|p| is_project_name(p) && !self.project_planes.contains_key(*p))
            {
                out.insert(p.to_string());
            }
        }
        out.into_iter().collect()
    }

    /// Records `project`'s `docs/project.toml` as read from main: `None`
    /// when main has no such file (the project is then in the root plane).
    /// A file without a `plane`, or naming a plane `standards/reviewers.toml`
    /// doesn't have, or a folder name that can't be a project, is refused.
    ///
    /// # Errors
    ///
    /// When the file isn't TOML, has no `plane`, or names an unknown plane.
    pub fn set_project_file(&mut self, project: &str, text: Option<&str>) -> Result<()> {
        if !is_project_name(project) {
            return no(format!("{project:?} can't be a project folder"));
        }
        let plane = match text {
            None => None,
            Some(text) => {
                let file = project_file(project);
                let table: toml::Table =
                    toml::from_str(text).or_else(|e| no(format!("{file} on main: {e}")))?;
                let Some(plane) = table.get("plane").and_then(toml::Value::as_str) else {
                    return no(format!("{file} on main has no plane"));
                };
                if !self.planes.contains_key(plane) {
                    return no(format!(
                        "{file} on main names plane {plane:?}, which standards/reviewers.toml lacks"
                    ));
                }
                Some(plane.to_string())
            }
        };
        self.project_planes.insert(project.to_string(), plane);
        Ok(())
    }

    /// Reads every top-level folder's `docs/project.toml` from a checkout.
    /// For tests and local runs only: the gate reads main through the
    /// host's API.
    ///
    /// # Errors
    ///
    /// When the folder can't be listed or a project file is refused.
    pub fn load_project_files(&mut self, root: &std::path::Path) -> Result<()> {
        let dir = std::fs::read_dir(root).or_else(|e| no(format!("{}: {e}", root.display())))?;
        for e in dir.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if !e.path().is_dir() || name.starts_with('.') || name == "target" {
                continue;
            }
            let text = std::fs::read_to_string(root.join(project_file(&name))).ok();
            self.set_project_file(&name, text.as_deref())?;
        }
        Ok(())
    }

    /// Every cell the change touches: `change` always, each domain whose
    /// paths match, and `docs` when every file is docs.
    pub fn cells<S: AsRef<str>>(&self, paths: &[S]) -> Result<BTreeSet<Cell>> {
        let mut out = BTreeSet::new();
        for path in paths.iter().map(AsRef::as_ref) {
            let proj = project_of(path);
            self.plane_of(proj)?; // fails closed on a project never read
            let proj = proj.map(str::to_string);
            out.insert(("change".to_string(), proj.clone()));
            for (domain, d) in &self.domains {
                if d.paths.iter().any(|p| glob(p, path)) {
                    out.insert((domain.clone(), proj.clone()));
                }
            }
        }
        let all_docs = paths
            .iter()
            .all(|p| DOCS.iter().any(|g| glob(g, p.as_ref())));
        if !paths.is_empty() && all_docs {
            for p in paths {
                out.insert((
                    "docs".to_string(),
                    project_of(p.as_ref()).map(str::to_string),
                ));
            }
        }
        Ok(out)
    }

    fn in_scope(&self, scope: &str, project: Option<&str>) -> Result<bool> {
        if scope == "repo" {
            return Ok(true);
        }
        match scope.split_once(':') {
            Some(("plane", name)) => Ok(self.plane_of(project)? == name),
            Some(("project", name)) => Ok(project == Some(name)),
            _ => no(format!(
                "unknown scope {scope:?} in standards/reviewers.toml"
            )),
        }
    }

    /// Machine accounts hold no role, whatever the file says.
    pub fn is_machine(&self, login: &str) -> bool {
        // Every GitHub App, ours included, acts as NAME[bot].
        login.ends_with("[bot]")
            || self.never.iter().any(|n| match n.strip_suffix('*') {
                Some(prefix) => login.starts_with(prefix),
                None => login == n,
            })
    }

    /// Whether `login` is listed under `[auto_reviewer]` for `host`.
    /// Never grants a human role in `holders`; only enables the narrow
    /// code-enforced auto-review check.
    #[must_use]
    pub fn is_auto_reviewer(&self, host: &str, login: &str) -> bool {
        self.auto_reviewer
            .get(host)
            .is_some_and(|logins| logins.iter().any(|l| l == login))
    }

    /// Logins on `host` that may satisfy one cell. The repo owner, when a
    /// person, holds every role.
    pub fn holders(
        &self,
        cell: &Cell,
        owner: Option<&str>,
        collaborators: &[String],
        host: &str,
    ) -> Result<BTreeSet<String>> {
        let (domain, project) = cell;
        let mut out: BTreeSet<String> = owner.map(str::to_string).into_iter().collect();
        let role = format!("{domain}-reviewer");
        for g in &self.grants {
            if g.role != role || !self.in_scope(&g.scope, project.as_deref())? {
                continue;
            }
            for m in &g.members {
                if m == "collaborators" {
                    out.extend(collaborators.iter().cloned());
                } else if let Some(login) = self.people.get(m).and_then(|p| p.get(host)) {
                    out.insert(login.clone());
                }
            }
        }
        out.retain(|l| !self.is_machine(l));
        Ok(out)
    }

    /// The pass message when every cell has an approval from a holder.
    #[allow(clippy::too_many_arguments)]
    pub fn judge(
        &self,
        touched: &BTreeSet<Cell>,
        approved: &BTreeSet<String>,
        owner: Option<&str>,
        collaborators: &[String],
        host: &str,
        reference: &str,
        sha: &str,
        ask: &str,
    ) -> Result<String> {
        let mut missing = vec![];
        let mut by: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let mut cells: Vec<&Cell> = touched.iter().collect();
        cells.sort_by(|a, b| {
            (&a.0, a.1.as_deref().unwrap_or("")).cmp(&(&b.0, b.1.as_deref().unwrap_or("")))
        });
        for cell in cells {
            let ok: Vec<String> = self
                .holders(cell, owner, collaborators, host)?
                .intersection(approved)
                .cloned()
                .collect();
            if ok.is_empty() {
                missing.push(describe(cell));
            } else {
                by.entry(ok.join(", ")).or_default().push(describe(cell));
            }
        }
        if !missing.is_empty() {
            return no(format!(
                "{reference} still needs an approval after its head commit {sha} for: {}. {ask}",
                missing.join("; ")
            ));
        }
        let parts: Vec<String> = by
            .iter()
            .map(|(who, c)| format!("{who} ({})", c.join(", ")))
            .collect();
        Ok(format!(
            "{reference} approved after its head commit: {}",
            parts.join("; ")
        ))
    }
}

pub fn project_of(path: &str) -> Option<&str> {
    path.split_once('/').map(|(p, _)| p)
}

/// Where a project declares its plane (decision 0022).
#[must_use]
pub fn project_file(project: &str) -> String {
    format!("{project}/docs/project.toml")
}

/// A folder name safe to put in an API path: letters, digits, `_` and `-`,
/// not starting with `.` or `-`.
#[must_use]
pub fn is_project_name(name: &str) -> bool {
    name.bytes()
        .next()
        .is_some_and(|b| b.is_ascii_alphanumeric() || b == b'_')
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
}

pub(crate) fn describe(cell: &Cell) -> String {
    format!(
        "{}-reviewer for {}",
        cell.0,
        cell.1.as_deref().unwrap_or("root files")
    )
}

/// Glob on the whole path: `*` stays inside one folder, `**` crosses
/// folders, and a pattern with no `/` matches that file name in any folder.
pub fn glob(pattern: &str, path: &str) -> bool {
    if !pattern.contains('/') {
        let name = path.rsplit('/').next().unwrap_or(path);
        return seg(pattern.as_bytes(), name.as_bytes());
    }
    let pat: Vec<&str> = pattern.split('/').collect();
    let segs: Vec<&str> = path.split('/').collect();
    parts(&pat, &segs)
}

fn parts(pat: &[&str], segs: &[&str]) -> bool {
    match pat.split_first() {
        None => segs.is_empty(),
        Some((&"**", rest)) => (0..=segs.len()).any(|i| parts(rest, &segs[i..])),
        Some((p, rest)) => match segs.split_first() {
            Some((s, srest)) => seg(p.as_bytes(), s.as_bytes()) && parts(rest, srest),
            None => false,
        },
    }
}

fn seg(p: &[u8], s: &[u8]) -> bool {
    match p.split_first() {
        None => s.is_empty(),
        Some((b'*', rest)) => (0..=s.len()).any(|i| seg(rest, &s[i..])),
        Some((c, rest)) => s.first() == Some(c) && seg(rest, &s[1..]),
    }
}

/// `2026-11-28T17:25:06.741Z` (or with an offset) as Unix milliseconds.
pub fn parse_time(s: &str) -> Option<i64> {
    let b = s.as_bytes();
    let num = |r: std::ops::Range<usize>| -> Option<i64> { s.get(r)?.parse().ok() };
    if b.len() < 19 || b[4] != b'-' || b[10] != b'T' {
        return None;
    }
    let (y, mo, d) = (num(0..4)?, num(5..7)?, num(8..10)?);
    let (h, mi, se) = (num(11..13)?, num(14..16)?, num(17..19)?);
    let mut i = 19;
    let mut ms = 0i64;
    if b.get(i) == Some(&b'.') {
        i += 1;
        let start = i;
        while b.get(i).is_some_and(u8::is_ascii_digit) {
            i += 1;
        }
        let frac = format!("{:0<3}", s.get(start..i)?);
        ms = frac.get(..3)?.parse().ok()?;
    }
    let offset_min = match b.get(i) {
        Some(b'Z') | None => 0,
        Some(&c @ (b'+' | b'-')) => {
            let m = num(i + 1..i + 3)? * 60 + num(i + 4..i + 6)?;
            if c == b'+' { m } else { -m }
        }
        _ => return None,
    };
    // Days from civil (Howard Hinnant's algorithm).
    let y2 = if mo <= 2 { y - 1 } else { y };
    let era = y2.div_euclid(400);
    let yoe = y2 - era * 400;
    let doy = (153 * ((mo + 9) % 12) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    Some((days * 86_400 + h * 3600 + mi * 60 + se - offset_min * 60) * 1000 + ms)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub fn real() -> Policy {
        let mut p =
            Policy::parse(include_str!("../../../../standards/reviewers.toml")).expect("parses");
        p.load_project_files(&repo_root())
            .expect("every docs/project.toml names a plane");
        p
    }

    fn repo_root() -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
    }

    fn cells(paths: &[&str]) -> BTreeSet<Cell> {
        real().cells(paths).expect("known folders")
    }

    fn cell(d: &str, p: &str) -> Cell {
        (d.to_string(), Some(p.to_string()))
    }

    #[test]
    fn globs_match_the_gate_worker() {
        assert!(glob("infra/**", "infra/a/b.tf"));
        assert!(!glob("infra/**", "infrastructure/x"));
        assert!(glob("**/threat.toml", "threat.toml"));
        assert!(glob("**/threat.toml", "cookbook/docs/threat.toml"));
        assert!(glob("**/docs/risks/**", "app/docs/risks/surfaces/a.toml"));
        assert!(glob("AGENTS.md", "cookbook/AGENTS.md"));
        assert!(glob(".gitleaks*", ".gitleaks.toml"));
        assert!(!glob("forge/*", "forge/ci/gate.py"));
    }

    #[test]
    fn projects_read_their_plane_from_their_own_file() {
        let p = real();
        assert_eq!(p.plane_of(Some("cookbook")).expect("ok"), "product");
        assert_eq!(p.plane_of(Some("auth_sdk")).expect("ok"), "shared");
        assert_eq!(p.plane_of(Some("forge")).expect("ok"), "dev");
        assert_eq!(p.plane_of(None).expect("ok"), "dev");
        assert_eq!(p.plane_of(Some(".github")).expect("ok"), "dev");
        // The real product and shared projects each say so in their file.
        for e in std::fs::read_dir(repo_root()).expect("reads").flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if e.path().is_dir() && !name.starts_with('.') && name != "target" {
                assert!(p.plane_of(Some(&name)).is_ok(), "{name}");
            }
        }
    }

    #[test]
    fn unread_and_unknown_planes_fail_closed() {
        let mut p =
            Policy::parse(include_str!("../../../../standards/reviewers.toml")).expect("parses");
        // Never read from main: refused.
        assert!(p.plane_of(Some("cookbook")).is_err());
        assert!(p.cells(&["cookbook/a.rs"]).is_err());
        assert_eq!(
            p.unread_projects(&[
                "cookbook/a.rs",
                "cookbook/b.rs",
                ".github/x",
                "README.md",
                "me/a"
            ]),
            vec!["cookbook".to_string(), "me".to_string()]
        );
        // No file on main: the root plane, the strictest.
        p.set_project_file("me", None).expect("ok");
        assert_eq!(p.plane_of(Some("me")).expect("ok"), "dev");
        // A file must name a plane reviewers.toml has.
        assert!(
            p.set_project_file("x", Some("status = \"active\"\n"))
                .is_err()
        );
        assert!(
            p.set_project_file("x", Some("plane = \"platform\"\n"))
                .is_err()
        );
        assert!(p.set_project_file("x", Some("plane = [\n")).is_err());
        assert!(p.plane_of(Some("x")).is_err());
        assert!(p.set_project_file("../x", None).is_err());
        assert!(p.set_project_file("a%2Fb", None).is_err());
        p.set_project_file("x", Some("plane = \"product\"\n"))
            .expect("ok");
        assert_eq!(p.plane_of(Some("x")).expect("ok"), "product");
        assert!(p.unread_projects(&["x/a", "me/b"]).is_empty());
    }

    #[test]
    fn jim_holds_every_cell_and_machines_none() {
        let p = real();
        let mut domains: Vec<String> = vec!["change".into(), "docs".into()];
        domains.extend(p.domains.keys().cloned());
        for d in &domains {
            for proj in [None, Some("forge"), Some("auth_sdk"), Some("cookbook")] {
                let c = (d.clone(), proj.map(str::to_string));
                assert!(
                    p.holders(&c, None, &[], "gitlab")
                        .expect("ok")
                        .contains("jim.hill.r"),
                    "{c:?}"
                );
                assert!(
                    p.holders(&c, None, &[], "github")
                        .expect("ok")
                        .contains("jimhillr"),
                    "{c:?}"
                );
            }
        }
        let h = p
            .holders(
                &cell("change", "cookbook"),
                Some("project_1_bot_x"),
                &[
                    "jimhillr-agt".into(),
                    "dependabot[bot]".into(),
                    "jimhillr-reviewer-app[bot]".into(),
                    "jimhillr-reviewer-app".into(),
                ],
                "gitlab",
            )
            .expect("ok");
        assert_eq!(h, BTreeSet::from(["jim.hill.r".to_string()]));
    }

    #[test]
    fn auto_reviewer_is_narrowly_configured_and_never_a_human_holder() {
        let p = real();
        assert!(p.is_auto_reviewer("github", "jimhillr-reviewer-app[bot]"));
        assert!(!p.is_auto_reviewer("gitlab", "jimhillr-reviewer-app[bot]"));
        for other in [
            "jimhillr-agt-app[bot]",
            "jimhillr-agt[bot]",
            "jimhillr-gate[bot]",
            "jimhillr-reviewer[bot]",
            "dependabot[bot]",
            "unknown-app[bot]",
            "jimhillr",
        ] {
            assert!(!p.is_auto_reviewer("github", other), "{other}");
        }
        assert!(p.is_machine("jimhillr-reviewer-app[bot]"));
        assert!(p.is_machine("jimhillr-reviewer-app"));
        let mut domains: Vec<String> = vec!["change".into(), "docs".into()];
        domains.extend(p.domains.keys().cloned());
        for d in &domains {
            for proj in [None, Some("forge"), Some("auth_sdk"), Some("cookbook")] {
                let c = (d.clone(), proj.map(str::to_string));
                let h = p
                    .holders(
                        &c,
                        Some("jimhillr-reviewer-app[bot]"),
                        &["jimhillr-reviewer-app[bot]".into()],
                        "github",
                    )
                    .expect("ok");
                assert!(
                    !h.contains("jimhillr-reviewer-app[bot]"),
                    "auto-reviewer leaked into holders for {c:?}"
                );
            }
        }
    }

    #[test]
    fn cells_follow_paths() {
        assert_eq!(
            cells(&["cookbook/src/a.rs"]),
            BTreeSet::from([cell("change", "cookbook")])
        );
        assert_eq!(
            cells(&["forge/ci/gitlab/checks.yml"]),
            BTreeSet::from([cell("change", "forge")])
        );
        let c = cells(&[
            "cookbook/docs/cost.toml",
            "cookbook/docs/requirements.md",
            "infra/src/x.rs",
        ]);
        assert!(c.contains(&cell("cost", "cookbook")));
        assert!(c.contains(&cell("requirements", "cookbook")));
        for file in ["COOK-001.md", "README.md"] {
            let path = format!("cookbook/docs/requirements/{file}");
            assert!(cells(&[&path]).contains(&cell("requirements", "cookbook")));
        }
        assert!(c.contains(&cell("credential", "infra")));
        assert!(cells(&["cookbook/docs/plans/x.md"]).contains(&cell("docs", "cookbook")));
        assert!(
            !cells(&["cookbook/docs/plans/x.md", "cookbook/a.rs"])
                .contains(&cell("docs", "cookbook"))
        );
        assert!(cells(&["standards/reviewers.toml"]).contains(&cell("minting", "standards")));
        // A folder main has no project.toml for is in the strictest plane.
        let mut p = real();
        p.set_project_file("newthing", None).expect("ok");
        assert!(p.cells(&["newthing/a.rs"]).is_ok());
        assert!(real().cells(&["newthing/a.rs"]).is_err());
        assert!(cells(&["cookbook/docs/project.toml"]).contains(&cell("minting", "cookbook")));
        assert!(cells(&["README.md"]).contains(&("change".to_string(), None)));
    }

    #[test]
    fn parses_host_times() {
        assert_eq!(parse_time("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(parse_time("1970-01-01T00:00:01.5Z"), Some(1500));
        assert_eq!(
            parse_time("2026-11-28T17:25:06.741Z"),
            parse_time("2026-11-28T18:25:06.741+01:00")
        );
        assert_eq!(parse_time("nope"), None);
    }
}
