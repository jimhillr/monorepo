//! The license audit step (LIC-001 to LIC-007): the rules `chores licenses`
//! runs on pull requests (`chores/license_rules`), over the commit's files in
//! the bare checkout.
//!
//! There is no `cargo` in the image, so two things are read another way:
//!
//! - **A crate's license** is in the `Cargo.toml` it was published with. That
//!   file is near the start of the crate's archive, so [`Crates`] asks
//!   crates.io's file server for the first [`FIRST`] bytes and stops there.
//!   Nothing is unpacked to disk and nothing in a crate runs.
//!   The same file says which crates it asks for only while fuzzing or testing
//!   (LIC-007).
//! - **Whether a lockfile is up to date** is worked out from our own
//!   manifests ([`license_rules::lockfile::stale`]).
//!
//! A license that can't be read fails the step: an audit that missed a crate
//! never passes.

use std::collections::{BTreeMap, BTreeSet};
use std::io::Read;
use std::path::Path;
use std::sync::Mutex;
use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};
use gix::ObjectId;
use license_rules::built::left_out;
use license_rules::lockfile::{Lock, stale};
use license_rules::{Audit, Lockfiles, Package, Repo, report};
use operate_job_runner::licenses::FOUND;

/// crates.io's file server, where `cargo` downloads from too.
const CRATES: &str = "https://static.crates.io/crates";

/// How much of an archive is asked for first. Enough for 99 in 100 crates;
/// the rest, with a long `Cargo.lock` ahead of the manifest, are read whole.
const FIRST: u64 = 48 * 1024;

/// The most bytes read of one archive, packed and unpacked. crates.io takes
/// 10 MiB packed.
const MOST: u64 = 64 * 1024 * 1024;

/// How many crates are asked for at once, and how often each one is tried.
const AT_ONCE: usize = 16;
const TRIES: u32 = 3;

/// What the audit found, for the light, and the log.
pub struct Said {
    pub exit_code: i32,
    pub found: Vec<String>,
    pub log: String,
}

/// A crate's name and version.
type Crate = (String, String);

/// What a published crate's manifest says.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Published {
    /// `None` when it declares none.
    license: Option<String>,
    /// The crates it asks for only while fuzzing or testing.
    left_out: BTreeSet<String>,
}

/// Audits the commit `id`.
///
/// # Errors
///
/// When the commit's files, the policy or a crate's license can't be read.
/// None of these is an audit that passed.
pub fn run(repo: &gix::Repository, id: ObjectId) -> Result<Said, String> {
    let read = || {
        let files = Commit::open(repo, id)?;
        audit(&files, &Crates::new()?)
    };
    read()
        .map(|audit| said(&audit))
        .map_err(|e: anyhow::Error| format!("{e:#}"))
}

fn said(audit: &Audit) -> Said {
    let found: Vec<String> = audit
        .findings
        .iter()
        .filter(|f| f.error)
        .map(|f| format!("{} {}", f.code, f.what))
        .collect();
    Said {
        exit_code: if found.is_empty() { 0 } else { FOUND },
        found,
        log: report::text(audit),
    }
}

/// Reads every crate's license first, many at once, and then runs the rules.
fn audit(files: &dyn Repo, source: &dyn Licenses) -> Result<Audit> {
    let lockfiles = Lockfiles::every(files.tracked());
    let mut locks: BTreeMap<&str, Result<(Lock, Vec<Crate>)>> = BTreeMap::new();
    for path in &lockfiles.cargo {
        locks.insert(path, crates(files, path));
    }
    let every: BTreeSet<&Crate> = locks
        .values()
        .flatten()
        .flat_map(|(_, crates)| crates)
        .collect();
    let published = read_all(every.into_iter().collect(), source)?;
    license_rules::audit(files, &lockfiles, &mut |path| {
        let (lock, crates) = locks
            .remove(path)
            .with_context(|| format!("{path} wasn't read"))??;
        let built_by = lock.built_by(&|name, version| {
            published
                .get(&(name.to_string(), version.to_string()))
                .map_or_else(BTreeSet::new, |p| p.left_out.clone())
        });
        Ok(crates
            .into_iter()
            .map(|c| Package {
                ecosystem: "cargo",
                license: published.get(&c).and_then(|p| p.license.clone()),
                built_by: built_by
                    .get(&(c.0.as_str(), c.1.as_str()))
                    .cloned()
                    .unwrap_or_default(),
                name: c.0,
                version: c.1,
                // Not worked out here, and no finding or line of the log
                // depends on it.
                shipped: true,
            })
            .collect())
    })
}

/// The crates a lockfile names, once it is known to be up to date.
fn crates(files: &dyn Repo, path: &str) -> Result<(Lock, Vec<Crate>)> {
    let text = files.read(path)?.context("it isn't there")?;
    let lock = Lock::parse(&text)?;
    let old = stale(files, path, &lock)?;
    if !old.is_empty() {
        bail!("the lockfile is out of date: {}", old.join("; "));
    }
    let owned = |(name, version): (&str, &str)| (name.to_string(), version.to_string());
    let crates = lock.crates()?.into_iter().map(owned).collect();
    Ok((lock, crates))
}

/// Where a crate's manifest is read from.
trait Licenses: Sync {
    fn license(&self, of: &Crate) -> Result<Published>;
}

fn read_all(crates: Vec<&Crate>, source: &dyn Licenses) -> Result<BTreeMap<Crate, Published>> {
    let todo = Mutex::new(crates.into_iter());
    let done = Mutex::new((BTreeMap::new(), Vec::new()));
    std::thread::scope(|threads| {
        for _ in 0..AT_ONCE {
            threads.spawn(|| {
                loop {
                    let Some(next) = todo.lock().ok().and_then(|mut todo| todo.next()) else {
                        return;
                    };
                    let read = source.license(next);
                    let Ok(mut done) = done.lock() else { return };
                    match read {
                        Ok(license) => {
                            done.0.insert(next.clone(), license);
                        }
                        Err(e) => done.1.push(format!("{} {}: {e:#}", next.0, next.1)),
                    }
                }
            });
        }
    });
    let (read, failed) = done
        .into_inner()
        .map_err(|_| anyhow!("a thread reading licenses stopped"))?;
    if let Some(first) = failed.first() {
        bail!(
            "couldn't read the license of {} crate(s): {first}",
            failed.len()
        );
    }
    Ok(read)
}

/// The published crates.
struct Crates {
    #[expect(
        clippy::disallowed_types,
        reason = "reads published crates' manifests from crates.io, with no credential"
    )]
    http: reqwest::blocking::Client,
}

impl Crates {
    #[expect(
        clippy::disallowed_types,
        reason = "reads published crates' manifests from crates.io, with no credential"
    )]
    fn new() -> Result<Self> {
        let http = reqwest::blocking::Client::builder()
            .user_agent("license-audit")
            .timeout(Duration::from_secs(30))
            .build()
            .context("making the HTTP client")?;
        Ok(Self { http })
    }

    /// The archive, or only its first bytes.
    fn get(&self, of: &Crate, first: Option<u64>) -> Result<Vec<u8>> {
        let mut ask = self
            .http
            .get(format!("{CRATES}/{}/{}/download", of.0, of.1));
        if let Some(first) = first {
            ask = ask.header("Range", format!("bytes=0-{}", first - 1));
        }
        let answer = ask.send()?.error_for_status()?;
        let mut bytes = Vec::new();
        answer.take(MOST).read_to_end(&mut bytes)?;
        Ok(bytes)
    }

    fn once(&self, of: &Crate) -> Result<Published> {
        let text = match manifest(&self.get(of, Some(FIRST))?, of) {
            Some(text) => text,
            None => manifest(&self.get(of, None)?, of).context("it has no Cargo.toml")?,
        };
        declared(&text)
    }
}

impl Licenses for Crates {
    fn license(&self, of: &Crate) -> Result<Published> {
        let mut tries = 1;
        loop {
            match self.once(of) {
                Err(_) if tries < TRIES => {
                    std::thread::sleep(Duration::from_secs(u64::from(tries)));
                    tries += 1;
                }
                read => return read,
            }
        }
    }
}

/// The `Cargo.toml` in a crate's archive, `None` when the bytes end before it.
fn manifest(archive: &[u8], of: &Crate) -> Option<String> {
    let path = format!("{}-{}/Cargo.toml", of.0, of.1);
    let unpacked = flate2::read::GzDecoder::new(archive).take(MOST);
    let mut archive = tar::Archive::new(unpacked);
    for entry in archive.entries().ok()? {
        let mut entry = entry.ok()?;
        if entry.path().ok()?.as_ref() == Path::new(&path) {
            let mut text = String::new();
            entry.read_to_string(&mut text).ok()?;
            return Some(text);
        }
    }
    None
}

/// `license` in a published manifest. Cargo writes a workspace's own value
/// into it, so it is always spelled out.
fn declared(manifest: &str) -> Result<Published> {
    let manifest: toml::Table = toml::from_str(manifest).context("its Cargo.toml isn't TOML")?;
    let license = ["package", "project"]
        .iter()
        .find_map(|table| manifest.get(*table)?.get("license")?.as_str())
        .map(str::to_string);
    Ok(Published {
        license,
        left_out: left_out(&manifest),
    })
}

/// The files of one commit.
struct Commit<'a> {
    repo: &'a gix::Repository,
    paths: Vec<String>,
    ids: BTreeMap<String, ObjectId>,
}

impl<'a> Commit<'a> {
    fn open(repo: &'a gix::Repository, id: ObjectId) -> Result<Self> {
        let tree = repo.find_commit(id)?.tree()?;
        let ids: BTreeMap<String, ObjectId> = tree
            .traverse()
            .breadthfirst
            .files()?
            .into_iter()
            .filter(|f| f.mode.is_blob())
            .map(|f| (f.filepath.to_string(), f.oid))
            .collect();
        Ok(Self {
            repo,
            paths: ids.keys().cloned().collect(),
            ids,
        })
    }
}

impl Repo for Commit<'_> {
    fn tracked(&self) -> &[String] {
        &self.paths
    }

    fn read(&self, path: &str) -> Result<Option<String>> {
        let Some(id) = self.ids.get(path) else {
            return Ok(None);
        };
        let blob = self
            .repo
            .find_object(*id)
            .with_context(|| format!("reading {path}"))?;
        String::from_utf8(blob.data.clone())
            .map(Some)
            .with_context(|| format!("{path} isn't text"))
    }

    fn has(&self, path: &str) -> bool {
        self.ids.contains_key(path)
    }
}

#[cfg(test)]
mod tests;
