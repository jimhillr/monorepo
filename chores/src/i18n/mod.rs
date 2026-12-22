//! `chores i18n`: the checks and tools of
//! [`design_system` decision 0002](../../../design_system/docs/decisions/0002-internationalization.md)
//! (phase 2), one module per subcommand. The file layout and formats are in
//! [`design_system/docs/i18n.md`](../../../design_system/docs/i18n.md).
//!
//! - `check` (in the audit): I18N-001 to I18N-008, see [`check`].
//! - `status`: reviewed, draft, stale and missing per project and locale.
//! - `pseudo`: writes the `en-XA` and `ar-XB` pseudo-locales.
//! - `strings` (in the audit): I18N-010 to I18N-012, the ratchet on text
//!   literals left in code, see [`strings`].

mod check;
mod fluent;
mod layout;
mod load;
mod plurals;
mod pseudo;
mod ratchet;
mod review;
mod status;
mod strings;
#[cfg(test)]
mod tests;

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result, bail};
use serde::Serialize;

use layout::Project;

#[derive(Debug, clap::Args)]
pub struct Args {
    #[command(subcommand)]
    pub action: Action,
}

#[derive(Debug, clap::Subcommand)]
pub enum Action {
    /// I18N-001 to I18N-008: Fluent files parse, translations use only the
    /// `en-US` message's variables and have the plural categories their
    /// language needs, shipped locales have reviewed what may not fall
    /// back, review files name existing messages. Exits 1 on an error.
    Check(Filter),
    /// Per project and locale: messages and pages reviewed, draft, stale
    /// and missing.
    Status(Filter),
    /// Write the never-shipped `en-XA` (long, accented) and `ar-XB`
    /// (mirrored) pseudo-locales beside each `locales/en-US/` folder.
    Pseudo {
        /// Only these top-level projects.
        projects: Vec<String>,
    },
    /// I18N-010 to I18N-012: count text literals left in `rsx!` and
    /// `index.html` per project and hold them to the `strings` baseline in
    /// its docs/i18n.toml. Without projects, the ones with a `locales/`
    /// folder. Exits 1 when a count rose or a baseline is missing.
    Strings {
        /// Lower each baseline to its count (writes docs/i18n.toml).
        #[arg(long)]
        write: bool,
        #[command(flatten)]
        filter: Filter,
    },
}

#[derive(Debug, clap::Args)]
pub struct Filter {
    /// Print JSON instead of text.
    #[arg(long)]
    pub json: bool,
    /// Only these top-level projects.
    pub projects: Vec<String>,
}

/// One problem.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Finding {
    pub code: String,
    pub path: String,
    pub message: String,
    pub error: bool,
}

impl Finding {
    pub fn error(code: &str, path: &str, message: impl Into<String>) -> Self {
        Self {
            code: code.to_string(),
            path: path.to_string(),
            message: message.into(),
            error: true,
        }
    }

    pub fn warning(code: &str, path: &str, message: impl Into<String>) -> Self {
        Self {
            error: false,
            ..Self::error(code, path, message)
        }
    }
}

/// Prints findings; `true` when none is an error.
fn report(findings: &[Finding], json: bool) -> Result<bool> {
    if json {
        println!("{}", serde_json::to_string_pretty(findings)?);
    } else {
        for f in findings {
            let level = if f.error { "error" } else { "warning" };
            println!("{level}[{}] {}: {}", f.code, f.path, f.message);
        }
    }
    Ok(findings.iter().all(|f| !f.error))
}

/// Runs `chores i18n`; `Ok(false)` when a check failed.
///
/// # Errors
///
/// `git ls-files` failing, a tracked file that can't be read, or a pseudo
/// file that can't be written.
pub fn run(root: &Path, args: &Args) -> Result<bool> {
    let tracked = crate::quality::source::tracked_files(root)?;
    match &args.action {
        Action::Check(filter) => {
            let mut findings = Vec::new();
            for project in selected(&tracked, &filter.projects).values() {
                findings.extend(check::check(&load::load(root, project)?));
            }
            report(&findings, filter.json)
        }
        Action::Status(filter) => {
            let mut loaded = Vec::new();
            for project in selected(&tracked, &filter.projects).values() {
                loaded.push(load::load(root, project)?);
            }
            let rows = status::rows(&loaded);
            if filter.json {
                println!("{}", serde_json::to_string_pretty(&rows)?);
            } else {
                print!("{}", status::table(&rows));
            }
            Ok(true)
        }
        Action::Pseudo { projects } => {
            for project in selected(&tracked, projects).values() {
                for path in write_pseudo(root, project)? {
                    println!("i18n pseudo: wrote {path}");
                }
            }
            Ok(true)
        }
        Action::Strings { write, filter } => {
            let findings = ratchet::run(root, &tracked, &filter.projects, *write)?;
            report(&findings, filter.json)
        }
    }
}

/// The projects with i18n files, narrowed to `only` when given.
fn selected(tracked: &[String], only: &[String]) -> BTreeMap<String, Project> {
    let mut projects = layout::scan(tracked);
    if !only.is_empty() {
        projects.retain(|name, _| only.contains(name));
    }
    projects
}

/// Writes both pseudo-locales of every `en-US` file in `project`.
fn write_pseudo(root: &Path, project: &Project) -> Result<Vec<String>> {
    let mut written = Vec::new();
    for catalog in project.catalogs.values() {
        for file in catalog.source_files() {
            let source_path = catalog.path(plurals::SOURCE, &file);
            let text = fs::read_to_string(root.join(&source_path))
                .with_context(|| format!("reading {source_path}"))?;
            let Ok(resource) = fluent::parse(&text) else {
                bail!("{source_path} doesn't parse; run `chores i18n check`");
            };
            for (kind, locale) in pseudo::Kind::ALL {
                let path = catalog.path(locale, &file);
                let full = root.join(&path);
                if let Some(parent) = full.parent() {
                    fs::create_dir_all(parent)?;
                }
                fs::write(&full, pseudo::transform(&resource, kind))
                    .with_context(|| format!("writing {path}"))?;
                written.push(path);
            }
        }
    }
    Ok(written)
}

/// Whether `path` ends in `.<ext>`, any case.
fn has_extension(path: &str, ext: &str) -> bool {
    Path::new(path)
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case(ext))
}
