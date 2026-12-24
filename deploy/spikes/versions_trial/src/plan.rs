//! What the trial writes and reads around wrangler: each version's config,
//! wrangler's own output file, and the guard that keeps it on `s1` names.

use serde_json::Value;

/// The two versions the trial moves traffic between.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Version {
    A,
    B,
}

impl Version {
    pub fn label(self) -> &'static str {
        match self {
            Self::A => "a",
            Self::B => "b",
        }
    }

    /// The folder of migrations this version brings: `a` the first table,
    /// `b` the added column.
    pub fn migrations(self) -> &'static str {
        match self {
            Self::A => "migrations/start",
            Self::B => "migrations/add",
        }
    }
}

/// The trial only ever touches staging resources: a name that isn't a
/// `jhr-<type>-s1-<id>` resource ID is refused, so a wrong edit can't point
/// its delete at something live.
pub fn is_throwaway(name: &str) -> bool {
    let mut parts = name.split('-');
    let shape = (parts.next(), parts.next(), parts.next(), parts.next());
    matches!(shape, (Some("jhr"), Some("sv" | "db"), Some("s1"), Some(id))
        if id.len() == 8 && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit()))
        && parts.next().is_none()
}

/// Whether this CI run is a landing. Weekly CD deploys every project again
/// on a schedule, and the trial has nothing to redeploy.
pub fn is_landing(event: Option<&str>) -> bool {
    event == Some("push")
}

/// The first `key = "value"` in a wrangler.toml.
pub fn setting<'a>(toml: &'a str, key: &str) -> Option<&'a str> {
    toml.lines().find_map(|line| {
        let (k, v) = line.split_once('=')?;
        (k.trim() == key).then(|| v.trim().trim_matches('"'))
    })
}

/// wrangler.toml for one version: no `[build]` (deploy builds nothing,
/// SEC-008), the real database ID, the version's own site, its cron, and
/// Version URLs on or off.
pub fn config(
    toml: &str,
    version: Version,
    database_id: &str,
    cron: &str,
    version_urls: bool,
) -> String {
    let mut out = String::new();
    let mut in_build = false;
    for line in toml.lines() {
        if line.starts_with('[') {
            in_build = line.starts_with("[build]");
        }
        if in_build {
            continue;
        }
        let key = line.split('=').next().unwrap_or_default().trim();
        let line = match key {
            "database_name" => format!("{line}\ndatabase_id = \"{database_id}\""),
            "migrations_dir" => format!("migrations_dir = \"{}\"", version.migrations()),
            "directory" => format!("directory = \"site_{}\"", version.label()),
            "crons" => format!("crons = [\"{cron}\"]"),
            "preview_urls" => format!("preview_urls = {version_urls}"),
            _ => line.to_string(),
        };
        out.push_str(&line);
        out.push('\n');
    }
    out
}

/// One field of the last entry of `kind` in the file wrangler writes when
/// `WRANGLER_OUTPUT_FILE_PATH` is set (one JSON object a line).
pub fn output_field(ndjson: &str, kind: &str, field: &str) -> Option<String> {
    ndjson
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter(|v| v["type"] == kind)
        .filter_map(|v| v[field].as_str().map(str::to_string))
        .next_back()
}

/// The header that asks for one version of one Worker.
pub fn override_header(worker: &str, version_id: &str) -> String {
    format!("Cloudflare-Workers-Version-Overrides: {worker}=\"{version_id}\"")
}

/// The header that keeps one caller on one version.
pub fn key_header(key: &str) -> String {
    format!("Cloudflare-Workers-Version-Key: {key}")
}

/// A message as one GitHub Actions notice, which shows on the run's page.
pub fn notice(title: &str, body: &str) -> String {
    let body = body
        .replace('%', "%25")
        .replace('\r', "%0D")
        .replace('\n', "%0A");
    format!("::notice title={title}::{body}")
}

#[cfg(test)]
mod tests {
    use super::*;

    const TOML: &str = include_str!("../wrangler.toml");

    #[test]
    fn only_staging_names_pass() {
        assert!(is_throwaway("jhr-sv-s1-gqkcz6yj"));
        assert!(is_throwaway("jhr-db-s1-6h6j0wx1"));
        for name in [
            "",
            "jimhillr-pane",
            "jhr-sv-p1-hqgzc06v",
            "jhr-db-p1-1c5nk0j4",
            "jhr-sv-s1-gqkcz6yj-x",
            "jhr-sv-s1-",
        ] {
            assert!(!is_throwaway(name), "{name}");
        }
    }

    #[test]
    fn the_committed_config_names_only_throwaway_resources() {
        for key in ["name", "database_name"] {
            assert!(setting(TOML, key).is_some_and(is_throwaway), "{key}");
        }
    }

    /// With an ID here, wrangler deletes that ID and never looks up the name.
    #[test]
    fn the_committed_config_has_no_database_id() {
        assert_eq!(setting(TOML, "database_id"), None);
    }

    #[test]
    fn only_a_landing_runs_it() {
        assert!(is_landing(Some("push")));
        for event in [None, Some("schedule"), Some("workflow_dispatch")] {
            assert!(!is_landing(event), "{event:?}");
        }
    }

    #[test]
    fn each_version_gets_its_own_config() {
        let b = config(TOML, Version::B, "id-1", "*/2 * * * *", false);
        assert!(!b.contains("worker-build"), "{b}");
        assert!(!b.contains("[build]"));
        assert_eq!(setting(&b, "database_id"), Some("id-1"));
        assert_eq!(setting(&b, "directory"), Some("site_b"));
        assert_eq!(setting(&b, "crons"), Some("[\"*/2 * * * *\"]"));
        assert_eq!(setting(&b, "preview_urls"), Some("false"));
        assert!(b.contains("[[d1_databases]]") && b.contains("[triggers]"));
        let a = config(TOML, Version::A, "id-1", "* * * * *", true);
        assert_eq!(setting(&a, "directory"), Some("site_a"));
        assert_eq!(setting(&a, "preview_urls"), Some("true"));
    }

    #[test]
    fn reads_the_last_matching_output_entry() {
        let out = "{\"type\":\"wrangler-session\"}\nnot json\n\
            {\"type\":\"version-upload\",\"version_id\":\"one\"}\n\
            {\"type\":\"version-upload\",\"version_id\":\"two\",\"preview_url\":null}\n";
        assert_eq!(
            output_field(out, "version-upload", "version_id").as_deref(),
            Some("two")
        );
        assert_eq!(output_field(out, "version-upload", "preview_url"), None);
        assert_eq!(output_field(out, "deploy", "version_id"), None);
    }

    #[test]
    fn notices_stay_on_one_line() {
        assert_eq!(notice("t", "10%\nb"), "::notice title=t::10%25%0Ab");
    }
}
