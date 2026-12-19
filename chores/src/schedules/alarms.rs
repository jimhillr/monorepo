//! Durable Object alarms. A Durable Object sets its own alarms in code, so
//! no config file holds their schedule: each Worker whose code sets one
//! describes it in an `alarms.toml` next to its `wrangler.toml`, and
//! SCH-004 fails a Worker that sets alarms without one.
//!
//! ```toml
//! [[alarm]]
//! object = "Scoreboard"           # the Durable Object class
//! schedule = "every 10 s while a game is on"
//! timezone = "UTC"                # optional, UTC by default
//! state = "live"                  # optional, live by default
//! code = "src/schedule.rs"        # where the schedule is decided
//! ```

use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use serde::Deserialize;

use super::Entry;

/// The file beside `wrangler.toml` that describes a Worker's alarms.
pub const FILE: &str = "alarms.toml";

#[derive(Debug, Deserialize)]
struct File {
    #[serde(default)]
    alarm: Vec<Alarm>,
}

#[derive(Debug, Deserialize)]
struct Alarm {
    object: String,
    schedule: String,
    #[serde(default = "utc")]
    timezone: String,
    #[serde(default = "live")]
    state: String,
    code: String,
}

fn utc() -> String {
    "UTC".into()
}

fn live() -> String {
    "live".into()
}

/// The alarms one `alarms.toml` describes, for the Worker named in the
/// `wrangler.toml` beside it; a problem for each alarm that is wrong.
pub fn parse(source: &str, worker: &str, text: &str) -> Result<(Vec<Entry>, Vec<String>)> {
    let file: File = toml::from_str(text).with_context(|| format!("parsing {source}"))?;
    let mut entries = Vec::new();
    let mut problems = Vec::new();
    if file.alarm.is_empty() {
        problems.push(format!("error[SCH-004] {source}: no [[alarm]] entries"));
    }
    for a in file.alarm {
        if a.state != "live" && a.state != "off" {
            problems.push(format!(
                "error[SCH-004] {source}: alarm of {} has state `{}`, not `live` or `off`",
                a.object, a.state
            ));
        }
        if a.schedule.trim().is_empty() || a.code.trim().is_empty() {
            problems.push(format!(
                "error[SCH-004] {source}: alarm of {} needs a `schedule` and the `code` that decides it",
                a.object
            ));
        }
        entries.push(Entry {
            kind: "cloudflare-alarm".into(),
            name: format!("{worker} ({})", a.object),
            schedule: a.schedule,
            timezone: a.timezone,
            state: a.state,
            source: source.to_string(),
        });
    }
    Ok((entries, problems))
}

/// The alarms of every Worker, from the `alarms.toml` beside each
/// `wrangler.toml`, and the SCH-004 problems: a Worker whose code sets
/// alarms with no `alarms.toml`, or a malformed one.
pub fn entries(root: &Path, wranglers: &[String]) -> Result<(Vec<Entry>, Vec<String>)> {
    let mut entries = Vec::new();
    let mut problems = Vec::new();
    for rel in wranglers {
        let dir = Path::new(rel).parent().unwrap_or_else(|| Path::new(""));
        let alarms = dir.join(FILE);
        let source = alarms.to_string_lossy().replace('\\', "/");
        if root.join(&alarms).is_file() {
            let wrangler = fs::read_to_string(root.join(rel))?;
            let worker = toml::from_str::<toml::Value>(&wrangler)
                .ok()
                .and_then(|v| {
                    v.get("name")
                        .and_then(toml::Value::as_str)
                        .map(String::from)
                })
                .unwrap_or_else(|| rel.clone());
            let text = fs::read_to_string(root.join(&alarms))?;
            let (e, p) = parse(&source, &worker, &text)?;
            entries.extend(e);
            problems.extend(p);
        } else if worker_sets_alarms(&root.join(dir))? {
            problems.push(format!(
                "error[SCH-004] {rel}: the Worker's code sets Durable Object alarms but no {source} describes them (standards/docs/scheduled-tasks/README.md)"
            ));
        }
    }
    Ok((entries, problems))
}

/// Whether a Worker's source sets Durable Object alarms.
#[must_use]
pub fn sets_alarms(text: &str) -> bool {
    ["set_alarm(", "setAlarm(", "#[durable_object(alarm"]
        .iter()
        .any(|needle| text.contains(needle))
}

/// Whether any `.rs`, `.ts` or `.js` file under `dir` (but not in
/// `target`, `build` or `node_modules`) sets alarms.
pub fn worker_sets_alarms(dir: &Path) -> Result<bool> {
    let Ok(read) = fs::read_dir(dir) else {
        return Ok(false);
    };
    for entry in read {
        let entry = entry?;
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if entry.file_type()?.is_dir() {
            if name.starts_with('.') || ["target", "build", "node_modules"].contains(&name.as_str())
            {
                continue;
            }
            if worker_sets_alarms(&path)? {
                return Ok(true);
            }
        } else if Path::new(&name)
            .extension()
            .is_some_and(|x| x == "rs" || x == "ts" || x == "js")
            && fs::read_to_string(&path).is_ok_and(|t| sets_alarms(&t))
        {
            return Ok(true);
        }
    }
    Ok(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILE_TEXT: &str = "[[alarm]]\nobject = \"Scoreboard\"\nschedule = \"every 10 s while a game is on\"\ncode = \"src/schedule.rs\"\n";

    #[test]
    fn reads_an_alarm() -> Result<()> {
        let (entries, problems) = parse("w/alarms.toml", "live", FILE_TEXT)?;
        assert_eq!(problems, Vec::<String>::new());
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].kind, "cloudflare-alarm");
        assert_eq!(entries[0].name, "live (Scoreboard)");
        assert_eq!(entries[0].timezone, "UTC");
        assert_eq!(entries[0].state, "live");
        Ok(())
    }

    #[test]
    fn flags_bad_alarms() -> Result<()> {
        let (_, problems) = parse("a.toml", "w", "")?;
        assert!(problems[0].contains("no [[alarm]]"));
        let paused = FILE_TEXT.replace("code =", "state = \"paused\"\ncode =");
        let (_, problems) = parse("a.toml", "w", &paused)?;
        assert!(problems[0].contains("paused"));
        let blank = FILE_TEXT.replace("every 10 s while a game is on", " ");
        let (_, problems) = parse("a.toml", "w", &blank)?;
        assert!(problems[0].contains("schedule"));
        assert!(parse("a.toml", "w", "[[alarm]]\nobject = \"X\"\n").is_err());
        Ok(())
    }

    #[test]
    fn reads_a_repo() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let root = dir.path();
        for w in ["live/src", "merger/src", "plain/src"] {
            fs::create_dir_all(root.join(w))?;
        }
        fs::write(
            root.join("live/wrangler.toml"),
            "name = \"jimhillr-live\"\n",
        )?;
        fs::write(root.join("live/alarms.toml"), FILE_TEXT)?;
        fs::write(root.join("live/src/lib.rs"), "storage.set_alarm(0)")?;
        fs::write(root.join("merger/wrangler.toml"), "name = \"merger\"\n")?;
        fs::write(root.join("merger/src/lib.rs"), "storage.set_alarm(0)")?;
        fs::write(root.join("plain/wrangler.toml"), "name = \"plain\"\n")?;
        fs::write(root.join("plain/src/lib.rs"), "fn main() {}")?;
        let wranglers = [
            "live/wrangler.toml",
            "merger/wrangler.toml",
            "plain/wrangler.toml",
        ]
        .map(String::from);
        let (entries, problems) = entries(root, &wranglers)?;
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].name, "jimhillr-live (Scoreboard)");
        assert_eq!(entries[0].source, "live/alarms.toml");
        assert_eq!(problems.len(), 1);
        assert!(problems[0].contains("merger/wrangler.toml"));
        Ok(())
    }

    #[test]
    fn spots_code_that_sets_alarms() {
        assert!(sets_alarms("storage.set_alarm(0).await?;"));
        assert!(sets_alarms("await this.ctx.storage.setAlarm(Date.now());"));
        assert!(sets_alarms("#[durable_object(alarm)]\nimpl X {}"));
        assert!(!sets_alarms("// no alarms here"));
    }
}
