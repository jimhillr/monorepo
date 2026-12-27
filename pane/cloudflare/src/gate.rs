//! `GET /api/github/ready`: the open pull requests whose checks passed and
//! that no person approved yet, by the merge gate's own record. pane asks the
//! gate instead of GitHub's search, so Approve lists exactly what one
//! approval would land: GitHub's `review:required` finds nothing in a
//! repository whose `main` is guarded by our gate and not by GitHub's rules.

use pane_model::queue::Green;
use serde::Deserialize;

/// The part of the gate's state (`forge/merger/src/coord.rs`) pane reads.
#[derive(Deserialize)]
struct State {
    queue: Vec<Change>,
}

#[derive(Deserialize)]
struct Change {
    seen: Seen,
}

#[derive(Deserialize)]
struct Seen {
    github: Option<Pull>,
}

#[derive(Deserialize)]
struct Pull {
    reference: String,
    head_sha: String,
    checks_ok: bool,
    approvals: Vec<serde::de::IgnoredAny>,
}

/// The pull requests in the gate's state that are green on their head and
/// have no approval on it. Nothing else of the state leaves the Worker.
///
/// # Errors
///
/// When the answer isn't the gate's state.
pub fn ready(state: &str) -> Result<Vec<Green>, String> {
    let state: State =
        serde_json::from_str(state).map_err(|e| format!("the merge gate's answer: {e}"))?;
    Ok(state
        .queue
        .into_iter()
        .filter_map(|c| c.seen.github)
        .filter(|p| p.checks_ok && p.approvals.is_empty())
        .filter_map(|p| {
            Some(Green {
                number: p.reference.strip_prefix('#')?.parse().ok()?,
                head: p.head_sha,
            })
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The gate's real records from 2026-12-26 23:30 UTC: four pull requests
    /// Approve left out, one already approved (#1752) and one not green (#2024).
    #[test]
    fn the_gate_says_which_pull_requests_wait_for_jim() -> Result<(), String> {
        let found = ready(include_str!("../tests/fixtures/gate_state.json"))?;
        let mut numbers: Vec<u64> = found.iter().map(|g| g.number).collect();
        numbers.sort_unstable();
        assert_eq!(numbers, [2270, 2284, 2285, 2292]);
        assert!(found.iter().all(|g| g.head.len() == 40));
        assert!(ready(r#"{"error":"no"}"#).is_err());
        Ok(())
    }
}
