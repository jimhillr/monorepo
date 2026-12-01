//! The gate's verdict on one change: which roles it needs, which approvals
//! count, and whether it may merge.
//!
//! An approval counts only for the exact head commit. A reviewer's latest
//! approve or unapprove event wins, and it must come after the head commit
//! reached the change, so a push after an approval needs a fresh one.

use std::collections::BTreeSet;

use serde::Serialize;

use crate::reviewers::Reviewers;

/// One approve or unapprove event on a change, from the host.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    pub login: String,
    pub approve: bool,
    /// Milliseconds since the Unix epoch.
    pub at: i64,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Ignored {
    pub login: String,
    pub reason: String,
}

/// What `/v1/approved/<project>/<sha>` answers.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Verdict {
    pub approved: bool,
    pub project: String,
    pub sha: String,
    pub change: u64,
    pub required_roles: Vec<String>,
    pub missing_roles: Vec<String>,
    /// Reviewers whose approval of this exact commit counted.
    pub counted: Vec<String>,
    pub ignored: Vec<Ignored>,
    pub reason: String,
}

pub struct Change<'a> {
    pub host_kind: &'a str,
    pub project: &'a str,
    pub number: u64,
    pub sha: &'a str,
    /// When `sha` became the change's head, in Unix milliseconds. `None`
    /// means the host never showed this commit as the head.
    pub head_at: Option<i64>,
    pub paths: &'a [String],
    pub events: &'a [Event],
}

pub fn verdict(rev: &Reviewers, c: &Change<'_>) -> Verdict {
    let required = rev.required_roles(c.paths);
    let mut ignored = vec![];
    let mut counted = vec![];
    let mut have: BTreeSet<String> = BTreeSet::new();

    // Each login's latest event wins.
    let mut logins: Vec<&str> = c.events.iter().map(|e| e.login.as_str()).collect();
    logins.sort_unstable();
    logins.dedup();
    for login in logins {
        let Some(last) = c
            .events
            .iter()
            .filter(|e| e.login == login)
            .max_by_key(|e| e.at)
        else {
            continue;
        };
        if !last.approve {
            continue;
        }
        let Some(reviewer) = rev.reviewer(c.host_kind, login) else {
            let reason = if rev.is_never(login) {
                "a machine account never counts"
            } else {
                "not a reviewer in reviewers.toml"
            };
            ignored.push(Ignored {
                login: login.into(),
                reason: reason.into(),
            });
            continue;
        };
        match c.head_at {
            Some(head_at) if last.at > head_at => {}
            _ => {
                ignored.push(Ignored {
                    login: login.into(),
                    reason: "approved an earlier commit; approve again".into(),
                });
                continue;
            }
        }
        counted.push(reviewer.name.clone());
        have.extend(reviewer.roles.iter().cloned());
    }

    let missing: Vec<String> = required.difference(&have).cloned().collect();
    let approved = c.head_at.is_some() && missing.is_empty();
    let reason = if c.head_at.is_none() {
        "this commit is not the head of the change".to_string()
    } else if approved {
        format!("approved by {}", counted.join(", "))
    } else {
        format!("needs approval for {}", missing.join(", "))
    };
    Verdict {
        approved,
        project: c.project.into(),
        sha: c.sha.into(),
        change: c.number,
        required_roles: required.into_iter().collect(),
        missing_roles: missing,
        counted,
        ignored,
        reason,
    }
}

/// A verdict for a commit the gate knows nothing about. It fails closed.
pub fn unknown(project: &str, sha: &str, why: &str) -> Verdict {
    Verdict {
        approved: false,
        project: project.into(),
        sha: sha.into(),
        change: 0,
        required_roles: vec![],
        missing_roles: vec![],
        counted: vec![],
        ignored: vec![],
        reason: why.into(),
    }
}

/// Parse GitLab's `2026-11-28T17:25:06.741Z` (or with an offset) into Unix
/// milliseconds.
pub fn parse_time(s: &str) -> Option<i64> {
    let b = s.as_bytes();
    let num = |r: std::ops::Range<usize>| -> Option<i64> { s.get(r)?.parse().ok() };
    if b.len() < 19 || b[4] != b'-' || b[10] != b'T' {
        return None;
    }
    let (y, mo, d) = (num(0..4)?, num(5..7)?, num(8..10)?);
    let (h, mi, se) = (num(11..13)?, num(14..16)?, num(17..19)?);
    let mut i = 19;
    let mut ms = 0i64;
    if b.get(i) == Some(&b'.') {
        i += 1;
        let start = i;
        while b.get(i).is_some_and(u8::is_ascii_digit) {
            i += 1;
        }
        let frac = s.get(start..i)?;
        let first3 = format!("{frac:0<3}");
        ms = first3.get(..3)?.parse().ok()?;
    }
    let offset_min = match b.get(i) {
        Some(b'Z') | None => 0,
        Some(&c @ (b'+' | b'-')) => {
            let oh = num(i + 1..i + 3)?;
            let om = num(i + 4..i + 6)?;
            let m = oh * 60 + om;
            if c == b'+' { m } else { -m }
        }
        _ => return None,
    };
    // Days from civil (Howard Hinnant's algorithm).
    let y2 = if mo <= 2 { y - 1 } else { y };
    let era = y2.div_euclid(400);
    let yoe = y2 - era * 400;
    let mp = (mo + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    Some(((days * 86_400 + h * 3600 + mi * 60 + se - offset_min * 60) * 1000) + ms)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ev(login: &str, approve: bool, at: i64) -> Event {
        Event {
            login: login.into(),
            approve,
            at,
        }
    }

    fn run(paths: &[&str], events: &[Event], head_at: Option<i64>) -> Verdict {
        let rev = Reviewers::builtin().expect("parses");
        let paths: Vec<String> = paths.iter().map(|p| (*p).to_string()).collect();
        verdict(
            &rev,
            &Change {
                host_kind: "gitlab",
                project: "jim.hill.r/forge-sandbox",
                number: 7,
                sha: "abc",
                head_at,
                paths: &paths,
                events,
            },
        )
    }

    #[test]
    fn no_approval_fails_closed() {
        let v = run(&["docs/x.md"], &[], Some(10));
        assert!(!v.approved);
        assert_eq!(v.missing_roles, vec!["product-reviewer"]);
    }

    #[test]
    fn jim_after_the_push_approves_a_protected_path() {
        let v = run(&["infra/main.tf"], &[ev("jim.hill.r", true, 20)], Some(10));
        assert!(v.approved, "{v:?}");
        assert_eq!(v.counted, vec!["Jim"]);
    }

    #[test]
    fn an_approval_before_the_push_does_not_count() {
        let v = run(&["infra/main.tf"], &[ev("jim.hill.r", true, 5)], Some(10));
        assert!(!v.approved);
        assert_eq!(
            v.ignored[0].reason,
            "approved an earlier commit; approve again"
        );
    }

    #[test]
    fn the_agent_and_strangers_never_count() {
        let v = run(
            &["infra/main.tf"],
            &[
                ev("project_89596302_bot_x", true, 20),
                ev("someone", true, 20),
            ],
            Some(10),
        );
        assert!(!v.approved);
        assert_eq!(v.ignored.len(), 2);
        assert!(v.missing_roles.contains(&"credential-reviewer".to_string()));
    }

    #[test]
    fn an_unapprove_after_the_approve_wins() {
        let v = run(
            &["docs/x.md"],
            &[ev("jim.hill.r", true, 20), ev("jim.hill.r", false, 30)],
            Some(10),
        );
        assert!(!v.approved);
    }

    #[test]
    fn a_commit_that_was_never_the_head_fails() {
        let v = run(&["docs/x.md"], &[ev("jim.hill.r", true, 20)], None);
        assert!(!v.approved);
    }

    #[test]
    fn parses_gitlab_times() {
        assert_eq!(parse_time("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(parse_time("1970-01-01T00:00:01.5Z"), Some(1500));
        let a = parse_time("2026-11-28T17:25:06.741Z").expect("parses");
        let b = parse_time("2026-11-28T18:25:06.741+01:00").expect("parses");
        assert_eq!(a, b);
        assert_eq!(a, 1_795_886_706_741);
        assert_eq!(parse_time("nope"), None);
    }
}
