//! `chores authz`: sealed grants in the repo
//! ([`auth_sdk` decision 0001](../../../auth_sdk/docs/decisions/0001-roles-in-the-repo-sealed-grants.md)).
//!
//! - `check` (in the audit): AUZ-001 to AUZ-005, every product's
//!   `authz/` folder, with no key.
//! - `seal`: seal a subject read from stdin into
//!   `<project>/authz/grants/<relation>/<handle>.sealed` with the product's
//!   public recipient. Needs no secret.
//! - `open`: for a deploy job, open every grant with the opening key from
//!   an environment variable and print the relationships for the
//!   `AUTHZ_RELATIONSHIPS` Worker secret. Pipe it straight into the secret;
//!   never print it to a log.

mod check;
#[cfg(test)]
mod tests;

use std::fs;
use std::io::{Read as _, Write as _};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use auth_sdk_authz::grants::{EXTENSION, GrantPath};
use auth_sdk_authz::seal::{OpeningKey, Recipient};
use auth_sdk_authz::{Authorizer, Relationship, Schema};
use getrandom::SysRng;
use getrandom::rand_core::UnwrapErr;

pub use check::check;

#[derive(Debug, clap::Args)]
pub struct Args {
    #[command(subcommand)]
    pub action: Action,
}

#[derive(Debug, clap::Subcommand)]
pub enum Action {
    /// AUZ-001 to AUZ-005: every `*/authz/` folder's schema, grant paths,
    /// handles, sealed files and recipient, and that grants need the
    /// credential reviewer. Exits 1 on any finding.
    Check {
        /// Print JSON instead of text.
        #[arg(long)]
        json: bool,
    },
    /// Seal the subject on stdin (an Auth0 `sub`) as a new grant.
    Seal {
        /// The folder holding `authz/`, such as `sparkhill`.
        #[arg(long)]
        project: String,
        /// The relation (role) to grant, such as `admin`.
        #[arg(long)]
        relation: String,
        /// The grant's handle, `<role word>-<number>`, such as `owner-1`.
        #[arg(long)]
        handle: String,
    },
    /// Open every grant and print one relationship a line.
    Open {
        /// The folder holding `authz/`, such as `sparkhill`.
        #[arg(long)]
        project: String,
        /// The environment variable holding the opening key.
        #[arg(long, default_value = "AUTHZ_OPEN_KEY")]
        key_env: String,
    },
}

/// Runs `chores authz`; `Ok(false)` when `check` found something.
///
/// # Errors
///
/// A grant that can't be sealed or opened, or a file that can't be read.
pub fn run(root: &Path, args: &Args) -> Result<bool> {
    match &args.action {
        Action::Check { json } => {
            let findings = check(root)?;
            if *json {
                println!("{}", serde_json::to_string_pretty(&findings)?);
            } else {
                for f in &findings {
                    println!("error[{}] {}: {}", f.code, f.path, f.message);
                }
            }
            Ok(findings.is_empty())
        }
        Action::Seal {
            project,
            relation,
            handle,
        } => {
            let mut subject = String::new();
            std::io::stdin()
                .read_to_string(&mut subject)
                .context("reading the subject from stdin")?;
            let path = seal(root, project, relation, handle, subject.trim())?;
            eprintln!("authz: sealed {}", path.display());
            Ok(true)
        }
        Action::Open { project, key_env } => {
            let key = std::env::var(key_env)
                .with_context(|| format!("the opening key is not in ${key_env}"))?;
            let key = OpeningKey::parse(&key)?;
            let relationships = open(root, project, &key)?;
            let mut out = std::io::stdout().lock();
            for relationship in &relationships {
                writeln!(out, "{relationship}")?;
            }
            eprintln!("authz: opened {} grants for {project}", relationships.len());
            Ok(true)
        }
    }
}

fn authz_dir(root: &Path, project: &str) -> PathBuf {
    root.join(project).join("authz")
}

fn schema(dir: &Path) -> Result<Schema> {
    let path = dir.join("schema.zed");
    let text = fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
    Ok(Schema::parse(&text)?)
}

/// Reads `<project>/authz/recipient.pub` and checks it is for `project`.
fn recipient(dir: &Path, project: &str) -> Result<Recipient> {
    let path = dir.join("recipient.pub");
    let text = fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
    let recipient = Recipient::parse(&text)?;
    if recipient.product() != project {
        bail!(
            "{} is for `{}`, not `{project}`",
            path.display(),
            recipient.product()
        );
    }
    Ok(recipient)
}

/// Seals `subject` as `<project>/authz/grants/<relation>/<handle>.sealed`
/// and returns the path. Refuses a handle already in use under any
/// relation, so a role change is a `git mv`, never a second file.
///
/// # Errors
///
/// A bad path or handle, a relation the schema doesn't have for users, a
/// missing or wrong recipient, or a handle in use.
pub fn seal(
    root: &Path,
    project: &str,
    relation: &str,
    handle: &str,
    subject: &str,
) -> Result<PathBuf> {
    let dir = authz_dir(root, project);
    let grant = GrantPath::parse(&format!("{relation}/{handle}{EXTENSION}"))?;
    grant.relationship(&schema(&dir)?, subject)?;
    if let Some(existing) = grant_files(&dir)?
        .into_iter()
        .find(|(g, _)| g.handle() == handle)
    {
        bail!("handle `{handle}` is already {}", existing.1.display());
    }
    let sealed = recipient(&dir, project)?.seal(subject, &mut UnwrapErr(SysRng))?;
    let path = dir.join("grants").join(grant.to_string());
    fs::create_dir_all(path.parent().unwrap_or(&dir))?;
    fs::write(&path, sealed).with_context(|| format!("writing {}", path.display()))?;
    Ok(path)
}

/// Opens every grant of `project` and returns its relationships, checked
/// against the schema. One grant that doesn't open fails the whole run,
/// so a deploy never ships a partial set.
///
/// # Errors
///
/// A key for another product, or any grant that doesn't open or isn't
/// allowed by the schema.
pub fn open(root: &Path, project: &str, key: &OpeningKey) -> Result<Vec<Relationship>> {
    if key.product() != project {
        bail!(
            "the opening key is for `{}`, not `{project}`",
            key.product()
        );
    }
    let dir = authz_dir(root, project);
    let schema = schema(&dir)?;
    let mut relationships = Vec::new();
    for (grant, path) in grant_files(&dir)? {
        let text =
            fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
        let subject = key
            .open(&text)
            .with_context(|| format!("opening {}", path.display()))?;
        relationships.push(grant.relationship(&schema, &subject)?);
    }
    relationships.sort();
    // Checks every relationship against the schema, as the Worker will.
    Authorizer::new(schema, relationships.clone())?;
    Ok(relationships)
}

/// Every file under `<dir>/grants/`, as its grant path, in path order.
fn grant_files(dir: &Path) -> Result<Vec<(GrantPath, PathBuf)>> {
    let mut found = Vec::new();
    let grants = dir.join("grants");
    let Ok(relations) = fs::read_dir(&grants) else {
        return Ok(found);
    };
    for relation in relations.flatten() {
        if !relation.path().is_dir() {
            // Not `<relation>/<handle>.sealed`: this names the problem.
            GrantPath::parse(&relation.file_name().to_string_lossy())?;
            continue;
        }
        for file in fs::read_dir(relation.path())?.flatten() {
            let path = file.path();
            let rel = path
                .strip_prefix(&grants)
                .unwrap_or(&path)
                .to_string_lossy()
                .replace('\\', "/");
            found.push((GrantPath::parse(&rel)?, path));
        }
    }
    found.sort();
    Ok(found)
}
