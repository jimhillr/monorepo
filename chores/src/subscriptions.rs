//! `chores subscriptions`: everyone who listens to the event hub, read
//! from each project's `subscriptions/<name>.toml` (operate decision 0004,
//! `operate/docs/subscription-format.md`), and the checks on those files.
//! The hub's build reads the same files with the same parser.
//!
//!   EVT-001  Every subscription file reads: its name, types, target,
//!            secret name and batching hold, and it sits in a top-level
//!            project's `subscriptions/` folder, where the hub looks.
//!   EVT-002  Each subscription signs with a secret of its own.
//!   EVT-003  A `binding` is a `[[services]]` binding in the hub's
//!            `wrangler.toml`.
//!   EVT-004  Its signing secret is declared in `infra/docs/secrets.toml`.
//!   EVT-005  The hub's `mise.toml` has an `# affected-by:` line for its
//!            folder, or changing it would not deploy the hub.
//!
//! An `off` subscription may name a binding or a secret that isn't there
//! yet, so a subscriber can land before both.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use events_envelope::subscription::{check_all, parse};
use events_envelope::{Deliver, Subscription};

const HUB: &str = "operate/events/wrangler.toml";
const SECRETS: &str = "infra/docs/secrets.toml";
const HUB_TASKS: &str = "operate/events/mise.toml";

/// Every subscription that reads, and what is wrong.
#[derive(Debug, Default)]
pub struct Found {
    pub subscriptions: Vec<Subscription>,
    pub problems: Vec<String>,
}

/// Reads and checks every subscription under `root`.
pub fn find(root: &Path) -> Result<Found> {
    let mut files = Vec::new();
    collect(root, "", 0, &mut files)?;
    files.sort();
    let mut found = Found::default();
    for rel in files {
        let parts: Vec<&str> = rel.split('/').collect();
        let [project, _, file] = parts.as_slice() else {
            found.problems.push(format!(
                "error[EVT-001] {rel}: the hub reads only <project>/subscriptions/<name>.toml"
            ));
            continue;
        };
        let text = fs::read_to_string(root.join(&rel)).with_context(|| format!("reading {rel}"))?;
        match parse(project, file.trim_end_matches(".toml"), &text) {
            Ok(s) => found.subscriptions.push(s),
            Err(e) => found.problems.push(format!("error[EVT-001] {rel}: {e}")),
        }
    }
    for fault in check_all(&found.subscriptions) {
        found.problems.push(format!("error[EVT-002] {fault}"));
    }
    let tasks = fs::read_to_string(root.join(HUB_TASKS)).unwrap_or_default();
    let projects: BTreeSet<&str> = found
        .subscriptions
        .iter()
        .filter_map(|s| s.key.split('/').next())
        .collect();
    for project in projects {
        let line = format!("# affected-by: ../../{project}/subscriptions");
        if !tasks.lines().any(|l| l == line) {
            found
                .problems
                .push(format!("error[EVT-005] {HUB_TASKS} needs `{line}`"));
        }
    }
    let bindings = names(root, HUB, "services", "binding")?;
    let secrets = names(root, SECRETS, "credential", "secrets")?;
    for s in found.subscriptions.iter().filter(|s| s.on) {
        if let Deliver::Binding { binding, .. } = &s.deliver
            && !bindings.contains(binding)
        {
            found.problems.push(format!(
                "error[EVT-003] {}: {HUB} has no [[services]] binding {binding}",
                s.key
            ));
        }
        if let Some(secret) = s.deliver.secret()
            && !secrets.contains(secret)
        {
            found.problems.push(format!(
                "error[EVT-004] {}: {SECRETS} has no credential whose secrets name {secret}",
                s.key
            ));
        }
    }
    Ok(found)
}

/// The `.toml` files in any folder named `subscriptions`.
fn collect(root: &Path, rel: &str, depth: usize, out: &mut Vec<String>) -> Result<()> {
    if depth > 4 {
        return Ok(());
    }
    for entry in fs::read_dir(root.join(rel))? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().to_string();
        let path = if rel.is_empty() {
            name.clone()
        } else {
            format!("{rel}/{name}")
        };
        if entry.file_type()?.is_dir() {
            if !name.starts_with('.') && !["node_modules", "target"].contains(&name.as_str()) {
                collect(root, &path, depth + 1, out)?;
            }
        } else if rel.ends_with("/subscriptions")
            && Path::new(&name).extension().is_some_and(|e| e == "toml")
        {
            out.push(path);
        }
    }
    Ok(())
}

/// Every `field` (a string or a list of them) of the `[[table]]`s in a
/// file; none when the file isn't there.
fn names(root: &Path, rel: &str, table: &str, field: &str) -> Result<BTreeSet<String>> {
    let Ok(text) = fs::read_to_string(root.join(rel)) else {
        return Ok(BTreeSet::new());
    };
    let file: toml::Table = toml::from_str(&text).with_context(|| format!("parsing {rel}"))?;
    let mut out = BTreeSet::new();
    for row in file
        .get(table)
        .and_then(toml::Value::as_array)
        .into_iter()
        .flatten()
    {
        match row.get(field) {
            Some(toml::Value::String(s)) => {
                out.insert(s.clone());
            }
            Some(toml::Value::Array(list)) => {
                out.extend(list.iter().filter_map(|v| v.as_str()).map(str::to_owned));
            }
            _ => {}
        }
    }
    Ok(out)
}

/// The listeners as a Markdown table.
pub fn render(subscriptions: &[Subscription]) -> String {
    let mut out = String::from(
        "| Subscription | Events | Sent to | State | Why |\n| --- | --- | --- | --- | --- |\n",
    );
    for s in subscriptions {
        let types: Vec<&str> = s.types.iter().map(|t| t.name()).collect();
        let to = match &s.deliver {
            Deliver::Pull => "nobody: it reads the log".to_owned(),
            Deliver::Binding { binding, path, .. } => format!("{binding}{path}"),
            Deliver::Https { url, .. } => url.clone(),
        };
        let state = if s.on { "on" } else { "off" };
        let _ = writeln!(
            out,
            "| {} | {} | {to} | {state} | {} |",
            s.key,
            types.join(", "),
            s.description
        );
    }
    let _ = writeln!(out, "\n{} subscriptions.", subscriptions.len());
    out
}

/// Prints the listing (not with `check`) and every problem. Returns
/// whether there were none.
pub fn run(root: &Path, check: bool) -> Result<bool> {
    let found = find(root)?;
    if !check {
        print!("{}", render(&found.subscriptions));
    }
    for problem in &found.problems {
        println!("{problem}");
    }
    Ok(found.problems.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILE: &str = r#"
name = "inbox"
description = "Wakes an agent."
types = ["forge.change.landed"]
[deliver]
binding = "INBOX"
path = "/events"
secret = "INBOX_WEBHOOK_SECRET"
"#;

    fn repo(files: &[(&str, &str)]) -> Found {
        let dir = tempfile::tempdir().unwrap();
        for (rel, text) in files {
            let path = dir.path().join(rel);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }
        find(dir.path()).unwrap()
    }

    const WIRED: [(&str, &str); 3] = [
        (HUB_TASKS, "# affected-by: ../../genai/subscriptions\n"),
        (HUB, "[[services]]\nbinding = \"INBOX\"\nservice = \"x\"\n"),
        (
            SECRETS,
            "[[credential]]\nid = \"a\"\nsecrets = [\"INBOX_WEBHOOK_SECRET\"]\n",
        ),
    ];

    #[test]
    fn lists_who_listens() {
        let mut files = WIRED.to_vec();
        files.push(("genai/subscriptions/inbox.toml", FILE));
        files.push(("genai/subscriptions/README.md", "not one"));
        let found = repo(&files);
        assert_eq!(found.problems, Vec::<String>::new());
        let table = render(&found.subscriptions);
        assert!(table.contains(
            "| genai/inbox | forge.change.landed | INBOX/events | on | Wakes an agent. |"
        ));
        assert!(table.contains("1 subscriptions."));
    }

    #[test]
    fn says_what_is_wrong() {
        let codes = |files: &[(&str, &str)]| -> Vec<String> {
            repo(files)
                .problems
                .iter()
                .map(|p| p[6..13].to_owned())
                .collect()
        };
        let one = ("genai/subscriptions/inbox.toml", FILE);
        assert_eq!(codes(&[one]), ["EVT-005", "EVT-003", "EVT-004"]);
        let off = format!("state = \"off\"\n{FILE}");
        assert_eq!(
            codes(&[WIRED[0], ("genai/subscriptions/inbox.toml", &off)]).len(),
            0
        );
        assert_eq!(
            codes(&[("genai/subscriptions/other.toml", FILE)]),
            ["EVT-001"]
        );
        assert_eq!(
            codes(&[("forge/merger/subscriptions/inbox.toml", FILE)]),
            ["EVT-001"]
        );
        let mut files = WIRED.to_vec();
        files.extend([one, ("pane/subscriptions/inbox.toml", FILE)]);
        assert_eq!(codes(&files), ["EVT-002", "EVT-005"]);
    }
}
