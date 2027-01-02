//! `chores email-columns`: no database keeps an email, a mail address or a
//! phone number outside an open request or invitation
//! (standards/docs/account-ids.md).
//!
//!   PID-102  A column named like one, on any other table. A request or
//!            invitation table must also have an end date column.
//!   PID-101  Such a column is a key, or an index names it.
//!   PID-100  `standards/email-columns.toml` has an entry with no reason, a
//!            to-do that is gone, or nothing left to allow, so the list only
//!            shrinks.
//!
//! It judges the tables left after all of a folder's migrations, so a column
//! a later one drops doesn't count, and each other SQL file and each `CREATE
//! TABLE` in Rust on its own. It goes by names: an email in a JSON or note
//! column, in a column with another name or in one a format string or a
//! `CREATE TABLE ... AS` makes isn't seen.

mod names;
mod sql;
#[cfg(test)]
mod tests;

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;
use std::process::{Command, ExitCode};

use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};

use sql::{Column, Schema};

/// The columns allowed to stay for now, or for good.
const LIST: &str = "standards/email-columns.toml";

#[derive(clap::Args)]
pub struct Args {
    /// Print JSON instead of text.
    #[arg(long)]
    json: bool,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct AllowList {
    #[serde(default)]
    column: Vec<AllowedColumn>,
    #[serde(default)]
    database: Vec<AllowedDatabase>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct AllowedColumn {
    /// The migrations folder, or the file, that makes the table.
    database: String,
    table: String,
    column: String,
    #[serde(default)]
    reason: String,
    /// The to-do that removes it. Without one it is a standing exception.
    until: Option<String>,
    /// The to-do that stops it being a key or in an index.
    key_until: Option<String>,
}

/// A whole database that holds no account of ours.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct AllowedDatabase {
    database: String,
    #[serde(default)]
    reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
struct Finding {
    rule: &'static str,
    path: String,
    message: String,
}

/// A column that may hold a way to reach a person.
struct Contact<'a> {
    database: &'a str,
    table: &'a str,
    column: &'a Column,
    /// On an open request or invitation that ends.
    request: bool,
    key: bool,
}

/// Runs the check, prints what it found and gives the exit code.
pub fn run(root: &Path, args: &Args) -> Result<ExitCode> {
    let text =
        std::fs::read_to_string(root.join(LIST)).with_context(|| format!("reading {LIST}"))?;
    let list: AllowList = toml::from_str(&text).with_context(|| format!("parsing {LIST}"))?;
    let findings = judge(&databases(root)?, &list, |todo| root.join(todo).is_file());
    if args.json {
        println!("{}", serde_json::to_string_pretty(&findings)?);
    } else {
        print!("{}", render(&findings));
    }
    Ok(if findings.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

/// Every database the tracked files make, by the folder of its migrations or
/// by its one file. Test files make none that anyone uses.
fn databases(root: &Path) -> Result<BTreeMap<String, Schema>> {
    let out = Command::new("git")
        .args(["grep", "-lIiz", "-e", "create table", "-e", "alter table"])
        .args([
            "-e",
            "create index",
            "-e",
            "drop table",
            "-e",
            "create unique index",
        ])
        .args(["--", "*.sql", "*.rs"])
        .current_dir(root)
        .output()
        .context("running git grep")?;
    // 1 means nothing matched.
    ensure!(
        matches!(out.status.code(), Some(0 | 1)),
        "git grep failed: {}",
        String::from_utf8_lossy(&out.stderr).trim()
    );
    let listed = String::from_utf8_lossy(&out.stdout);
    let mut paths: Vec<&str> = listed.split('\0').filter(|p| !p.is_empty()).collect();
    // Migrations run in the order of their names.
    paths.sort_unstable();
    let mut databases: BTreeMap<String, Schema> = BTreeMap::new();
    for path in paths.into_iter().filter(|p| !is_test(p)) {
        // A file deleted in the working tree makes nothing.
        let Ok(text) = std::fs::read_to_string(root.join(path)) else {
            continue;
        };
        let text = if path.ends_with(".rs") {
            sql::from_rust(&text)
        } else {
            text
        };
        databases
            .entry(database_of(path).to_string())
            .or_default()
            .apply(path, &text);
    }
    Ok(databases)
}

fn is_test(path: &str) -> bool {
    path.split('/').any(|p| matches!(p, "tests" | "tests.rs")) || path.ends_with("_tests.rs")
}

fn database_of(path: &str) -> &str {
    match path.rsplit_once('/') {
        Some((folder, _)) if folder.ends_with("/migrations") && path.ends_with(".sql") => folder,
        _ => path,
    }
}

/// Whether the table holds requests or invitations that end by themselves.
fn is_request(table: &str, columns: &[Column]) -> bool {
    let has = |name: &str| columns.iter().any(|c| c.name == name);
    let named = [
        "request",
        "requests",
        "invitation",
        "invitations",
        "invites",
    ]
    .iter()
    .any(|n| table.rsplit('_').next() == Some(n));
    // The roles library deletes its requests 30 days after `requested_at`
    // (auth_sdk AUTH-011), so its tables carry no second date.
    let ends = has("expires_at")
        || has("ends_at")
        || (table.ends_with("_access_requests") && has("requested_at"));
    named && ends
}

fn contacts<'a>(database: &'a str, schema: &'a Schema) -> Vec<Contact<'a>> {
    let mut out = Vec::new();
    for (table, columns) in &schema.tables {
        let request = is_request(table, columns);
        for column in columns
            .iter()
            .filter(|c| names::names_contact(&c.name, &c.kind))
        {
            let indexed = schema
                .indexes
                .values()
                .any(|i| i.table == *table && i.names.contains(&column.name));
            out.push(Contact {
                database,
                table,
                column,
                request,
                key: column.key || indexed,
            });
        }
    }
    out
}

fn judge(
    databases: &BTreeMap<String, Schema>,
    list: &AllowList,
    exists: impl Fn(&str) -> bool,
) -> Vec<Finding> {
    let found: Vec<Contact> = databases.iter().flat_map(|(d, s)| contacts(d, s)).collect();
    let mut findings = Vec::new();
    for c in &found {
        if list.database.iter().any(|d| d.database == c.database) {
            continue;
        }
        let entry = list.column.iter().find(|e| e.is_for(c));
        findings.extend(refused(c, entry));
    }
    for entry in &list.column {
        let contact = found.iter().find(|c| entry.is_for(c));
        findings.extend(entry.problems(contact, &exists).into_iter().map(listed));
    }
    for entry in &list.database {
        let name = &entry.database;
        if entry.reason.trim().is_empty() {
            findings.push(listed(format!("{name} has no reason")));
        }
        if !found.iter().any(|c| c.database == *name) {
            findings.push(listed(format!(
                "{name} has no such column any more; delete its entry"
            )));
        }
    }
    findings
}

/// What is wrong with one column, given its entry on the list.
fn refused(c: &Contact, entry: Option<&AllowedColumn>) -> Vec<Finding> {
    let Contact { table, column, .. } = c;
    let name = format!("{table}.{}", column.name);
    let finding = |rule, message| Finding {
        rule,
        path: column.file.clone(),
        message,
    };
    let mut out = Vec::new();
    if !c.request && entry.is_none() {
        out.push(finding(
            "PID-102",
            format!(
                "{name} looks like a way to reach a person; keep the account ID instead, or put \
                 it on a request or invitation table with an `expires_at` column"
            ),
        ));
    }
    if c.key && entry.is_none_or(|e| e.key_until.is_none()) {
        out.push(finding(
            "PID-101",
            format!("{name} is a key or in an index; find people by account ID"),
        ));
    }
    out
}

fn listed(message: String) -> Finding {
    Finding {
        rule: "PID-100",
        path: LIST.to_string(),
        message,
    }
}

impl AllowedColumn {
    fn is_for(&self, c: &Contact) -> bool {
        self.database == c.database && self.table == c.table && self.column == c.column.name
    }

    fn problems(&self, contact: Option<&Contact>, exists: impl Fn(&str) -> bool) -> Vec<String> {
        let name = format!("{}.{} in {}", self.table, self.column, self.database);
        let Some(contact) = contact else {
            return vec![format!("{name} is gone; delete its entry")];
        };
        let mut out = Vec::new();
        if self.reason.trim().is_empty() {
            out.push(format!("{name} has no reason"));
        }
        if contact.request && self.key_until.is_none() {
            out.push(format!(
                "{name} is on a request that ends, which is allowed; delete its entry"
            ));
        }
        if self.key_until.is_some() && !contact.key {
            out.push(format!("{name} is no longer a key; delete `key_until`"));
        }
        for todo in [&self.until, &self.key_until].into_iter().flatten() {
            if !exists(todo) {
                out.push(format!("{name} waits for {todo}, which is closed"));
            }
        }
        out
    }
}

/// The findings as `error[PID-...]` lines, or an ok line.
fn render(findings: &[Finding]) -> String {
    let mut out = String::new();
    for f in findings {
        let _ = writeln!(out, "error[{}] {}: {}", f.rule, f.path, f.message);
    }
    if findings.is_empty() {
        out.push_str("email-columns: ok (no address kept outside a request, or listed)\n");
    } else {
        out.push_str(
            "Rules: standards/docs/account-ids.md; exceptions: standards/email-columns.toml\n",
        );
    }
    out
}
