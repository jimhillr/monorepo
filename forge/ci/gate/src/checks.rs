//! Which of a commit's GitHub check runs count. The merger and the reviewer
//! both read checks through here, so they agree on what is green.
//!
//! Two CI runs can overlap on one commit (a pull request opened and marked
//! ready in the same second), and `concurrency: cancel-in-progress` cancels
//! one of them. What the cancelled run leaves behind stops counting only
//! once another run of the same check passes: a failure, or a cancelled
//! check nothing replaced, still blocks.

use std::collections::BTreeMap;

use serde_json::Value;

fn s<'a>(v: &'a Value, k: &str) -> Option<&'a str> {
    v.get(k).and_then(Value::as_str)
}

fn app(run: &Value) -> Option<&str> {
    run.get("app").and_then(|a| s(a, "slug"))
}

/// Deduplication key for a check run: `(app.slug, name)` when `name` is
/// present, or the run's array index when `name` is missing so unnamed
/// entries never hide each other.
#[derive(Eq, PartialEq, Ord, PartialOrd)]
enum CheckKey<'a> {
    Named(Option<&'a str>, &'a str),
    Unnamed(usize),
}

/// Ordering key so only the latest run of each check counts.
#[derive(Eq, PartialEq, Ord, PartialOrd)]
struct RunOrder<'a> {
    /// An unstarted pending run (`status != "completed"` and no `started_at`)
    /// sorts after already-started runs so a queued re-run cannot be hidden
    /// by an earlier completed run.
    unstarted_pending: bool,
    started_at: &'a str,
    id: u64,
    pending: bool,
    completed_at: &'a str,
    index: usize,
}

fn check_key(run: &Value, index: usize) -> CheckKey<'_> {
    match s(run, "name") {
        Some(name) => CheckKey::Named(app(run), name),
        None => CheckKey::Unnamed(index),
    }
}

fn run_order(run: &Value, index: usize) -> RunOrder<'_> {
    let started_at = s(run, "started_at").unwrap_or("");
    let pending = s(run, "status") != Some("completed");
    RunOrder {
        unstarted_pending: pending && started_at.is_empty(),
        started_at,
        id: run.get("id").and_then(Value::as_u64).unwrap_or(0),
        pending,
        completed_at: s(run, "completed_at").unwrap_or(""),
        index,
    }
}

/// Whether `name` is one expansion of `template`, a matrix job's name whose
/// `${{ … }}` GitHub never filled in: `ci / ci (forge)` is one of
/// `ci / ci (${{ matrix.project }})`. False for a name with no placeholder,
/// and for one that starts with it, which could match any check.
fn expands(template: &str, name: &str) -> bool {
    let Some((prefix, mut rest)) = template.split_once("${{") else {
        return false;
    };
    if prefix.trim().is_empty() || name.contains("${{") {
        return false;
    }
    let Some(mut left) = name.strip_prefix(prefix) else {
        return false;
    };
    loop {
        let Some((_, after)) = rest.split_once("}}") else {
            return false;
        };
        let Some((literal, next)) = after.split_once("${{") else {
            // The last placeholder: the rest of the name ends the same way.
            return left.strip_suffix(after).is_some_and(|v| !v.is_empty());
        };
        // Each placeholder stands for at least one character.
        let Some(first) = left.chars().next() else {
            return false;
        };
        let Some((_, l)) = left[first.len_utf8()..].split_once(literal) else {
            return false;
        };
        (left, rest) = (l, next);
    }
}

/// Whether `run` was cancelled and `other`, another run of the same check,
/// passed after that. A run cancelled before its matrix was read leaves one
/// check named with the placeholder; no later run has that name, so the
/// matrix's expanded jobs replace it.
fn replaced_by(run: &Value, other: &Value) -> bool {
    let (Some(name), Some(other_name)) = (s(run, "name"), s(other, "name")) else {
        return false;
    };
    let (Some(ended), Some(passed)) = (s(run, "completed_at"), s(other, "completed_at")) else {
        return false;
    };
    s(run, "status") == Some("completed")
        && s(run, "conclusion") == Some("cancelled")
        && s(other, "status") == Some("completed")
        && s(other, "conclusion") == Some("success")
        && app(run) == app(other)
        && (name == other_name || expands(name, other_name))
        // Both are UTC in one fixed format, so text order is time order.
        && !ended.is_empty()
        && ended < passed
}

/// The check runs that count: the latest run of each `(app.slug, name)`,
/// leaving out cancelled runs that a later pass replaced.
#[must_use]
pub fn latest_runs(list: &[Value]) -> Vec<&Value> {
    let mut latest: BTreeMap<CheckKey<'_>, (RunOrder<'_>, &Value)> = BTreeMap::new();
    for (index, run) in list.iter().enumerate() {
        if list.iter().any(|other| replaced_by(run, other)) {
            continue;
        }
        let key = check_key(run, index);
        let order = run_order(run, index);
        match latest.get_mut(&key) {
            Some(entry) if entry.0 < order => *entry = (order, run),
            Some(_) => {}
            None => {
                latest.insert(key, (order, run));
            }
        }
    }
    latest.into_values().map(|(_, run)| run).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const PLACEHOLDER: &str = "ci / ci (${{ matrix.project }})";

    /// A finished check: name, conclusion, and when it started and ended.
    fn run(name: &str, conclusion: &str, started: &str, ended: &str) -> Value {
        json!({
            "name": name, "status": "completed", "conclusion": conclusion,
            "started_at": started, "completed_at": ended,
            "app": {"slug": "github-actions"},
        })
    }

    fn counted(list: &[Value]) -> Vec<(&str, &str)> {
        latest_runs(list)
            .into_iter()
            .map(|r| (s(r, "name").unwrap(), s(r, "conclusion").unwrap_or("")))
            .collect()
    }

    const T0: &str = "2026-12-23T04:24:18Z";
    const CANCELLED: &str = "2026-12-23T04:24:23Z";
    const T2: &str = "2026-12-23T04:25:00Z";
    const T3: &str = "2026-12-23T04:27:40Z";

    #[test]
    fn expanded_jobs_replace_a_cancelled_placeholder() {
        let placeholder = run(PLACEHOLDER, "cancelled", CANCELLED, CANCELLED);
        let forge = run("ci / ci (forge)", "success", T2, T3);
        for list in [
            [placeholder.clone(), forge.clone()],
            [forge.clone(), placeholder.clone()],
        ] {
            assert_eq!(counted(&list), [("ci / ci (forge)", "success")]);
        }
        // One project passed and one failed: the failure still counts.
        let failed = run("ci / ci (chores)", "failure", T2, T3);
        assert_eq!(
            counted(&[placeholder, forge, failed]),
            [
                ("ci / ci (chores)", "failure"),
                ("ci / ci (forge)", "success")
            ]
        );
    }

    #[test]
    fn a_placeholder_nothing_replaced_still_counts() {
        let cancelled = run(PLACEHOLDER, "cancelled", CANCELLED, CANCELLED);
        let kept = |list: &[Value]| {
            counted(list)
                .iter()
                .any(|(n, c)| *n == PLACEHOLDER && *c != "success")
        };
        assert!(kept(std::slice::from_ref(&cancelled)));
        // Passed before the cancelled run ended: that run was the newer one.
        let earlier = run("ci / ci (forge)", "success", T0, T0);
        assert!(kept(&[cancelled.clone(), earlier]));
        // Not a pass, another job's matrix, or another app.
        for other in ["failure", "cancelled", "skipped"] {
            let other = run("ci / ci (forge)", other, T2, T3);
            assert!(kept(&[cancelled.clone(), other]));
        }
        let plan = run("plan (cloudflare)", "success", T2, T3);
        assert!(kept(&[cancelled.clone(), plan]));
        let mut fake = run("ci / ci (forge)", "success", T2, T3);
        fake["app"]["slug"] = json!("someone-else");
        assert!(kept(&[cancelled.clone(), fake]));
        // Only a cancelled placeholder is ever left out, and only when
        // GitHub says when it ended.
        let good = run("ci / ci (forge)", "success", T2, T3);
        let failed = run(PLACEHOLDER, "failure", CANCELLED, CANCELLED);
        assert!(kept(&[failed, good.clone()]));
        let mut undated = cancelled;
        undated["completed_at"] = Value::Null;
        assert!(kept(&[undated, good]));
    }

    #[test]
    fn a_cancelled_twin_that_started_later_yields_to_the_pass() {
        // Both runs began in the same second; the one that went on to pass
        // started its job first.
        let passed = run("PR checks", "success", T0, T3);
        let cancelled = run("PR checks", "cancelled", CANCELLED, CANCELLED);
        assert_eq!(
            counted(&[passed, cancelled.clone()]),
            [("PR checks", "success")]
        );
        // A later failure is not a cancel, so it still wins.
        let before = run("PR checks", "success", T0, T2);
        let failed = run("PR checks", "failure", T2, T3);
        assert_eq!(counted(&[before, failed]), [("PR checks", "failure")]);
        // Cancelled after the pass ended: nothing replaced it.
        let done = run("PR checks", "success", T0, T0);
        assert_eq!(counted(&[done, cancelled]), [("PR checks", "cancelled")]);
    }

    #[test]
    fn a_template_matches_only_its_own_expansions() {
        assert!(expands(PLACEHOLDER, "ci / ci (jimhillr/www)"));
        assert!(expands(
            "t (${{ matrix.os }}, ${{ matrix.v }})",
            "t (mac, 1)"
        ));
        for (template, name) in [
            (PLACEHOLDER, "ci / ci ()"),
            (PLACEHOLDER, "ci / plan"),
            (PLACEHOLDER, PLACEHOLDER),
            ("ci / ci (forge)", "ci / ci (forge)"),
            ("${{ matrix.name }}", "anything"),
            ("t (${{ matrix.os }}, ${{ matrix.v }})", "t (mac)"),
            ("t (${{ matrix.os", "t (mac"),
        ] {
            assert!(!expands(template, name), "{template} vs {name}");
        }
    }
}
