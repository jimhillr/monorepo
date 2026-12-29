//! Health lights for the repo-wide checks (pane decision 0003): one green,
//! amber, red or grey light per check in `standards/repo-health.toml`,
//! worked out from the latest report each check's workflow sent pane when
//! it finished on `main` (`POST /api/reports`, decision 0003 point 4 as
//! amended 2026-12-23). The pane Worker builds a [`Report`] and serves it as
//! `GET /api/v1/checks`; the web app and agents read the same JSON. No I/O
//! here, so the rules are unit tested natively and run the same in the
//! Worker.
//!
//! No data is as bad as bad data (Jim, 2026-12-23): a check whose report is
//! late for its schedule, or that nothing reports yet, is red, with
//! [`CheckLight::missing_data`] set and the word "No report", so a missing
//! report never reads as a failing test.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::repo_health::{RepoHealth, Review, Row, anchor};
use crate::{Health, Signal};

/// The API route for every light, and the prefix for one (`/<id>`).
pub const CHECKS_URL: &str = "/api/v1/checks";

/// What Dependabot's updates report under: GitHub runs them as a dynamic
/// workflow with no file in the repo.
pub const DEPENDABOT: &str = "dependabot-updates";

/// What the stored eval coverage reports under: the branch it is kept on.
pub const EVALS: &str = "evals-results";

/// Where the lights come from: the reports jobs push to pane. When a check
/// moves to the job engine its light comes from its scorecard instead
/// (pane decision 0002).
pub const SOURCE_REPORTS: &str = "reports";

const DAY: u64 = 24 * 60 * 60;

/// The source of a check whose light is a service's own answer, for a check
/// no workflow runs ([`Row::service`]).
pub const SOURCE_SERVICE: &str = "service";

/// The source of a check whose light is one of our own jobs' report
/// ([`Row::job`], [`crate::job_lights`]).
pub const SOURCE_JOB: &str = "job";

/// The source of a check whose light is the age of its last review by hand
/// ([`Row::review`]).
pub const SOURCE_REVIEW: &str = "review";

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
    /// True when the light is red because a report is missing or late, not
    /// because a run failed. Look at the job's schedule, not its tests.
    #[serde(default)]
    pub missing_data: bool,
    /// One line on why it has this light.
    pub reason: String,
    /// When it runs, as the file says.
    pub runs: String,
    /// What red means, Markdown, as the file says.
    pub red_means: String,
    /// Where the light came from: [`SOURCE_REPORTS`], [`SOURCE_SERVICE`],
    /// [`SOURCE_JOB`] or [`SOURCE_REVIEW`].
    pub source: String,
    /// When the run behind the light finished, RFC 3339 UTC.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub finished_at: Option<String>,
    /// The run behind the light.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run_url: Option<String>,
}

/// One finished run of a workflow on `main`, as its job reported it to
/// pane (the same fields any forge or our job engine can fill in).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Run {
    /// `success`, `failure`, `timed_out`, `cancelled`, `skipped`, ...
    #[serde(default)]
    pub conclusion: Option<String>,
    /// When the run finished, `YYYY-MM-DDTHH:MM:SSZ`.
    #[serde(default)]
    pub updated_at: String,
    #[serde(default)]
    pub html_url: String,
    /// What the reporter found, in plain words, for a report that sums up
    /// more than one run or no run at all ([`DEPENDABOT`], [`EVALS`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

/// What pane knows about one workflow, service or job.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Lookup {
    /// The latest report, or `None` when none has arrived.
    Found(Option<Run>),
    /// Pane couldn't read its own store; the text says why.
    Failed(String),
    /// A service said how it is, just now.
    Answered { light: Health, reason: String },
    /// One of our own jobs said how it is in the report it wrote `at` (RFC
    /// 3339 UTC). It goes late like a workflow's.
    Reported {
        light: Health,
        reason: String,
        at: String,
    },
    /// A service or job didn't answer, or not in words pane knows; the text
    /// says why. No data, so it is red.
    NoAnswer(String),
}

/// What the check behind a badge image reports under: the workflow file,
/// such as `push-main.yml` from
/// `https://github.com/<owner>/<repo>/actions/workflows/push-main.yml/badge.svg`,
/// [`DEPENDABOT`] or [`EVALS`]. `None` for any other badge (code coverage's
/// SVG, whose workflow reports beside it).
pub fn workflow_file(image: &str) -> Option<&str> {
    if image.ends_with("/actions/workflows/dynamic/dependabot/dependabot-updates/badge.svg") {
        return Some(DEPENDABOT);
    }
    if image.starts_with("https://raw.githubusercontent.com/")
        && image.ends_with("/evals-results/badge.svg")
    {
        return Some(EVALS);
    }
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

/// How long after its last report a check's next report is late, from the
/// row's `runs` text: a day's grace past the schedule. `None` for checks
/// that run on an event (a push, an approval), which can rightly go quiet
/// for weeks; those are late only when no report has ever arrived.
pub fn late_after(runs: &str) -> Option<u64> {
    let runs = runs.to_ascii_lowercase();
    if runs.contains("hourly") {
        // Hourly only on game days; a week covers the gap between them.
        Some(8 * DAY)
    } else if runs.starts_with("daily") || runs.contains("nightly") {
        Some(2 * DAY)
    } else if runs.starts_with("weekly") || runs.starts_with("dependabot") {
        // .github/dependabot.yml checks every manifest weekly.
        Some(8 * DAY)
    } else if runs.starts_with("monthly") {
        Some(32 * DAY)
    } else if runs.starts_with("quarterly") {
        Some(93 * DAY)
    } else {
        None
    }
}

/// The light for a report too old for its schedule, whatever it said, or
/// `None` while it is recent enough.
fn too_old(age: Option<u64>, late: Option<u64>, said: &str) -> Option<(Health, String, bool)> {
    let (age, limit) = (age?, late?);
    (age > limit).then(|| {
        (
            Health::Red,
            format!(
                "no report for {}, longer than its schedule allows (over {}); the last one said {said}",
                describe_span(age),
                describe_span(limit),
            ),
            true,
        )
    })
}

/// One workflow's light from its latest report: the light, why, and
/// whether it is red for missing data rather than a failed run.
pub fn run_light(lookup: &Lookup, late: Option<u64>, now: u64) -> (Health, String, bool) {
    let run = match lookup {
        Lookup::Failed(why) => {
            return (
                Health::Grey,
                format!("couldn't read pane's reports: {why}"),
                false,
            );
        }
        Lookup::Found(None) => {
            return (
                Health::Red,
                "no report yet: its job hasn't reported to pane since reports began".into(),
                true,
            );
        }
        Lookup::Answered { light, reason } => return (*light, reason.clone(), false),
        Lookup::NoAnswer(why) => return (Health::Red, why.clone(), true),
        Lookup::Reported { light, reason, at } => {
            let Some(at) = parse_time(&whole_seconds(at)) else {
                let why = format!("its report has no readable time: {at:?}");
                return (Health::Red, why, true);
            };
            let age = now.saturating_sub(at);
            return too_old(Some(age), late, reason).unwrap_or_else(|| {
                let checked = format!("{reason}, checked {}", describe_age(age));
                (*light, checked, false)
            });
        }
        Lookup::Found(Some(run)) => run,
    };
    let when = parse_time(&run.updated_at);
    let age = when.map(|t| now.saturating_sub(t));
    let said = run.conclusion.as_deref().unwrap_or("nothing");
    if let Some(old) = too_old(age, late, said) {
        return old;
    }
    let ago = age.map_or_else(|| "at an unknown time".into(), describe_age);
    match run.conclusion.as_deref() {
        Some(said) if run.detail.is_some() => {
            let detail = run.detail.as_deref().unwrap_or_default();
            (
                reported_light(said),
                format!("{detail}, as of {ago}"),
                false,
            )
        }
        Some("success") => (Health::Green, format!("passed {ago}"), false),
        Some("failure" | "timed_out" | "startup_failure") => {
            (Health::Red, format!("failed {ago}"), false)
        }
        Some(other) => (
            Health::Amber,
            format!("last run {ago} ended {other}"),
            false,
        ),
        None => (
            Health::Grey,
            "the latest report has no result".into(),
            false,
        ),
    }
}

/// The light for a report that says in words what it found: `neutral` and
/// anything else that is neither a pass nor a failure is yellow.
fn reported_light(conclusion: &str) -> Health {
    match conclusion {
        "success" => Health::Green,
        "failure" => Health::Red,
        _ => Health::Amber,
    }
}

/// The light for a check done by hand, from the day it was last done:
/// green, then yellow, then red as it gets old. Red is for missing data: the
/// check is overdue, it didn't find a fault.
pub fn review_light(review: &Review, now: u64) -> (Health, String, bool) {
    let Some(last) = parse_time(&format!("{}T00:00:00Z", review.last)) else {
        let why = format!("its last check has no readable date: {:?}", review.last);
        return (Health::Red, why, true);
    };
    if last > now + DAY {
        let why = format!("its last check is dated in the future: {}", review.last);
        return (Health::Red, why, true);
    }
    let days = now.saturating_sub(last) / DAY;
    let ago = match days {
        0 => "today".to_owned(),
        1 => "1 day ago".to_owned(),
        n => format!("{n} days ago"),
    };
    let due = format!("last checked {ago} ({})", review.last);
    if days >= review.red_after_days {
        let limit = review.red_after_days;
        (
            Health::Red,
            format!("overdue: {due}, and it is due every {limit} days"),
            true,
        )
    } else if days >= review.yellow_after_days {
        let left = review.red_after_days - days;
        let unit = if left == 1 { "day" } else { "days" };
        (Health::Amber, format!("{due}, red in {left} {unit}"), false)
    } else {
        (Health::Green, due, false)
    }
}

/// One check's light: the worst of its workflows' lights (a failed run
/// beats a missing report, so the more useful reason shows), what its
/// service or job says, or how old its last review is. A check with
/// no workflow badge (a stored result) has nothing reporting it yet, which
/// is red for missing data until its scorecard lands.
pub fn check_light(
    domain: &str,
    row: &Row,
    lookup: &dyn Fn(&str) -> Lookup,
    now: u64,
) -> CheckLight {
    let late = late_after(&row.runs);
    let mut light = Health::Red;
    let mut missing = true;
    let mut reason = "no report: nothing reports this check to pane yet".into();
    let mut run: Option<Run> = None;
    let mut first = true;
    let workflows = row.badge.iter().filter_map(|b| workflow_file(&b.image));
    let ours = row
        .service
        .as_deref()
        .into_iter()
        .chain(row.job.iter().map(String::as_str));
    for asked in workflows.chain(ours) {
        let found = lookup(asked);
        let (this, why, this_missing) = run_light(&found, late, now);
        let worse = this > light || (this == light && missing && !this_missing);
        if first || worse {
            light = this;
            reason = why;
            missing = this_missing;
            run = match found {
                Lookup::Found(r) => r,
                Lookup::Reported { at, .. } => Some(Run {
                    updated_at: whole_seconds(&at),
                    ..Run::default()
                }),
                Lookup::Failed(_) | Lookup::Answered { .. } | Lookup::NoAnswer(_) => None,
            };
        }
        first = false;
    }
    if let Some(review) = &row.review {
        (light, reason, missing) = review_light(review, now);
    }
    CheckLight {
        id: anchor(&row.area),
        name: row.area.clone(),
        domain: domain.to_owned(),
        light,
        missing_data: missing,
        reason,
        runs: row.runs.clone(),
        red_means: row.red.clone(),
        source: match (&row.review, &row.service, row.job.first()) {
            (Some(_), _, _) => SOURCE_REVIEW.into(),
            (None, Some(_), _) => SOURCE_SERVICE.into(),
            (None, None, Some(_)) => SOURCE_JOB.into(),
            (None, None, None) => SOURCE_REPORTS.into(),
        },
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
    Report {
        generated_at: format_time(now),
        overall: worst(&checks),
        checks,
    }
}

/// `report` with only the checks `health` lists, and the worst light of
/// those, so what pane says overall is about the checks it shows.
#[must_use]
pub fn only(report: &Report, health: &RepoHealth) -> Report {
    let ids: BTreeSet<String> = health
        .domain
        .iter()
        .flat_map(|d| d.row.iter().map(|r| anchor(&r.area)))
        .collect();
    let checks: Vec<CheckLight> = report
        .checks
        .iter()
        .filter(|c| ids.contains(&c.id))
        .cloned()
        .collect();
    Report {
        generated_at: report.generated_at.clone(),
        overall: worst(&checks),
        checks,
    }
}

/// The worst light over `checks`, grey when there are none.
fn worst(checks: &[CheckLight]) -> Health {
    checks.iter().map(|c| c.light).max().unwrap_or(Health::Grey)
}

/// **Health checks**: the worst light of the checks about the top-level
/// `project`, and the first check with it. `None` when no check in
/// `health` is about it, so a project without one isn't counted as missing
/// a signal.
#[must_use]
pub fn project_signal(health: &RepoHealth, report: &Report, project: &str) -> Option<Signal> {
    let mut own = health.clone();
    for domain in &mut own.domain {
        domain.row.retain(|r| r.project.as_deref() == Some(project));
    }
    let own = only(report, &own);
    let first = own.checks.iter().find(|c| c.light == own.overall)?;
    Some(Signal {
        name: "Health checks".into(),
        health: own.overall,
        reason: format!("{}: {}", first.name, first.reason),
        evidence: vec![],
    })
}

/// How many checks are healthy, to look at soon, failing, without a
/// report (red for missing data), and unknown.
pub fn counts(checks: &[CheckLight]) -> [usize; 5] {
    let count = |h: Health, missing: bool| {
        checks
            .iter()
            .filter(|c| c.light == h && c.missing_data == missing)
            .count()
    };
    [
        count(Health::Green, false),
        count(Health::Amber, false),
        count(Health::Red, false),
        count(Health::Red, true),
        count(Health::Grey, false),
    ]
}

/// The word shown beside a light, so colour is never the only cue. A red
/// light for missing data says "No report", not "Failing".
pub fn word(light: Health, missing_data: bool) -> &'static str {
    match light {
        Health::Green => "Healthy",
        Health::Amber => "Look soon",
        Health::Red if missing_data => "No report",
        Health::Red => "Failing",
        Health::Grey => "Unknown",
    }
}

/// "3 hours" or "2 days" for a span in seconds.
pub fn describe_span(secs: u64) -> String {
    describe_age(secs).trim_end_matches(" ago").to_owned()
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

/// `2026-12-24T06:40:00.123Z` without its fraction, which [`parse_time`]
/// doesn't take: our jobs' clocks write milliseconds.
#[must_use]
pub fn whole_seconds(time: &str) -> String {
    time.split_once('.')
        .map_or_else(|| time.to_owned(), |(secs, _)| format!("{secs}Z"))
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
            project: None,
            runs: runs.into(),
            checks: "c".into(),
            red: "it broke".into(),
            pane: None,
            service: None,
            job: vec![],
            review: None,
            by_hand: None,
            badge: badges,
        }
    }

    fn run(conclusion: &str, at: &str) -> Lookup {
        Lookup::Found(Some(Run {
            conclusion: Some(conclusion.into()),
            updated_at: at.into(),
            html_url: format!("https://e.x/runs/{conclusion}"),
            detail: None,
        }))
    }

    #[test]
    fn a_projects_own_checks_light_its_signal() {
        let mut live = row("Live", "Daily", vec![wf("live.yml")]);
        live.project = Some("app".into());
        let mut nightly = row("Game day", "Daily", vec![wf("game.yml")]);
        nightly.project = Some("app".into());
        let health = RepoHealth {
            domain: vec![Domain {
                name: "D".into(),
                summary: "s".into(),
                row: vec![row("Main", "Daily", vec![wf("main.yml")]), live, nightly],
            }],
        };
        let lookup = |file: &str| {
            let said = if file == "game.yml" {
                "success"
            } else {
                "failure"
            };
            run(said, NOW)
        };
        let all = report(&health, &lookup, now());
        assert_eq!(all.overall, Health::Red);

        assert_eq!(
            project_signal(&health, &all, "app").map(|s| (s.name, s.health, s.reason)),
            Some((
                "Health checks".to_owned(),
                Health::Red,
                format!("Live: {}", all.checks[1].reason)
            ))
        );
        assert_eq!(project_signal(&health, &all, "tool"), None);

        // What pane says overall is only about the checks it shows.
        let mut shown = health;
        shown.domain[0].row.retain(|r| r.area == "Game day");
        let shown = only(&all, &shown);
        assert_eq!((shown.overall, shown.checks.len()), (Health::Green, 1));
        assert_eq!(only(&all, &RepoHealth::default()).overall, Health::Grey);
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
            workflow_file("https://raw.githubusercontent.com/o/r/evals-results/badge.svg"),
            Some(EVALS)
        );
        assert_eq!(
            workflow_file(
                "https://github.com/o/r/actions/workflows/dynamic/dependabot/dependabot-updates/badge.svg"
            ),
            Some(DEPENDABOT)
        );
        assert_eq!(
            workflow_file("https://github.com/o/r/actions/workflows/a%2F..yml/badge.svg"),
            None
        );
    }

    #[test]
    fn schedules_set_when_a_report_is_late() {
        assert_eq!(late_after("Daily"), Some(2 * DAY));
        assert_eq!(late_after("Each push to `main` and nightly"), Some(2 * DAY));
        assert_eq!(late_after("Weekly, and on a push to `main`"), Some(8 * DAY));
        assert_eq!(late_after("Hourly while NFL games finish"), Some(8 * DAY));
        assert_eq!(late_after("Quarterly, after Jim approves"), Some(93 * DAY));
        assert_eq!(late_after("Every push to `main`"), None);
        assert_eq!(late_after("Dependabot's schedule"), Some(8 * DAY));
    }

    #[test]
    fn reports_give_lights() {
        let n = now();
        let day = Some(2 * DAY);
        let light = |l: &Lookup, s| {
            let (h, _, missing) = run_light(l, s, n);
            (h, missing)
        };
        assert_eq!(
            light(&run("success", "2026-12-22T06:00:00Z"), day),
            (Health::Green, false)
        );
        assert_eq!(
            light(&run("success", "2026-12-10T06:00:00Z"), None),
            (Health::Green, false)
        );
        assert_eq!(
            light(&run("failure", "2026-12-22T06:00:00Z"), day),
            (Health::Red, false)
        );
        assert_eq!(
            light(&run("timed_out", "2026-12-22T06:00:00Z"), day),
            (Health::Red, false)
        );
        assert_eq!(
            light(&run("cancelled", "2026-12-22T06:00:00Z"), day),
            (Health::Amber, false)
        );
        assert_eq!(light(&Lookup::Found(None), day), (Health::Red, true));
        assert_eq!(light(&Lookup::Found(None), None), (Health::Red, true));
        assert_eq!(
            light(&Lookup::Failed("storage".into()), day),
            (Health::Grey, false)
        );
        let (_, why, _) = run_light(&run("success", "2026-12-22T06:00:00Z"), day, n);
        assert_eq!(why, "passed 6 hours ago");
        let (_, why, _) = run_light(&run("failure", "2026-12-21T12:00:00Z"), day, n);
        assert_eq!(why, "failed 24 hours ago");
    }

    #[test]
    fn a_report_with_words_says_them() {
        let light = |conclusion: &str, at: &str| {
            let said = Lookup::Found(Some(Run {
                conclusion: Some(conclusion.into()),
                updated_at: at.into(),
                html_url: "https://e.x/runs/1".into(),
                detail: Some("12% met".into()),
            }));
            run_light(&said, Some(8 * DAY), now())
        };
        let today = "2026-12-22T06:00:00Z";
        let says = "12% met, as of 6 hours ago".to_owned();
        assert_eq!(
            light("success", today),
            (Health::Green, says.clone(), false)
        );
        assert_eq!(
            light("neutral", today),
            (Health::Amber, says.clone(), false)
        );
        assert_eq!(light("failure", today), (Health::Red, says, false));
        let (old, _, missing) = light("success", "2026-12-10T06:00:00Z");
        assert_eq!((old, missing), (Health::Red, true));
    }

    #[test]
    fn a_late_report_is_red_for_missing_data_whatever_it_said() {
        let n = now();
        for said in ["success", "failure"] {
            let (light, why, missing) =
                run_light(&run(said, "2026-12-10T06:00:00Z"), Some(2 * DAY), n);
            assert_eq!(light, Health::Red);
            assert!(missing);
            assert_eq!(
                why,
                format!(
                    "no report for 12 days, longer than its schedule allows (over 2 days); the last one said {said}"
                )
            );
        }
        assert_eq!(word(Health::Red, true), "No report");
        assert_eq!(word(Health::Red, false), "Failing");
    }

    #[test]
    fn a_check_takes_its_worst_workflow_and_unreported_checks_are_red() {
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
                    row("Weekly CD", "Weekly", vec![wf("weekly-cd.yml")]),
                ],
            }],
        };
        assert_eq!(
            workflows(&health),
            ["nightly-coverage.yml", "push-main.yml", "weekly-cd.yml"]
        );
        let lookup = |file: &str| match file {
            "nightly-coverage.yml" => run("failure", "2026-12-22T03:00:00Z"),
            "weekly-cd.yml" => Lookup::Found(None),
            _ => run("success", "2026-12-22T11:00:00Z"),
        };
        let report = report(&health, &lookup, now());
        assert_eq!(report.generated_at, NOW);
        assert_eq!(report.overall, Health::Red);
        let [coverage, evals, weekly] = &report.checks[..] else {
            panic!("three checks");
        };
        assert_eq!(coverage.id, "code-coverage");
        assert_eq!(coverage.domain, "Quality");
        assert_eq!(coverage.light, Health::Red);
        assert!(!coverage.missing_data);
        assert_eq!(coverage.reason, "failed 9 hours ago");
        assert_eq!(coverage.red_means, "it broke");
        assert_eq!(coverage.source, SOURCE_REPORTS);
        assert_eq!(
            coverage.run_url.as_deref(),
            Some("https://e.x/runs/failure")
        );
        assert_eq!(
            coverage.finished_at.as_deref(),
            Some("2026-12-22T03:00:00Z")
        );
        assert_eq!(evals.light, Health::Red);
        assert!(evals.missing_data);
        assert_eq!(
            evals.reason,
            "no report: nothing reports this check to pane yet"
        );
        assert_eq!(evals.run_url, None);
        assert_eq!(weekly.light, Health::Red);
        assert!(weekly.missing_data);
        assert_eq!(counts(&report.checks), [0, 0, 1, 2, 0]);
    }

    #[test]
    fn a_failed_run_outranks_a_missing_report_in_one_check() {
        let health = RepoHealth {
            domain: vec![Domain {
                name: "Build".into(),
                summary: "s".into(),
                row: vec![row("Both", "Daily", vec![wf("a.yml"), wf("b.yml")])],
            }],
        };
        let lookup = |file: &str| match file {
            "a.yml" => Lookup::Found(None),
            _ => run("failure", "2026-12-22T11:00:00Z"),
        };
        let report = report(&health, &lookup, now());
        assert_eq!(report.checks[0].light, Health::Red);
        assert!(!report.checks[0].missing_data);
        assert_eq!(report.checks[0].reason, "failed 60 minutes ago");
    }

    #[test]
    fn a_service_gives_its_own_light_and_silence_is_red() {
        let mut row = row("Account deletions", "Hourly", vec![]);
        row.service = Some("account-service".into());
        let light = |said: Lookup| {
            let lookup = move |asked: &str| {
                assert_eq!(asked, "account-service");
                said.clone()
            };
            check_light("Data", &row, &lookup, now())
        };
        let well = light(Lookup::Answered {
            light: Health::Green,
            reason: "none are stuck".into(),
        });
        assert_eq!((well.light, well.missing_data), (Health::Green, false));
        assert_eq!(well.reason, "none are stuck");
        assert_eq!(well.source, SOURCE_SERVICE);
        assert_eq!((well.run_url, well.finished_at), (None, None));
        let silent = light(Lookup::NoAnswer("it answered 503".into()));
        assert_eq!((silent.light, silent.missing_data), (Health::Red, true));
        assert_eq!(silent.reason, "it answered 503");
    }

    #[test]
    fn a_job_report_gives_its_light_until_it_is_too_old() {
        let mut row = row("Threats: advisories", "Daily", vec![]);
        row.job = vec!["dependency-audit".into()];
        let light = |at: &str| {
            let said = Lookup::Reported {
                light: Health::Amber,
                reason: "1 of 9 packages has an advisory".into(),
                at: at.into(),
            };
            let lookup = move |asked: &str| {
                assert_eq!(asked, "dependency-audit");
                said.clone()
            };
            check_light("Threats", &row, &lookup, now())
        };
        let today = light("2026-12-22T10:30:03.123Z");
        assert_eq!((today.light, today.missing_data), (Health::Amber, false));
        assert_eq!(
            today.reason,
            "1 of 9 packages has an advisory, checked 89 minutes ago"
        );
        assert_eq!(today.source, SOURCE_JOB);
        assert_eq!(today.finished_at.as_deref(), Some("2026-12-22T10:30:03Z"));
        assert_eq!(today.run_url, None);
        let old = light("2026-12-19T10:30:03.123Z");
        assert_eq!((old.light, old.missing_data), (Health::Red, true));
        assert_eq!(
            old.reason,
            "no report for 3 days, longer than its schedule allows (over 2 days); the last one said 1 of 9 packages has an advisory"
        );
        let undated = light("");
        assert_eq!((undated.light, undated.missing_data), (Health::Red, true));
    }

    #[test]
    fn a_row_with_two_jobs_takes_the_worse_report() {
        let mut row = row("Free tiers", "Daily", vec![]);
        row.job = vec!["free-tier-usage".into(), "billing-check".into()];
        let light = |usage: (Health, &str), billing: (Health, &str)| {
            let said = |(light, at): (Health, &str)| Lookup::Reported {
                light,
                reason: format!("{light:?}"),
                at: at.into(),
            };
            let lookup = |asked: &str| match asked {
                "free-tier-usage" => said(usage),
                _ => said(billing),
            };
            check_light("Cost", &row, &lookup, now())
        };
        let today = "2026-12-22T10:30:03.123Z";
        let well = (Health::Green, today);
        assert_eq!(light(well, well).light, Health::Green);
        assert_eq!(light(well, (Health::Red, today)).light, Health::Red);
        assert_eq!(light((Health::Amber, today), well).light, Health::Amber);
        // One job that stopped is red, however well the other one is.
        let stopped = light(well, (Health::Green, "2026-12-19T10:30:03.123Z"));
        assert_eq!((stopped.light, stopped.missing_data), (Health::Red, true));
    }

    #[test]
    fn a_review_goes_yellow_then_red_as_it_gets_old() {
        let mut row = row("Google search audit", "Every 60 days", vec![]);
        let mut light = |last: &str| {
            row.review = Some(Review {
                last: last.into(),
                yellow_after_days: 60,
                red_after_days: 90,
            });
            let nothing = |_: &str| -> Lookup { panic!("asks nobody") };
            let c = check_light("Quality", &row, &nothing, now());
            assert_eq!(c.source, SOURCE_REVIEW);
            assert_eq!((c.run_url, c.finished_at), (None, None));
            (c.light, c.missing_data, c.reason)
        };
        // NOW is 2026-12-22: 0, 59, 60, 89 and 90 days after these.
        let says = |h, missing, why: &str| (h, missing, why.to_owned());
        assert_eq!(
            light("2026-12-22"),
            says(Health::Green, false, "last checked today (2026-12-22)")
        );
        assert_eq!(light("2026-10-24").0, Health::Green);
        assert_eq!(
            light("2026-10-23"),
            says(
                Health::Amber,
                false,
                "last checked 60 days ago (2026-10-23), red in 30 days"
            )
        );
        assert_eq!(
            light("2026-09-24"),
            says(
                Health::Amber,
                false,
                "last checked 89 days ago (2026-09-24), red in 1 day"
            )
        );
        assert_eq!(
            light("2026-09-23"),
            says(
                Health::Red,
                true,
                "overdue: last checked 90 days ago (2026-09-23), and it is due every 90 days"
            )
        );
        for bad in ["", "soon", "2027-12-22"] {
            let (light, missing, _) = light(bad);
            assert_eq!((light, missing), (Health::Red, true), "{bad}");
        }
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
        assert!(json.contains("\"light\":\"red\""), "{json}");
        assert!(json.contains("\"missing_data\":true"), "{json}");
        assert!(!json.contains("run_url"), "{json}");
        assert_eq!(serde_json::from_str::<Report>(&json)?, report);
        Ok(())
    }
}
