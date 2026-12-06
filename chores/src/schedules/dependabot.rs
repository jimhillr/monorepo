//! Dependabot version updates: each `updates` entry of
//! `.github/dependabot.yml` runs on its own `schedule`, so the inventory
//! lists them, one row per ecosystem and schedule.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use anyhow::Result;

use super::Entry;

/// Where Dependabot's configuration lives.
pub const FILE: &str = ".github/dependabot.yml";

/// The schedule of one `updates` entry.
#[derive(Debug, Default, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Update {
    ecosystem: String,
    interval: String,
    day: String,
    time: String,
    timezone: String,
}

/// The Dependabot rows of the inventory, or none without the file.
pub fn entries(root: &Path) -> Result<Vec<Entry>> {
    let path = root.join(FILE);
    if !path.is_file() {
        return Ok(Vec::new());
    }
    Ok(parse(&fs::read_to_string(path)?))
}

/// Groups the `updates` entries of a `dependabot.yml` by ecosystem and
/// schedule.
pub fn parse(text: &str) -> Vec<Entry> {
    let mut updates: Vec<Update> = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if let Some(eco) = trimmed.strip_prefix("- package-ecosystem:") {
            updates.push(Update {
                ecosystem: unquote(eco),
                ..Update::default()
            });
            continue;
        }
        let Some(update) = updates.last_mut() else {
            continue;
        };
        let Some((key, value)) = trimmed.split_once(':') else {
            continue;
        };
        let value = unquote(value);
        match key {
            "interval" => update.interval = value,
            "day" => update.day = value,
            "time" => update.time = value,
            "timezone" => update.timezone = value,
            _ => {}
        }
    }
    let mut groups: BTreeMap<Update, usize> = BTreeMap::new();
    for u in updates {
        *groups.entry(u).or_default() += 1;
    }
    groups
        .into_iter()
        .map(|(u, n)| Entry {
            kind: "dependabot".into(),
            name: format!(
                "Dependabot {} ({n} {})",
                u.ecosystem,
                if n == 1 { "directory" } else { "directories" }
            ),
            schedule: schedule(&u),
            timezone: if u.timezone.is_empty() {
                "UTC".into()
            } else {
                u.timezone.clone()
            },
            state: "live".into(),
            source: FILE.into(),
        })
        .collect()
}

/// A readable schedule: the interval, its day and its time, or "time set
/// by GitHub" when the file gives none.
fn schedule(u: &Update) -> String {
    let mut out = if u.interval.is_empty() {
        "no interval".to_string()
    } else {
        u.interval.clone()
    };
    if !u.day.is_empty() {
        out.push_str(", ");
        out.push_str(&u.day);
    }
    out.push_str(", ");
    if u.time.is_empty() {
        out.push_str("time set by GitHub");
    } else {
        out.push_str(&u.time);
    }
    out
}

fn unquote(value: &str) -> String {
    let v = value.split(" #").next().unwrap_or(value).trim();
    v.trim_matches(|c| c == '"' || c == '\'').to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_updates_by_ecosystem_and_schedule() {
        let text = "version: 2\nupdates:\n  - package-ecosystem: \"cargo\"\n    directory: \"/a\"\n    schedule:\n      interval: \"weekly\"\n      day: \"monday\"\n  - package-ecosystem: \"cargo\"\n    directory: \"/b\"\n    schedule:\n      interval: \"weekly\"\n      day: \"monday\"\n  - package-ecosystem: npm\n    directory: /c\n    schedule:\n      interval: daily\n      time: \"05:30\"\n      timezone: America/New_York\n";
        let entries = parse(text);
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].name, "Dependabot cargo (2 directories)");
        assert_eq!(entries[0].schedule, "weekly, monday, time set by GitHub");
        assert_eq!(entries[0].timezone, "UTC");
        assert_eq!(entries[1].name, "Dependabot npm (1 directory)");
        assert_eq!(entries[1].schedule, "daily, 05:30");
        assert_eq!(entries[1].timezone, "America/New_York");
        assert!(entries.iter().all(|e| e.kind == "dependabot"));
    }

    #[test]
    fn no_updates_no_rows() {
        assert_eq!(parse("version: 2\nupdates: []\n"), Vec::<Entry>::new());
    }
}
