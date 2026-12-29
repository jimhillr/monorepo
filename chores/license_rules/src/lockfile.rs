//! What a `Cargo.lock` holds, and whether it still matches the manifests it
//! was made from (LIC-006), without `cargo`.
//!
//! [`stale`] walks our own crates from the lockfile's folder and compares
//! what each manifest asks for with what the lockfile has for it: a
//! dependency added, removed or moved to a version the lockfile doesn't have.
//! It doesn't follow features into other people's crates, so a changed
//! feature that pulls in another crate is only seen by `cargo metadata
//! --locked`, which `chores licenses` runs on pull requests, for the
//! lockfiles [`folders`] says a change reaches.

use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Context, Result, bail};
use semver::{Version, VersionReq};
use serde::Deserialize;
use toml::{Table, Value};

use crate::{Repo, assets};

/// Where every crate we use comes from.
const CRATES_IO: &str = "registry+https://github.com/rust-lang/crates.io-index";

/// A `Cargo.lock`.
#[derive(Debug, Deserialize)]
pub struct Lock {
    #[serde(default)]
    package: Vec<Locked>,
}

/// One `[[package]]`.
#[derive(Debug, Deserialize)]
struct Locked {
    name: String,
    version: String,
    /// `None` for our own crates, which are read by path.
    source: Option<String>,
    /// `name`, or `name version` when the lockfile has several.
    #[serde(default)]
    dependencies: Vec<String>,
}

impl Lock {
    /// Reads a lockfile.
    ///
    /// # Errors
    ///
    /// When it isn't one.
    pub fn parse(text: &str) -> Result<Self> {
        toml::from_str(text).context("it isn't a Cargo.lock")
    }

    /// The name and version of every crate from crates.io.
    ///
    /// # Errors
    ///
    /// When a crate comes from anywhere else: nobody reads its license there.
    pub fn crates(&self) -> Result<Vec<(&str, &str)>> {
        let mut out = Vec::new();
        for p in &self.package {
            match p.source.as_deref() {
                None => {}
                Some(CRATES_IO) => out.push((p.name.as_str(), p.version.as_str())),
                Some(other) => bail!("{} comes from {other}, not crates.io", p.name),
            }
        }
        Ok(out)
    }

    /// Who builds in each crate, by name and version: every package that
    /// depends on it, but those `left_out` says ask for it only while fuzzing
    /// or testing. One of our own crates always counts.
    #[must_use]
    pub fn built_by<'a>(
        &'a self,
        left_out: &dyn Fn(&str, &str) -> BTreeSet<String>,
    ) -> BTreeMap<(&'a str, &'a str), Vec<String>> {
        let mut out: BTreeMap<(&str, &str), Vec<String>> = BTreeMap::new();
        for p in &self.package {
            let skip = match p.source {
                Some(_) => left_out(&p.name, &p.version),
                None => BTreeSet::new(),
            };
            let names: BTreeSet<&str> = p
                .dependencies
                .iter()
                .filter_map(|d| d.split(' ').next())
                .filter(|name| !skip.contains(*name))
                .collect();
            for name in names {
                for version in self.versions(p, name) {
                    out.entry((name, version)).or_default().push(p.name.clone());
                }
            }
        }
        out
    }

    fn own(&self, name: &str) -> Option<&Locked> {
        self.package
            .iter()
            .find(|p| p.source.is_none() && p.name == name)
    }

    /// The versions of `name` that `of` depends on, `None` when it doesn't.
    fn versions<'a>(&'a self, of: &'a Locked, name: &str) -> Vec<&'a str> {
        of.dependencies
            .iter()
            .filter_map(|d| {
                let mut words = d.split(' ');
                (words.next() == Some(name)).then(|| words.next())
            })
            .flat_map(|version| {
                self.package
                    .iter()
                    .filter(move |p| p.name == name && version.is_none_or(|v| v == p.version))
                    .map(|p| p.version.as_str())
            })
            .collect()
    }
}

/// One dependency as a manifest asks for it, `workspace = true` filled in.
struct Asked {
    /// The package's own name, not what the manifest calls it.
    name: String,
    version: Option<String>,
    /// Its folder, from the repo's root, for one of our own crates.
    dir: Option<String>,
    optional: bool,
    dev: bool,
}

/// The workspace a lockfile is for: one crate, or a `[workspace]`.
struct Workspace {
    dir: String,
    /// Its `[workspace]` table, empty when it has none.
    table: Table,
    /// Its members' folders.
    members: BTreeSet<String>,
}

/// Reads the lockfile at `path`, once it is known to be up to date.
///
/// # Errors
///
/// When it can't be read, or doesn't match its manifests. The message says
/// what brings it up to date.
pub fn read(repo: &dyn Repo, path: &str) -> Result<Lock> {
    let text = repo.read(path)?.context("it isn't there")?;
    let lock = Lock::parse(&text)?;
    let old = stale(repo, path, &lock)?;
    if !old.is_empty() {
        bail!(
            "the lockfile is out of date: {}; {}",
            old.join("; "),
            fix(path)
        );
    }
    Ok(lock)
}

/// How to bring the lockfile at `path` up to date. It leaves the versions of
/// other people's crates alone.
#[must_use]
pub fn fix(path: &str) -> String {
    format!(
        "run `cargo update --workspace --manifest-path {}` and commit {path}",
        join(folder(path), "Cargo.toml")
    )
}

/// Every way the lockfile at `path` is out of date, in words. Empty when it
/// matches.
///
/// # Errors
///
/// When a manifest can't be read.
pub fn stale(repo: &dyn Repo, path: &str, lock: &Lock) -> Result<Vec<String>> {
    let mut out = Vec::new();
    walk(repo, path, &mut |ws, member, own, asked| {
        compare(ws, member, own, asked, lock, &mut out);
    })?;
    out.sort();
    Ok(out)
}

/// The folders of every manifest of ours the lockfile at `path` is made from:
/// its own workspace, the crates it reaches by path, and the workspaces those
/// take versions from.
///
/// # Errors
///
/// When a manifest can't be read.
pub fn folders(repo: &dyn Repo, path: &str) -> Result<BTreeSet<String>> {
    let mut out = BTreeSet::from([folder(path).to_string()]);
    walk(repo, path, &mut |ws, _, (dir, _), _| {
        out.insert(ws.dir.clone());
        out.insert(dir.to_string());
    })?;
    Ok(out)
}

/// What [`walk`] says of one crate: its workspace, whether it is a member of
/// the lockfile's own, its folder and manifest, and what it asks for.
type Visit<'a> = dyn FnMut(&Workspace, bool, (&str, &Table), &[Asked]) + 'a;

/// Visits each of our own crates that the lockfile at `path` holds, once.
fn walk(repo: &dyn Repo, path: &str, visit: &mut Visit) -> Result<()> {
    let ws = Workspace::load(repo, folder(path))?;
    let mut seen = BTreeSet::new();
    let mut todo: Vec<String> = ws.members.iter().cloned().collect();
    while let Some(dir) = todo.pop() {
        if !seen.insert(dir.clone()) {
            continue;
        }
        let member = ws.has(&dir);
        let manifest = manifest(repo, &dir)?;
        let home = if member {
            None
        } else {
            Some(home_of(repo, &dir, &manifest)?)
        };
        let ws = home.as_ref().unwrap_or(&ws);
        let asked = asked(ws, &dir, &manifest)?;
        for dep in &asked {
            // Someone else's dev-dependencies and optional ones may be unused.
            if member || !(dep.dev || dep.optional) {
                todo.extend(dep.dir.clone());
            }
        }
        visit(ws, member, (&dir, &manifest), &asked);
    }
    Ok(())
}

/// What the lockfile has for one of our crates, against its manifest.
fn compare(
    ws: &Workspace,
    member: bool,
    (dir, manifest): (&str, &Table),
    asked: &[Asked],
    lock: &Lock,
    out: &mut Vec<String>,
) {
    let Some(package) = manifest.get("package").and_then(Value::as_table) else {
        return;
    };
    let name = package.get("name").and_then(Value::as_str).unwrap_or(dir);
    let Some(locked) = lock.own(name) else {
        out.push(format!("it doesn't have our crate {name}"));
        return;
    };
    let version = ws.inherited(package, "version", "package");
    let version = version.and_then(Value::as_str).unwrap_or("0.0.0");
    if version != locked.version {
        out.push(format!(
            "{name} is {version}, not the lockfile's {}",
            locked.version
        ));
    }
    for dep in asked.iter().filter(|d| member || !(d.dev || d.optional)) {
        let have = lock.versions(locked, &dep.name);
        if have.is_empty() {
            out.push(format!("{name} needs {}, which it lacks", dep.name));
        } else if let Some(want) = &dep.version
            && !have.iter().any(|v| meets(want, v))
        {
            out.push(format!(
                "{name} needs {} {want}, and it has {}",
                dep.name,
                have.join(", ")
            ));
        }
    }
    let names: BTreeSet<&str> = asked.iter().map(|d| d.name.as_str()).collect();
    for left in locked
        .dependencies
        .iter()
        .filter_map(|d| d.split(' ').next())
    {
        if !names.contains(left) {
            out.push(format!("{name} no longer needs {left}"));
        }
    }
}

/// Whether `version` meets a requirement. One neither side can read is left
/// to `cargo`.
fn meets(want: &str, version: &str) -> bool {
    match (VersionReq::parse(want), Version::parse(version)) {
        (Ok(want), Ok(version)) => want.matches(&version),
        _ => true,
    }
}

impl Workspace {
    fn load(repo: &dyn Repo, dir: &str) -> Result<Self> {
        let root = manifest(repo, dir)?;
        let mut ws = Self {
            dir: dir.to_string(),
            table: Table::new(),
            members: BTreeSet::new(),
        };
        if root.contains_key("package") {
            ws.members.insert(dir.to_string());
        }
        let Some(table) = root.get("workspace").and_then(Value::as_table) else {
            return Ok(ws);
        };
        ws.table = table.clone();
        for pattern in strings(table.get("members")) {
            let pattern = join(dir, &join(pattern, "Cargo.toml"));
            for found in repo
                .tracked()
                .iter()
                .filter(|t| assets::matches(&pattern, t))
            {
                ws.members.insert(folder(found).to_string());
            }
        }
        for gone in strings(table.get("exclude")) {
            ws.members.remove(&join(dir, gone));
        }
        // A member's path dependencies inside the workspace's folder are
        // members too.
        let mut todo: Vec<String> = ws.members.iter().cloned().collect();
        while let Some(member) = todo.pop() {
            for dep in asked(&ws, &member, &manifest(repo, &member)?)? {
                if let Some(d) = dep.dir
                    && ws.holds(&d)
                    && ws.members.insert(d.clone())
                {
                    todo.push(d);
                }
            }
        }
        Ok(ws)
    }

    fn has(&self, dir: &str) -> bool {
        self.members.contains(dir)
    }

    /// Whether `dir` is inside the workspace's folder and not left out of it.
    fn holds(&self, dir: &str) -> bool {
        let under = |parent: &str| {
            parent.is_empty()
                || dir
                    .strip_prefix(parent)
                    .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
        };
        under(&self.dir) && !strings(self.table.get("exclude")).any(|x| under(&join(&self.dir, x)))
    }

    /// `table[key]`, or the workspace's when it says `key.workspace = true`.
    fn inherited<'a>(&'a self, table: &'a Table, key: &str, from: &str) -> Option<&'a Value> {
        let value = table.get(key)?;
        if value.get("workspace").and_then(Value::as_bool) == Some(true) {
            self.table.get(from)?.get(key)
        } else {
            Some(value)
        }
    }
}

/// The workspace one of our crates outside the lockfile's own belongs to:
/// the nearest `[workspace]` at or above it, or the crate alone.
fn home_of(repo: &dyn Repo, dir: &str, own: &Table) -> Result<Workspace> {
    let mut at = dir.to_string();
    let mut table = own.get("workspace").and_then(Value::as_table).cloned();
    while table.is_none() && !at.is_empty() {
        at = folder(&at).to_string();
        if repo.has(&join(&at, "Cargo.toml")) {
            table = manifest(repo, &at)?
                .get("workspace")
                .and_then(Value::as_table)
                .cloned();
        }
    }
    Ok(Workspace {
        dir: if table.is_some() { at } else { dir.to_string() },
        table: table.unwrap_or_default(),
        members: BTreeSet::new(),
    })
}

/// Every dependency a manifest asks for, on any target.
fn asked(ws: &Workspace, dir: &str, manifest: &Table) -> Result<Vec<Asked>> {
    let mut out = Vec::new();
    let targets = manifest
        .get("target")
        .and_then(Value::as_table)
        .into_iter()
        .flat_map(Table::values)
        .filter_map(Value::as_table);
    for table in std::iter::once(manifest).chain(targets) {
        for (kind, dev) in [
            ("dependencies", false),
            ("build-dependencies", false),
            ("dev-dependencies", true),
        ] {
            let deps = table.get(kind).and_then(Value::as_table);
            for (key, spec) in deps.into_iter().flatten() {
                out.push(one(ws, dir, key, spec, dev)?);
            }
        }
    }
    Ok(out)
}

fn one(ws: &Workspace, dir: &str, key: &str, spec: &Value, dev: bool) -> Result<Asked> {
    let shared = spec.get("workspace").and_then(Value::as_bool) == Some(true);
    let (full, base) = if shared {
        let found = ws.table.get("dependencies").and_then(|d| d.get(key));
        let found =
            found.with_context(|| format!("{key} isn't in the workspace's dependencies"))?;
        (found, ws.dir.as_str())
    } else {
        (spec, dir)
    };
    let text = |name: &str| full.get(name).and_then(Value::as_str);
    Ok(Asked {
        name: text("package").unwrap_or(key).to_string(),
        version: full
            .as_str()
            .or_else(|| text("version"))
            .map(str::to_string),
        dir: text("path").map(|p| join(base, p)),
        optional: spec.get("optional").and_then(Value::as_bool) == Some(true),
        dev,
    })
}

fn manifest(repo: &dyn Repo, dir: &str) -> Result<Table> {
    let path = join(dir, "Cargo.toml");
    let text = repo
        .read(&path)?
        .with_context(|| format!("there is no {path}"))?;
    toml::from_str(&text).with_context(|| format!("{path} isn't TOML"))
}

fn strings(value: Option<&Value>) -> impl Iterator<Item = &str> {
    value
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
}

/// The folder a path is in, `""` for the repo's root.
#[must_use]
pub fn folder(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(dir, _)| dir)
}

/// `path` from `dir`, with `.` and `..` worked out.
fn join(dir: &str, path: &str) -> String {
    let mut out: Vec<&str> = Vec::new();
    for part in dir.split('/').chain(path.split('/')) {
        match part {
            "" | "." => {}
            ".." => {
                out.pop();
            }
            part => out.push(part),
        }
    }
    out.join("/")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::Files;

    const APP: &str = r#"
[package]
name = "app"
version = "0.1.0"
[dependencies]
serde = "1.0"
ours = { path = "../lib" }
[target.'cfg(unix)'.dependencies]
libc = { version = "0.2", optional = true }
[dev-dependencies]
tempfile = "3"
"#;
    const LIB: &str = r#"
[package]
name = "ours"
version = "0.2.0"
[dependencies]
renamed = { package = "toml", version = "1" }
unused = { version = "1", optional = true }
[dev-dependencies]
proptest = "1"
"#;
    const LOCK: &str = r#"
version = 4
[[package]]
name = "app"
version = "0.1.0"
dependencies = ["libc", "ours", "serde", "tempfile"]
[[package]]
name = "ours"
version = "0.2.0"
dependencies = ["toml 1.1.0"]
[[package]]
name = "serde"
version = "1.0.230"
source = "registry+https://github.com/rust-lang/crates.io-index"
[[package]]
name = "libc"
version = "0.2.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
[[package]]
name = "tempfile"
version = "3.0.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
[[package]]
name = "toml"
version = "0.9.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
[[package]]
name = "toml"
version = "1.1.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
"#;

    fn said(app: &str, lib: &str, lock: &str) -> Vec<String> {
        let repo = Files::new(&[("app/Cargo.toml", app), ("lib/Cargo.toml", lib)]);
        stale(&repo, "app/Cargo.lock", &Lock::parse(lock).unwrap()).unwrap()
    }

    #[test]
    fn a_lockfile_that_matches_says_nothing() {
        assert_eq!(said(APP, LIB, LOCK), Vec::<String>::new());
    }

    #[test]
    fn a_change_in_a_shared_crate_is_seen_from_the_crate_that_uses_it() {
        let added = LIB.replace("[dependencies]", "[dependencies]\nsemver = \"1\"");
        assert_eq!(
            said(APP, &added, LOCK),
            ["ours needs semver, which it lacks"]
        );
        let bumped = LIB.replace("version = \"0.2.0\"", "version = \"0.3.0\"");
        assert_eq!(
            said(APP, &bumped, LOCK),
            ["ours is 0.3.0, not the lockfile's 0.2.0"]
        );
        // `toml` is there at 0.9 too, but not for this crate.
        let older = LIB.replace("version = \"1\" }\nunused", "version = \"0.9\" }\nunused");
        assert_eq!(
            said(APP, &older, LOCK),
            ["ours needs toml 0.9, and it has 1.1.0"]
        );
    }

    #[test]
    fn a_dependency_taken_out_or_moved_up_is_seen() {
        let gone = APP.replace("serde = \"1.0\"\n", "");
        assert_eq!(said(&gone, LIB, LOCK), ["app no longer needs serde"]);
        let up = APP.replace("serde = \"1.0\"", "serde = \"1.0.231\"");
        assert_eq!(
            said(&up, LIB, LOCK),
            ["app needs serde 1.0.231, and it has 1.0.230"]
        );
        let new = APP.replace("tempfile = \"3\"", "tempfile = \"3\"\nproptest = \"1\"");
        assert_eq!(
            said(&new, LIB, LOCK),
            ["app needs proptest, which it lacks"]
        );
        let alone = LOCK.replace("name = \"ours\"", "name = \"theirs\"");
        assert_eq!(
            said(APP, LIB, &alone),
            [
                "app needs ours, which it lacks",
                "it doesn't have our crate ours"
            ]
        );
    }

    #[test]
    fn a_workspace_shares_versions_and_takes_in_its_own_folders() {
        let root = r#"
[workspace]
members = ["crates/*"]
exclude = ["crates/spike"]
[workspace.package]
version = "2.0.0"
[workspace.dependencies]
serde = "1"
inner = { path = "inner" }
"#;
        let a = "[package]\nname = \"a\"\nversion.workspace = true\n[dependencies]\nserde.workspace = true\ninner.workspace = true\n";
        // Not in `members`, but in the workspace by its path: its
        // dev-dependencies are in the lockfile.
        let inner = "[package]\nname = \"inner\"\nversion = \"1.0.0\"\n[dev-dependencies]\nserde.workspace = true\n";
        let repo = Files::new(&[
            ("w/Cargo.toml", root),
            ("w/crates/a/Cargo.toml", a),
            ("w/crates/spike/Cargo.toml", "not a manifest"),
            ("w/inner/Cargo.toml", inner),
        ]);
        let lock = r#"
[[package]]
name = "a"
version = "2.0.0"
dependencies = ["inner", "serde"]
[[package]]
name = "inner"
version = "1.0.0"
dependencies = ["serde"]
[[package]]
name = "serde"
version = "1.0.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
"#;
        let check = |lock: &str| stale(&repo, "w/Cargo.lock", &Lock::parse(lock).unwrap());
        assert_eq!(check(lock).unwrap(), Vec::<String>::new());
        assert_eq!(
            check(&lock.replace("dependencies = [\"serde\"]\n", "")).unwrap(),
            ["inner needs serde, which it lacks"]
        );
    }

    #[test]
    fn a_crate_left_out_by_all_who_ask_for_it_is_built_by_nobody() {
        let lock = Lock::parse(LOCK).unwrap();
        let toml = ("toml", "1.1.0");
        let everyone = lock.built_by(&|_, _| BTreeSet::new());
        assert_eq!(everyone[&toml], ["ours"]);
        assert!(!everyone.contains_key(&("toml", "0.9.0")));
        // Our own crate counts whatever is said of it.
        let skip = BTreeSet::from(["toml".to_string()]);
        assert!(lock.built_by(&|_, _| skip.clone()).contains_key(&toml));
        let theirs = LOCK.replacen(
            "version = \"0.2.0\"",
            &format!("version = \"0.2.0\"\nsource = \"{CRATES_IO}\""),
            1,
        );
        let lock = Lock::parse(&theirs).unwrap();
        assert!(!lock.built_by(&|_, _| skip.clone()).contains_key(&toml));
    }

    #[test]
    fn reading_a_stale_lockfile_says_how_to_fix_it() {
        let files = |app: &str| {
            Files::new(&[
                ("app/Cargo.toml", app),
                ("app/Cargo.lock", LOCK),
                ("lib/Cargo.toml", LIB),
            ])
        };
        assert!(read(&files(APP), "app/Cargo.lock").is_ok());
        let gone = APP.replace("serde = \"1.0\"\n", "");
        let e = read(&files(&gone), "app/Cargo.lock").unwrap_err();
        assert_eq!(
            e.to_string(),
            "the lockfile is out of date: app no longer needs serde; run `cargo update --workspace --manifest-path app/Cargo.toml` and commit app/Cargo.lock"
        );
        assert!(read(&files(APP), "lib/Cargo.lock").is_err());
        assert!(fix("Cargo.lock").contains("--manifest-path Cargo.toml`"));
    }

    #[test]
    fn a_lockfile_is_made_from_every_crate_it_reaches_and_their_workspaces() {
        let app = APP.replace("../lib", "../w/lib");
        let lib = LIB.replace(
            "[dependencies]",
            "[dependencies]\ndeep = { path = \"../../deep\" }",
        );
        let crate_named = |name: &str| format!("[package]\nname = \"{name}\"\n");
        let repo = Files::new(&[
            ("app/Cargo.toml", &app),
            (
                "w/Cargo.toml",
                "[workspace]\nmembers = [\"lib\", \"other\"]\n",
            ),
            ("w/lib/Cargo.toml", &lib),
            ("w/other/Cargo.toml", &crate_named("other")),
            ("deep/Cargo.toml", &crate_named("deep")),
        ]);
        let found = folders(&repo, "app/Cargo.lock").unwrap();
        assert_eq!(
            found.iter().map(String::as_str).collect::<Vec<_>>(),
            ["app", "deep", "w", "w/lib"]
        );
    }

    #[test]
    fn a_missing_manifest_is_an_error() {
        let repo = Files::new(&[("app/Cargo.toml", APP)]);
        let e = stale(&repo, "app/Cargo.lock", &Lock::parse(LOCK).unwrap()).unwrap_err();
        assert_eq!(e.to_string(), "there is no lib/Cargo.toml");
    }

    #[test]
    fn only_crates_io_crates_are_listed() {
        let lock = Lock::parse(LOCK).unwrap();
        let crates = lock.crates().unwrap();
        assert_eq!(crates.len(), 5);
        assert!(crates.contains(&("toml", "0.9.0")));
        let git = LOCK.replacen(CRATES_IO, "git+https://example.com/x", 1);
        assert!(Lock::parse(&git).unwrap().crates().is_err());
        assert!(Lock::parse("package = 1").is_err());
    }
}
