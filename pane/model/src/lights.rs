//! Health lights for the repo-wide checks (pane decision 0003): one green,
//! amber, red or grey light per check in `standards/repo-health.toml`,
//! worked out from the latest finished run of each check's workflow on
//! `main`. The pane Worker builds a [`Report`] and serves it as
//! `GET /api/v1/checks`; the web app and agents read the same JSON. No I/O
//! here, so the rules are unit tested natively and run the same in the
//! Worker.

use serde::{Deserialize, Serialize};

use crate::Health;
use crate::repo_health::{RepoHealth, Row, anchor};

/// The API route for every light, and the prefix for one (`/<id>`).
pub const CHECKS_URL: &str = "/api/v1/checks";

/// Where the lights come from today. When a check moves to the job engine
/// its light comes from its scorecard instead (pane decision 0002).
pub const SOURCE_FORGE_RUNS: &str = "forge-runs";

const DAY: u64 = 24 * 60 * 60;

/// Every check's light, grouped by domain in the file's order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Report {
    /// When the Worker built it, RFC 3339 UTC.
    pub generated_at: String,
    /// The worst light over every check.
    pub overall: Health,
    pub checks: Vec<CheckLight>,
}

/// One check's light and why.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckLight {
    /// The check's slug, from its name (`main-ci-cd`).
    pub id: String,
    /// The check's name, such as `Main CI/CD`.
    pub name: String,
    /// The domain it belongs to, such as `Build and deploy`.
    pub domain: String,
    pub light: Health,
    /// One line on why it has this light.
    pub reason: String,
    /// When it runs, as the file says.
    pub runs: String,
    /// What red means, Markdown, as the file says.
    pub red_means: String,
    /// Where the light came from ([`SOURCE_FORGE_RUNS`] today).
    pub source: String,
    /// When the run behind the light finished, RFC 3339 UTC.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub finished_at: Option<String>,
    /// The run behind the light.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run_url: Option<String>,
}

/// The latest finished run of one workflow on `main`, as the forge reports
/// it (GitHub's `workflow_runs[0]`; other forges map to the same fields).
#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize)]
pub struct Run {
    #[serde(default)]
    pub conclusion: Option<String>,
    /// When the run last changed, which for a finished run is when it
    /// finished.
    #[serde(default)]
    pub updated_at: String,
    #[serde(default)]
    pub html_url: String,
}

/// What the Worker learned about one workflow.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Lookup {
    /// The latest finished run on `main`, or `None` when there is none.
    Found(Option<Run>),
    /// The forge couldn't be read; the text says why.
    Failed(String),
}

/// The workflow file a badge image shows, such as `push-main.yml` from
/// `https://github.com/<owner>/<repo>/actions/workflows/push-main.yml/badge.svg`.
/// `None` for a badge that isn't a workflow's (a stored result's SVG).
pub fn workflow_file(image: &str) -> Option<&str> {
    let (_, rest) = image.split_once("/actions/workflows/")?;
    let (file, tail) = rest.split_once('/')?;
    let ok = tail.starts_with("badge.svg")
        && (file.ends_with(".yml") || file.ends_with(".yaml"))
        && file
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'));
    ok.then_some(file)
}

/// Every workflow file the checks need, once each, in the file's order.
pub fn workflows(health: &RepoHealth) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for row in health.domain.iter().flat_map(|d| &d.row) {
        for file in row.badge.iter().filter_map(|b| workflow_file(&b.image)) {
            if !out.iter().any(|f| f == file) {
                out.push(file.to_owned());
            }
        }
    }
    out
}

/// How old a green run may get before its light turns amber, from the
/// row's `runs` text. `None` for checks that run on an event (a push, an
/// approval), which can rightly go quiet for weeks.
pub fn stale_after(runs: &str) -> Option<u64> {
    let runs = runs.to_ascii_lowercase();
    if runs.contains("hourly") {
        // Hourly only on game days; a week covers the gap between them.
        Some(8 * DAY)
    } else if runs.starts_with("daily") || runs.contains("nightly") {
        Some(2 * DAY)
    } else if runs.starts_with("weekly") {
        Some(8 * DAY)
    } else if runs.starts_with("monthly") {
        Some(32 * DAY)
    } else if runs.starts_with("quarterly") {
        Some(93 * DAY)
    } else {
        None
    }
}

/// One workflow's light, from its latest finished run on `main`.
pub fn run_light(lookup: &Lookup, stale: Option<u64>, now: u64) -> (Health, String) {
    let run = match lookup {
        Lookup::Failed(why) => return (Health::Grey, format!("couldn't read the forge: {why}")),
        Lookup::Found(None) => return (Health::Grey, "no finished run on main yet".into()),
        Lookup::Found(Some(run)) => run,
    };
    let when = parse_time(&run.updated_at);
    let age = when.map(|t| now.saturating_sub(t));
    let ago = age.map_or_else(|| "at an unknown time".into(), describe_age);
    match run.conclusion.as_deref() {
        Some("success") => match (stale, age) {
            (Some(limit), Some(age)) if age > limit => (
                Health::Amber,
                format!(
                    "last passed {ago}, longer ago than its schedule allows (over {})",
                    describe_age(limit)
                ),
            ),
            _ => (Health::Green, format!("passed {ago}")),
        },
        Some("failure" | "timed_out" | "startup_failure") => (Health::Red, format!("failed {ago}")),
        Some(other) => (Health::Amber, format!("last run {ago} ended {other}")),
        None => (Health::Grey, "the latest run has no result".into()),
    }
}

/// One check's light: the worst of its workflows' lights. A check with no
/// workflow badge (a stored result) is grey until its scorecard lands.
pub fn check_light(
    domain: &str,
    row: &Row,
    lookup: &dyn Fn(&str) -> Lookup,
    now: u64,
) -> CheckLight {
    let stale = stale_after(&row.runs);
    let mut light = Health::Grey;
    let mut reason = "no live result yet: a stored result, shown when its scorecard lands".into();
    let mut run: Option<Run> = None;
    let mut first = true;
    for file in row.badge.iter().filter_map(|b| workflow_file(&b.image)) {
        let found = lookup(file);
        let (this, why) = run_light(&found, stale, now);
        if first || this > light {
            light = this;
            reason = why;
            run = match found {
                Lookup::Found(r) => r,
                Lookup::Failed(_) => None,
            };
        }
        first = false;
    }
    CheckLight {
        id: anchor(&row.area),
        name: row.area.clone(),
        domain: domain.to_owned(),
        light,
        reason,
        runs: row.runs.clone(),
        red_means: row.red.clone(),
        source: SOURCE_FORGE_RUNS.into(),
        finished_at: run
            .as_ref()
            .filter(|r| !r.updated_at.is_empty())
            .map(|r| r.updated_at.clone()),
        run_url: run.filter(|r| !r.html_url.is_empty()).map(|r| r.html_url),
    }
}

/// Every check's light. `now` is seconds since the Unix epoch.
pub fn report(health: &RepoHealth, lookup: &dyn Fn(&str) -> Lookup, now: u64) -> Report {
    let checks: Vec<CheckLight> = health
        .domain
        .iter()
        .flat_map(|d| d.row.iter().map(|r| check_light(&d.name, r, lookup, now)))
        .collect();
    let overall = checks.iter().map(|c| c.light).max().unwrap_or(Health::Grey);
    Report {
        generated_at: format_time(now),
        overall,
        checks,
    }
}

/// How many checks have each light: green, amber, red, grey.
pub fn counts(checks: &[CheckLight]) -> [usize; 4] {
    let count = |h: Health| checks.iter().filter(|c| c.light == h).count();
    [
        count(Health::Green),
        count(Health::Amber),
        count(Health::Red),
        count(Health::Grey),
    ]
}

/// The word shown beside a light, so colour is never the only cue.
pub fn word(light: Health) -> &'static str {
    match light {
        Health::Green => "Healthy",
        Health::Amber => "Look soon",
        Health::Red => "Failing",
        Health::Grey => "Unknown",
    }
}

/// "5 minutes ago", "3 hours ago" or "2 days ago" for an age in seconds.
pub fn describe_age(secs: u64) -> String {
    let (n, unit) = if secs < 2 * 60 * 60 {
        (secs / 60, "minute")
    } else if secs < 2 * DAY {
        (secs / (60 * 60), "hour")
    } else {
        (secs / DAY, "day")
    };
    if n == 1 {
        format!("1 {unit} ago")
    } else {
        format!("{n} {unit}s ago")
    }
}

/// Seconds since the Unix epoch for `YYYY-MM-DDTHH:MM:SSZ` (what forges
/// send). `None` for anything else.
pub fn parse_time(text: &str) -> Option<u64> {
    let b = text.as_bytes();
    if b.len() != 20 || b[4] != b'-' || b[7] != b'-' || b[10] != b'T' || b[19] != b'Z' {
        return None;
    }
    let num = |from: usize, to: usize| text.get(from..to)?.parse::<u64>().ok();
    let (y, m, d) = (num(0, 4)?, num(5, 7)?, num(8, 10)?);
    let (hh, mm, ss) = (num(11, 13)?, num(14, 16)?, num(17, 19)?);
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) || hh > 23 || mm > 59 || ss > 60 {
        return None;
    }
    let days = days_from_civil(y, m, d)?;
    Some(days * DAY + hh * 3600 + mm * 60 + ss)
}

/// `YYYY-MM-DDTHH:MM:SSZ` for seconds since the Unix epoch.
pub fn format_time(secs: u64) -> String {
    let (y, m, d) = civil_from_days(secs / DAY);
    let rem = secs % DAY;
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        rem / 3600,
        rem % 3600 / 60,
        rem % 60
    )
}

// Howard Hinnant's days-from-civil, for dates from 1970 on.
fn days_from_civil(y: u64, m: u64, d: u64) -> Option<u64> {
    let y = if m <= 2 { y.checked_sub(1)? } else { y };
    let era = y / 400;
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    (era * 146_097 + doe).checked_sub(719_468)
}

fn civil_from_days(days: u64) -> (u64, u64, u64) {
    let z = days + 719_468;
    let era = z / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + u64::from(m <= 2);
    (y, m, d)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repo_health::{Badge, Domain};

    const NOW: &str = "2026-12-22T12:00:00Z";

    fn now() -> u64 {
        parse_time(NOW).unwrap_or_default()
    }

    fn badge(image: &str) -> Badge {
        Badge {
            alt: "a".into(),
            image: image.into(),
            link: "https://e.x".into(),
        }
    }

    fn wf(file: &str) -> Badge {
        badge(&format!(
            "https://github.com/jimhillr/monorepo/actions/workflows/{file}/badge.svg"
        ))
    }

    fn row(area: &str, runs: &str, badges: Vec<Badge>) -> Row {
        Row {
            area: area.into(),
            runs: runs.into(),
            checks: "c".into(),
            red: "it broke".into(),
            pane: None,
            badge: badges,
        }
    }

    fn run(conclusion: &str, at: &str) -> Lookup {
        Lookup::Found(Some(Run {
            conclusion: Some(conclusion.into()),
            updated_at: at.into(),
            html_url: format!("https://e.x/runs/{conclusion}"),
        }))
    }

    #[test]
    fn times_round_trip() {
        assert_eq!(parse_time("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(parse_time("2000-03-01T00:00:01Z"), Some(951_868_801));
        assert_eq!(format_time(now()), NOW);
        assert_eq!(format_time(951_868_801), "2000-03-01T00:00:01Z");
        for bad in [
            "",
            "2026-12-22",
            "2026-13-01T00:00:00Z",
            "2026-12-22T12:00:00+01:00",
        ] {
            assert_eq!(parse_time(bad), None, "{bad}");
        }
    }

    #[test]
    fn finds_workflow_files_in_badges() {
        assert_eq!(
            workflow_file("https://github.com/o/r/actions/workflows/push-main.yml/badge.svg"),
            Some("push-main.yml")
        );
        assert_eq!(
            workflow_file(
                "https://github.com/o/r/actions/workflows/nightly-downloads.yml/badge.svg?branch=main"
            ),
            Some("nightly-downloads.yml")
        );
        assert_eq!(
            workflow_file("https://raw.githubusercontent.com/o/r/coverage-results/badge.svg"),
            None
        );
        assert_eq!(
            workflow_file("https://github.com/o/r/actions/workflows/a%2F..yml/badge.svg"),
            None
        );
    }

    #[test]
    fn schedules_set_how_stale_green_may_get() {
        assert_eq!(stale_after("Daily"), Some(2 * DAY));
        assert_eq!(
            stale_after("Each push to `main` and nightly"),
            Some(2 * DAY)
        );
        assert_eq!(
            stale_after("Weekly, and on a push to `main`"),
            Some(8 * DAY)
        );
        assert_eq!(stale_after("Hourly while NFL games finish"), Some(8 * DAY));
        assert_eq!(stale_after("Quarterly, after Jim approves"), Some(93 * DAY));
        assert_eq!(stale_after("Every push to `main`"), None);
        assert_eq!(stale_after("Dependabot's schedule"), None);
    }

    #[test]
    fn runs_give_lights() {
        let n = now();
        let day = Some(2 * DAY);
        let light = |l: &Lookup, s| run_light(l, s, n).0;
        assert_eq!(
            light(&run("success", "2026-12-22T06:00:00Z"), day),
            Health::Green
        );
        assert_eq!(
            light(&run("success", "2026-12-10T06:00:00Z"), day),
            Health::Amber
        );
        assert_eq!(
            light(&run("success", "2026-12-10T06:00:00Z"), None),
            Health::Green
        );
        assert_eq!(
            light(&run("failure", "2026-12-22T06:00:00Z"), day),
            Health::Red
        );
        assert_eq!(
            light(&run("timed_out", "2026-12-22T06:00:00Z"), day),
            Health::Red
        );
        assert_eq!(
            light(&run("cancelled", "2026-12-22T06:00:00Z"), day),
            Health::Amber
        );
        assert_eq!(light(&Lookup::Found(None), day), Health::Grey);
        assert_eq!(light(&Lookup::Failed("HTTP 403".into()), day), Health::Grey);
        let (_, why) = run_light(&run("success", "2026-12-22T06:00:00Z"), day, n);
        assert_eq!(why, "passed 6 hours ago");
        let (_, why) = run_light(&run("failure", "2026-12-19T12:00:00Z"), day, n);
        assert_eq!(why, "failed 3 days ago");
    }

    #[test]
    fn a_check_takes_its_worst_workflow_and_stored_results_are_grey() {
        let health = RepoHealth {
            domain: vec![Domain {
                name: "Quality".into(),
                summary: "s".into(),
                row: vec![
                    row(
                        "Code coverage",
                        "Daily",
                        vec![
                            badge(
                                "https://raw.githubusercontent.com/o/r/coverage-results/badge.svg",
                            ),
                            wf("nightly-coverage.yml"),
                            wf("push-main.yml"),
                        ],
                    ),
                    row(
                        "Eval coverage",
                        "After each eval run",
                        vec![badge(
                            "https://raw.githubusercontent.com/o/r/evals/badge.svg",
                        )],
                    ),
                ],
            }],
        };
        assert_eq!(
            workflows(&health),
            ["nightly-coverage.yml", "push-main.yml"]
        );
        let lookup = |file: &str| match file {
            "nightly-coverage.yml" => run("failure", "2026-12-22T03:00:00Z"),
            _ => run("success", "2026-12-22T11:00:00Z"),
        };
        let report = report(&health, &lookup, now());
        assert_eq!(report.generated_at, NOW);
        assert_eq!(report.overall, Health::Red);
        let [coverage, evals] = &report.checks[..] else {
            panic!("two checks");
        };
        assert_eq!(coverage.id, "code-coverage");
        assert_eq!(coverage.domain, "Quality");
        assert_eq!(coverage.light, Health::Red);
        assert_eq!(coverage.reason, "failed 9 hours ago");
        assert_eq!(coverage.red_means, "it broke");
        assert_eq!(
            coverage.run_url.as_deref(),
            Some("https://e.x/runs/failure")
        );
        assert_eq!(
            coverage.finished_at.as_deref(),
            Some("2026-12-22T03:00:00Z")
        );
        assert_eq!(evals.light, Health::Grey);
        assert_eq!(evals.run_url, None);
        assert_eq!(counts(&report.checks), [0, 0, 1, 1]);
        assert_eq!(word(Health::Red), "Failing");
    }

    #[test]
    fn report_round_trips_as_json() -> Result<(), serde_json::Error> {
        let health = RepoHealth {
            domain: vec![Domain {
                name: "Build".into(),
                summary: "s".into(),
                row: vec![row("Main CI/CD", "Every push", vec![wf("push-main.yml")])],
            }],
        };
        let lookup = |_: &str| Lookup::Found(None);
        let report = report(&health, &lookup, now());
        let json = serde_json::to_string(&report)?;
        assert!(json.contains("\"light\":\"grey\""), "{json}");
        assert!(!json.contains("run_url"), "{json}");
        assert_eq!(serde_json::from_str::<Report>(&json)?, report);
        Ok(())
    }
}
