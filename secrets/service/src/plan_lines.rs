//! `GET /runs/<id>/plan`: what each infra plan of a run changes, so an
//! agent can tell Jim what an approval is for. The plan job's log holds the
//! whole plan, values included, so only the `plan-summary: ` lines that
//! `infra guard` prints (infra/plan_rules/src/summary.rs) leave the Worker, and
//! only when they read as exactly a resource address, known actions and
//! attribute names. Anything else on such a line drops the line and is
//! counted, never quoted.
//!
//! Pure: the calls are made in `glue_runs`.

use serde::{Deserialize, Serialize};

use crate::runs::{Job, strip_timestamp};

/// The start of a summary line, as `infra/plan_rules/src/summary.rs` prints it.
pub const PREFIX: &str = "plan-summary: ";
/// The most plan jobs whose logs one call reads.
pub const MAX_PLAN_JOBS: usize = 6;
/// The longest address or attribute name served.
const MAX_NAME: usize = 200;

/// One resource a plan changes: names only.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Planned {
    pub address: String,
    pub actions: Vec<String>,
    /// One inside a block is `block.attribute`.
    pub attributes: Vec<String>,
    /// An update that only sets again what the plan's credential can't read
    /// (infra/plan_rules/src/hidden.rs).
    pub unread: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Count {
    resources: usize,
}

/// What one plan job's log says.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Summary {
    /// Whether the summary is whole: its count line is there and matches
    /// the resources listed. When false, don't read "no resources" as "no
    /// changes".
    pub complete: bool,
    pub resources: Vec<Planned>,
    /// Summary lines dropped because they weren't names only.
    pub dropped: usize,
}

/// The infra stack a job plans: `auth0` for `plan (auth0)`.
pub fn stack(job: &str) -> Option<&str> {
    job.strip_prefix("plan (")?
        .strip_suffix(')')
        .filter(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_'))
}

/// The jobs whose logs a `/plan` call reads: finished plan jobs, at most
/// [`MAX_PLAN_JOBS`].
pub fn plan_jobs(jobs: &[Job]) -> Vec<&Job> {
    jobs.iter()
        .filter(|j| stack(&j.name).is_some() && j.status == "completed")
        .filter(|j| j.conclusion.as_deref() != Some("skipped"))
        .take(MAX_PLAN_JOBS)
        .collect()
}

/// The summary in a plan job's log, and nothing else from it.
pub fn read(log: &str) -> Summary {
    let mut summary = Summary::default();
    let mut count = None;
    for line in log.lines() {
        let Some(json) = strip_timestamp(line).strip_prefix(PREFIX) else {
            continue;
        };
        if let Ok(end) = serde_json::from_str::<Count>(json) {
            count = Some(end.resources);
        } else {
            match serde_json::from_str::<Planned>(json) {
                Ok(planned) if names_only(&planned) => summary.resources.push(planned),
                _ => summary.dropped += 1,
            }
        }
    }
    summary.complete = summary.dropped == 0 && count == Some(summary.resources.len());
    summary
}

fn names_only(planned: &Planned) -> bool {
    is_address(&planned.address)
        && !planned.actions.is_empty()
        && planned
            .actions
            .iter()
            .all(|a| matches!(a.as_str(), "create" | "update" | "delete" | "forget"))
        && planned.attributes.iter().all(|a| a.split('.').all(is_name))
}

/// `type.name`, optionally under `module.<name>` and with a numeric index.
/// A quoted `for_each` key is free text, so it isn't served.
fn is_address(address: &str) -> bool {
    let bare = match address.split_once('[') {
        None => address,
        Some((bare, index)) => match index.strip_suffix(']') {
            Some(n) if !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()) => bare,
            _ => return false,
        },
    };
    address.len() <= MAX_NAME && bare.contains('.') && bare.split('.').all(is_name)
}

fn is_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= MAX_NAME
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOG: &str = "\
2026-12-24T02:00:00.1234567Z   ~ client_secret = \"hunter2\"
2026-12-24T02:00:00.1234567Z plan-summary: {\"address\":\"auth0_form.verify_email\",\"actions\":[\"update\"],\"attributes\":[\"nodes\"],\"unread\":false}
2026-12-24T02:00:00.1234567Z plan-summary: {\"resources\":1}
2026-12-24T02:00:01.1234567Z guards pass
";

    #[test]
    fn serves_the_summary_and_nothing_else() {
        let got = read(LOG);
        assert!(got.complete);
        assert_eq!(
            got.resources,
            [Planned {
                address: "auth0_form.verify_email".into(),
                actions: vec!["update".into()],
                attributes: vec!["nodes".into()],
                unread: false,
            }]
        );
        assert!(!format!("{got:?}").contains("hunter2"));
    }

    /// What `infra guard` prints: infra's own test holds it to this file, so
    /// a line it changes can't be dropped here unnoticed (PR 2064).
    #[test]
    fn reads_the_lines_infra_prints() {
        let got = read(include_str!("../tests/fixtures/plan-summary.txt"));
        assert!(got.complete, "{got:?}");
        assert_eq!(got.resources[0].attributes, ["block.inner", "secret"]);
    }

    #[test]
    fn a_line_that_is_not_names_only_is_dropped() {
        for bad in [
            r#"{"address":"a.b","actions":["update"],"attributes":["x"],"unread":false,"value":"hunter2"}"#,
            r#"{"address":"a.b","actions":["hunter2"],"attributes":[],"unread":false}"#,
            r#"{"address":"a.b","actions":[],"attributes":[],"unread":false}"#,
            r#"{"address":"a.b","actions":["update"],"attributes":["x = hunter2"],"unread":false}"#,
            r#"{"address":"a.b[\"hunter2\"]","actions":["update"],"attributes":[],"unread":false}"#,
            r#"{"address":"hunter2","actions":["update"],"attributes":[],"unread":false}"#,
            r#"{"address":"a.b","actions":["update"],"attributes":["x..y"],"unread":false}"#,
            r#"{"address":"a.b","actions":["update"],"attributes":["x"],"unread":"hunter2"}"#,
            "hunter2",
        ] {
            let got = read(&format!("{PREFIX}{bad}\n{PREFIX}{{\"resources\":1}}\n"));
            assert_eq!(got.dropped, 1, "{bad}");
            assert!(!got.complete, "{bad}");
            assert_eq!(got.resources, []);
            assert!(!format!("{got:?}").contains("hunter2"), "{bad}");
        }
    }

    #[test]
    fn no_summary_is_not_no_changes() {
        assert!(!read("plan failed\n").complete);
        assert!(!read(&format!("{PREFIX}{{\"resources\":2}}\n")).complete);
        assert!(read(&format!("{PREFIX}{{\"resources\":0}}\n")).complete);
    }

    #[test]
    fn indexed_and_module_addresses_are_names() {
        assert!(is_address("module.x.a_b.c-d[3]"));
        assert!(!is_address("a.b[]"));
        assert!(!is_address("a..b"));
    }

    #[test]
    fn reads_finished_plan_jobs_only() {
        let job = |name: &str, status: &str, conclusion: Option<&str>| Job {
            id: 1,
            name: name.into(),
            status: status.into(),
            conclusion: conclusion.map(Into::into),
            url: String::new(),
            failed_steps: Vec::new(),
        };
        let jobs = [
            job("plan (auth0)", "completed", Some("success")),
            job("plan (github)", "completed", Some("failure")),
            job("plan (cloudflare)", "in_progress", None),
            job("plan (x)", "completed", Some("skipped")),
            job("apply credentials (auth0)", "completed", Some("success")),
        ];
        let names: Vec<&str> = plan_jobs(&jobs)
            .iter()
            .filter_map(|j| stack(&j.name))
            .collect();
        assert_eq!(names, ["auth0", "github"]);
    }
}
