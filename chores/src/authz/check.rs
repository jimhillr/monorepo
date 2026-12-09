//! `chores authz check`: AUZ-001 to AUZ-008 over every product's
//! `authz/` folder. Needs no key: it checks shapes, never contents.
//!
//! | Code | What fails |
//! | --- | --- |
//! | AUZ-001 | A schema that doesn't parse, or a grant whose path isn't `grants/<relation>/<handle>.sealed` with a relation on exactly one type that takes `user` |
//! | AUZ-002 | A handle that isn't `<role word>-<number>` (it could name someone) |
//! | AUZ-003 | A sealed file that isn't a well-formed version 1 grant, or one handle used twice |
//! | AUZ-004 | Grants without a `recipient.pub` for that product |
//! | AUZ-005 | `standards/reviewers.toml` doesn't put grants and recipients in the credential domain |
//! | AUZ-006 | A product with grants or a `levels.toml` whose schema doesn't have exactly one type with `relation admin: user` and `permission appoint = admin` (`auth_sdk` decision 0002 item 3) |
//! | AUZ-007 | A `levels.toml` level that isn't a `user` relation on that type, is `admin`, is named twice or has no name or description |
//! | AUZ-008 | A sealed grant outside `grants/admin/`: only the admin is sealed, everyone else is appointed in the app (decision 0002 item 2) |

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, bail};
use auth_sdk_authz::Schema;
use auth_sdk_authz::grants::{EXTENSION, GrantPath, check_handle};
use auth_sdk_authz::levels::{ADMIN, Levels, main_type};
use auth_sdk_authz::seal::{Recipient, check_sealed};
use serde::Serialize;

/// The paths `standards/reviewers.toml` must list under
/// `[domains.credential]` (decision 0001 item 8).
pub const CREDENTIAL_PATHS: [&str; 2] = ["**/authz/grants/**", "**/authz/recipient.pub"];

/// One problem.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Finding {
    pub code: &'static str,
    pub path: String,
    pub message: String,
}

fn finding(code: &'static str, path: &str, message: impl Into<String>) -> Finding {
    Finding {
        code,
        path: path.to_owned(),
        message: message.into(),
    }
}

/// Checks every tracked `*/authz/` folder and the reviewers file.
///
/// # Errors
///
/// `git ls-files` failing or a tracked file that can't be read.
pub fn check(root: &Path) -> Result<Vec<Finding>> {
    let mut findings = reviewers(root)?;
    for (project, files) in authz_folders(&tracked(root)?) {
        findings.extend(folder(root, &project, &files)?);
    }
    Ok(findings)
}

/// AUZ-005.
fn reviewers(root: &Path) -> Result<Vec<Finding>> {
    const FILE: &str = "standards/reviewers.toml";
    let text = fs::read_to_string(root.join(FILE)).with_context(|| format!("reading {FILE}"))?;
    let value: toml::Value = toml::from_str(&text).with_context(|| format!("parsing {FILE}"))?;
    let paths: Vec<&str> = value
        .get("domains")
        .and_then(|d| d.get("credential"))
        .and_then(|c| c.get("paths"))
        .and_then(toml::Value::as_array)
        .map(|a| a.iter().filter_map(toml::Value::as_str).collect())
        .unwrap_or_default();
    Ok(CREDENTIAL_PATHS
        .iter()
        .filter(|p| !paths.contains(p))
        .map(|p| {
            finding(
                "AUZ-005",
                FILE,
                format!("[domains.credential] paths must include \"{p}\", so grants need the credential reviewer"),
            )
        })
        .collect())
}

/// Tracked files whose path has an `authz` folder, from the repo root.
fn tracked(root: &Path) -> Result<Vec<String>> {
    let out = Command::new("git")
        .args(["ls-files", "--", "*authz/*"])
        .current_dir(root)
        .output()
        .context("running git ls-files")?;
    if !out.status.success() {
        bail!(
            "git ls-files failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
    Ok(String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(str::to_owned)
        .collect())
}

/// Groups files by product folder: the part before `/authz/` for a
/// `schema.zed`, `recipient.pub` or anything under `grants/`. Paths
/// relative to that `authz/` folder.
pub(super) fn authz_folders(files: &[String]) -> BTreeMap<String, Vec<String>> {
    let mut folders: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for file in files {
        let found = match file.split_once("/authz/grants/") {
            Some((project, _)) => Some((project, &file[project.len() + "/authz/".len()..])),
            None => file.rsplit_once("/authz/"),
        };
        let Some((project, rest)) = found else {
            continue;
        };
        if rest == "schema.zed"
            || rest == "levels.toml"
            || rest == "recipient.pub"
            || rest.starts_with("grants/")
        {
            folders
                .entry(project.to_owned())
                .or_default()
                .push(rest.to_owned());
        }
    }
    folders
}

/// AUZ-001 to AUZ-004 and AUZ-006 to AUZ-008 for one product's `authz/`
/// folder.
fn folder(root: &Path, project: &str, files: &[String]) -> Result<Vec<Finding>> {
    let dir = root.join(project).join("authz");
    let at = |rest: &str| format!("{project}/authz/{rest}");
    let mut findings = Vec::new();
    let schema = if files.iter().any(|f| f == "schema.zed") {
        let text = fs::read_to_string(dir.join("schema.zed"))?;
        match Schema::parse(&text) {
            Ok(schema) => Some(schema),
            Err(e) => {
                findings.push(finding("AUZ-001", &at("schema.zed"), e.to_string()));
                None
            }
        }
    } else {
        findings.push(finding(
            "AUZ-001",
            &at(""),
            "grants, levels or a recipient without a schema.zed",
        ));
        None
    };
    let grants: Vec<&str> = files
        .iter()
        .filter_map(|f| f.strip_prefix("grants/"))
        .collect();
    let mut handles: BTreeSet<String> = BTreeSet::new();
    for rel in &grants {
        let path = at(&format!("grants/{rel}"));
        let Some(grant) = grant_path(rel, &path, &mut findings) else {
            continue;
        };
        if grant.relation() != ADMIN {
            findings.push(finding(
                "AUZ-008",
                &path,
                "only the admin is a sealed grant (grants/admin/); appoint everyone else in the management app",
            ));
        }
        if let Some(schema) = &schema
            && let Err(e) = grant.resource_type(schema)
        {
            findings.push(finding("AUZ-001", &path, e.to_string()));
        }
        if !handles.insert(grant.handle().to_owned()) {
            findings.push(finding(
                "AUZ-003",
                &path,
                format!(
                    "handle `{}` is used twice; a role change moves the file",
                    grant.handle()
                ),
            ));
        }
        let text = fs::read_to_string(dir.join("grants").join(rel))?;
        if let Err(e) = check_sealed(&text) {
            findings.push(finding("AUZ-003", &path, e.to_string()));
        }
    }
    if !grants.is_empty() || files.iter().any(|f| f == "recipient.pub") {
        findings.extend(recipient(&dir, project, &at("recipient.pub")));
    }
    if let Some(schema) = &schema {
        findings.extend(levels(&dir, schema, files, !grants.is_empty(), &at)?);
    }
    Ok(findings)
}

/// AUZ-001 (path shape) and AUZ-002 (handle).
fn grant_path(rel: &str, path: &str, findings: &mut Vec<Finding>) -> Option<GrantPath> {
    let shape = rel
        .split_once('/')
        .and_then(|(relation, file)| Some((relation, file.strip_suffix(EXTENSION)?)))
        .filter(|(relation, handle)| !relation.is_empty() && !handle.contains('/'));
    let Some((relation, handle)) = shape else {
        findings.push(finding(
            "AUZ-001",
            path,
            "a grant is grants/<relation>/<handle>.sealed",
        ));
        return None;
    };
    if let Err(message) = check_handle(handle, relation) {
        findings.push(finding("AUZ-002", path, message));
        return None;
    }
    GrantPath::parse(rel)
        .map_err(|e| findings.push(finding("AUZ-001", path, e.to_string())))
        .ok()
}

/// AUZ-004.
fn recipient(dir: &Path, project: &str, path: &str) -> Option<Finding> {
    let Ok(text) = fs::read_to_string(dir.join("recipient.pub")) else {
        return Some(finding(
            "AUZ-004",
            path,
            "grants need the product's public recipient here (minted by Infra Mint)",
        ));
    };
    match Recipient::parse(&text) {
        Err(e) => Some(finding("AUZ-004", path, e.to_string())),
        Ok(r) if r.product() != project => Some(finding(
            "AUZ-004",
            path,
            format!("the recipient is for `{}`, not `{project}`", r.product()),
        )),
        Ok(_) => None,
    }
}

/// AUZ-006 (the main type, when the product has grants or levels) and
/// AUZ-007 (its `levels.toml`).
fn levels(
    dir: &Path,
    schema: &Schema,
    files: &[String],
    has_grants: bool,
    at: &dyn Fn(&str) -> String,
) -> Result<Vec<Finding>> {
    let has_levels = files.iter().any(|f| f == "levels.toml");
    if !has_grants && !has_levels {
        return Ok(Vec::new());
    }
    if let Err(e) = main_type(schema) {
        return Ok(vec![finding("AUZ-006", &at("schema.zed"), e.to_string())]);
    }
    if !has_levels {
        return Ok(Vec::new());
    }
    let text = fs::read_to_string(dir.join("levels.toml"))?;
    Ok(match Levels::parse(&text, schema) {
        Ok(_) => Vec::new(),
        Err(e) => vec![finding("AUZ-007", &at("levels.toml"), e.to_string())],
    })
}
