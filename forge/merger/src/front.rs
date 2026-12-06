//! Front of the line (forge plan 2026-12-merge-gate-roadmap.md, "Front of
//! the line"): a `merge-next` label moves a ready change ahead of every
//! other waiting change, but only when a human who holds a reviewer role in
//! `standards/reviewers.toml` added it. Pure, so `cargo test` checks it
//! natively; `coord_glue.rs` reads the label events.
//!
//! It never skips approval, checks or the gate's rules, and never
//! interrupts a landing that has started: it only reorders the changes
//! still waiting (`coord::State::next`).

use ci_gate::policy::Policy;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The label that marks a change for the front of the line, the name the
/// old GitLab merger used.
pub const LABEL: &str = "merge-next";

/// A front mark the gate accepted: who added the label, and when (RFC 3339,
/// as the forge reported it).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Front {
    pub login: String,
    pub at: String,
}

/// What the label on one pull request or MR means.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mark {
    /// No `merge-next` label, or no event says who added it.
    None,
    /// Added by a reviewer: the change goes to the front.
    Front(Front),
    /// Added by someone who holds no reviewer role (an agent, a bot, a
    /// collaborator): ignored, and told once.
    Refused { login: String },
}

/// Whether `login` on `host` (`github` or `gitlab`) is a human named in
/// some grant of `standards/reviewers.toml`. Machines never are, and the
/// catch-all `collaborators` member doesn't count: moving the line is
/// Jim's control, not every contributor's.
#[must_use]
pub fn is_reviewer(policy: &Policy, host: &str, login: &str) -> bool {
    !policy.is_machine(login)
        && policy
            .people
            .iter()
            .filter(|(_, logins)| logins.get(host).is_some_and(|l| l == login))
            .any(|(person, _)| {
                policy
                    .grants
                    .iter()
                    .any(|g| g.members.iter().any(|m| m == person))
            })
}

/// One label change, in the shape both forges reduce to: (added, label,
/// login, at).
type LabelEvent<'a> = (bool, &'a str, &'a str, &'a str);

fn s<'a>(v: &'a Value, path: &str) -> &'a str {
    v.pointer(path).and_then(Value::as_str).unwrap_or("")
}

/// GitHub's issue events (`issues/{n}/events`): `labeled` and `unlabeled`.
fn github_events(events: &[Value]) -> Vec<LabelEvent<'_>> {
    events
        .iter()
        .filter_map(|e| {
            let added = match s(e, "/event") {
                "labeled" => true,
                "unlabeled" => false,
                _ => return None,
            };
            Some((
                added,
                s(e, "/label/name"),
                s(e, "/actor/login"),
                s(e, "/created_at"),
            ))
        })
        .collect()
}

/// GitLab's `resource_label_events`: action `add` and `remove`.
fn gitlab_events(events: &[Value]) -> Vec<LabelEvent<'_>> {
    events
        .iter()
        .filter_map(|e| {
            let added = match s(e, "/action") {
                "add" => true,
                "remove" => false,
                _ => return None,
            };
            Some((
                added,
                s(e, "/label/name"),
                s(e, "/user/username"),
                s(e, "/created_at"),
            ))
        })
        .collect()
}

/// The mark on a change from its label events (any order). The label's
/// latest `add` decides, unless a later `remove` took it off.
#[must_use]
pub fn mark(policy: &Policy, host: &str, events: &[Value]) -> Mark {
    let mut list = if host == "gitlab" {
        gitlab_events(events)
    } else {
        github_events(events)
    };
    list.retain(|(_, label, _, _)| *label == LABEL);
    list.sort_by_key(|(_, _, _, at)| ci_gate::policy::parse_time(at).unwrap_or(0));
    match list.last() {
        Some((true, _, login, at)) if is_reviewer(policy, host, login) => Mark::Front(Front {
            login: (*login).to_string(),
            at: (*at).to_string(),
        }),
        Some((true, _, login, _)) => Mark::Refused {
            login: (*login).to_string(),
        },
        _ => Mark::None,
    }
}

/// Whether a pull request or MR from a list read carries the label: names
/// (GitLab) or objects with a `name` (GitHub).
#[must_use]
pub fn labelled(item: &Value) -> bool {
    item.get("labels")
        .and_then(Value::as_array)
        .is_some_and(|ls| {
            ls.iter().any(|l| {
                l.as_str().or_else(|| l.get("name").and_then(Value::as_str)) == Some(LABEL)
            })
        })
}

/// What a pull request or MR is told, once, when someone without a
/// reviewer role labels it.
#[must_use]
pub fn refusal_note(login: &str) -> String {
    format!(
        "**The `{LABEL}` label on this change is ignored.**\n\n\
         It was added by `{login}`, who holds no reviewer role in \
         standards/reviewers.toml. Only a reviewer (Jim today) can move a \
         change to the front of the gate's line. It still lands in its turn \
         once approved and green.\n\n\
         ---\n_Generated by the jimhillr-gate coordinator_"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn policy() -> Policy {
        Policy::parse(
            r#"
never = ["jimhillr-agt", "jimhillr-reviewer"]
[people.jim]
github = "jimhillr"
gitlab = "jim.hill.r"
[people.pat]
github = "pat"
[planes.dev]
root = true
projects = ["forge"]
[[grants]]
role = "change-reviewer"
members = ["jim", "collaborators"]
scope = "repo"
"#,
        )
        .unwrap()
    }

    fn gh(event: &str, label: &str, who: &str, at: &str) -> Value {
        json!({"event": event, "label": {"name": label}, "actor": {"login": who}, "created_at": at})
    }

    #[test]
    fn only_a_named_human_reviewer_counts() {
        let p = policy();
        assert!(is_reviewer(&p, "github", "jimhillr"));
        assert!(is_reviewer(&p, "gitlab", "jim.hill.r"));
        assert!(!is_reviewer(&p, "github", "jim.hill.r"));
        // In no grant, or only a collaborator.
        assert!(!is_reviewer(&p, "github", "pat"));
        assert!(!is_reviewer(&p, "github", "someone"));
        assert!(!is_reviewer(&p, "github", "jimhillr-agt"));
        assert!(!is_reviewer(&p, "github", "jimhillr-agt-app[bot]"));
    }

    #[test]
    fn jims_label_puts_the_change_in_front() {
        let events = [
            gh(
                "labeled",
                "docs",
                "jimhillr-agt-app[bot]",
                "2026-12-06T10:00:00Z",
            ),
            gh("labeled", LABEL, "jimhillr", "2026-12-06T11:00:00Z"),
            gh("commented", "", "x", "2026-12-06T12:00:00Z"),
        ];
        assert_eq!(
            mark(&policy(), "github", &events),
            Mark::Front(Front {
                login: "jimhillr".into(),
                at: "2026-12-06T11:00:00Z".into()
            })
        );
    }

    #[test]
    fn an_agents_label_is_refused() {
        let events = [gh(
            "labeled",
            LABEL,
            "jimhillr-agt-app[bot]",
            "2026-12-06T11:00:00Z",
        )];
        assert_eq!(
            mark(&policy(), "github", &events),
            Mark::Refused {
                login: "jimhillr-agt-app[bot]".into()
            }
        );
    }

    #[test]
    fn the_latest_add_decides_and_a_removal_clears_it() {
        let p = policy();
        // Jim added it, someone took it off, an agent put it back.
        let events = [
            gh("labeled", LABEL, "jimhillr-agt", "2026-12-06T13:00:00Z"),
            gh("labeled", LABEL, "jimhillr", "2026-12-06T11:00:00Z"),
            gh("unlabeled", LABEL, "jimhillr", "2026-12-06T12:00:00Z"),
        ];
        assert!(matches!(mark(&p, "github", &events), Mark::Refused { .. }));
        assert_eq!(mark(&p, "github", &events[1..]), Mark::None);
        assert_eq!(mark(&p, "github", &[]), Mark::None);
    }

    #[test]
    fn gitlab_label_events_read_the_same() {
        let events = [json!({
            "action": "add",
            "label": {"name": LABEL},
            "user": {"username": "jim.hill.r"},
            "created_at": "2026-12-06T11:00:00.123Z"
        })];
        assert!(matches!(mark(&policy(), "gitlab", &events), Mark::Front(_)));
    }

    #[test]
    fn labels_are_read_from_either_list_shape() {
        assert!(labelled(&json!({"labels": [{"name": LABEL}]})));
        assert!(labelled(&json!({"labels": ["docs", LABEL]})));
        assert!(!labelled(&json!({"labels": [{"name": "docs"}]})));
        assert!(!labelled(&json!({})));
    }
}
