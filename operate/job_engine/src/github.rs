//! Pure GitHub maintenance planners for `operate/job_engine` (Phase 3):
//!
//! - `github-prune-caches` (replaces `.github/workflows/all-prune-actions-storage.yml`):
//!   drops superseded `v0-rust-*` caches per `(ref, family)`, any cache idle for
//!   more than `cache_idle_days`, and non-expired `smoke-*` artifacts older than
//!   `smoke_keep_days`.
//! - `github-delete-branches` (replaces `.github/workflows/all-delete-branches.yml`):
//!   drops stale closed-PR branches while strictly protecting the default branch,
//!   `evals-results`, `claims`, and any branch with an open pull request.

use std::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;

/// Protected branches that are never deleted under any circumstance.
pub const PROTECTED_BRANCHES: &[&str] = &["evals-results", "claims"];

/// Default idle threshold for GitHub Actions caches (days).
pub const DEFAULT_CACHE_IDLE_DAYS: i64 = 3;

/// Default retention for `smoke-*` artifacts (days).
pub const DEFAULT_SMOKE_KEEP_DAYS: i64 = 2;

/// Default age threshold for closed-PR branch cleanup (days).
pub const DEFAULT_CLOSED_PR_DAYS: i64 = 7;

/// One entry from `GET /repos/{owner}/{repo}/actions/caches`.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct ActionsCache {
    pub id: u64,
    pub key: String,
    #[serde(rename = "ref")]
    pub git_ref: String,
    pub created_at: String,
    pub last_accessed_at: String,
    #[serde(default)]
    pub size_in_bytes: u64,
}

/// One entry from `GET /repos/{owner}/{repo}/actions/artifacts`.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct ActionsArtifact {
    pub id: u64,
    pub name: String,
    pub created_at: String,
    #[serde(default)]
    pub size_in_bytes: u64,
    #[serde(default)]
    pub expired: bool,
}

/// Planned cache & artifact deletions.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PrunePlan {
    pub cache_ids: Vec<u64>,
    pub artifact_ids: Vec<u64>,
    pub reclaim_bytes: u64,
}

/// Parses an RFC 3339 UTC timestamp (`YYYY-MM-DDTHH:MM:SSZ` or with fractional
/// seconds) into Unix seconds without external crates.
#[must_use]
pub fn parse_iso8601_secs(ts: &str) -> Option<i64> {
    let ts = ts.trim().strip_suffix('Z')?;
    let (date, time_raw) = ts.split_once('T')?;
    let time = time_raw.split('.').next()?;
    let mut d = date.split('-');
    let year: i64 = d.next()?.parse().ok()?;
    let month: u8 = d.next()?.parse().ok()?;
    let day: u8 = d.next()?.parse().ok()?;
    if d.next().is_some() || !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    let mut t = time.split(':');
    let hour: u8 = t.next()?.parse().ok()?;
    let minute: u8 = t.next()?.parse().ok()?;
    let second: u8 = t.next()?.parse().ok()?;
    if t.next().is_some() || hour > 23 || minute > 59 || second > 59 {
        return None;
    }
    let y = year - i64::from(month <= 2);
    let era = y.div_euclid(400);
    let year_of_era = y - era * 400;
    let m = i64::from(month);
    let day_of_year = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + i64::from(day) - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    let days = era * 146_097 + day_of_era - 719_468;
    Some(days * 86_400 + i64::from(hour) * 3600 + i64::from(minute) * 60 + i64::from(second))
}

/// Returns the `v0-rust-*` cache family (the key without its trailing
/// environment and lockfile hashes), matching `all-prune-actions-storage.yml`.
#[must_use]
pub fn rust_cache_family(key: &str) -> Option<String> {
    if !key.starts_with("v0-rust-") {
        return None;
    }
    let parts: Vec<&str> = key.split('-').collect();
    if parts.len() <= 2 {
        return None;
    }
    Some(parts[..parts.len() - 2].join("-"))
}

/// Computes which GitHub Actions caches and `smoke-*` artifacts should be
/// deleted at `now_s`.
#[must_use]
pub fn plan_storage_prune(
    caches: &[ActionsCache],
    artifacts: &[ActionsArtifact],
    now_s: i64,
    cache_idle_days: i64,
    smoke_keep_days: i64,
) -> PrunePlan {
    let mut drop_caches: BTreeMap<u64, u64> = BTreeMap::new();

    // 1. Group v0-rust-* caches by (ref, family) and drop all but the newest.
    let mut by_family: BTreeMap<(&str, String), Vec<&ActionsCache>> = BTreeMap::new();
    for c in caches {
        if let Some(family) = rust_cache_family(&c.key) {
            by_family
                .entry((c.git_ref.as_str(), family))
                .or_default()
                .push(c);
        }
    }
    for mut group in by_family.into_values() {
        group.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        for stale in group.into_iter().skip(1) {
            drop_caches.insert(stale.id, stale.size_in_bytes);
        }
    }

    // 2. Drop any cache not accessed within `cache_idle_days`.
    let idle_cutoff = now_s - cache_idle_days * 86_400;
    for c in caches {
        if let Some(last) = parse_iso8601_secs(&c.last_accessed_at)
            && last < idle_cutoff
        {
            drop_caches.insert(c.id, c.size_in_bytes);
        }
    }

    // 3. Drop non-expired `smoke-*` artifacts older than `smoke_keep_days`.
    let smoke_cutoff = now_s - smoke_keep_days * 86_400;
    let mut drop_artifacts: BTreeMap<u64, u64> = BTreeMap::new();
    for a in artifacts {
        if a.expired || !a.name.starts_with("smoke-") {
            continue;
        }
        if let Some(created) = parse_iso8601_secs(&a.created_at)
            && created < smoke_cutoff
        {
            drop_artifacts.insert(a.id, a.size_in_bytes);
        }
    }

    let reclaim_bytes = drop_caches.values().sum::<u64>() + drop_artifacts.values().sum::<u64>();
    PrunePlan {
        cache_ids: drop_caches.into_keys().collect(),
        artifact_ids: drop_artifacts.into_keys().collect(),
        reclaim_bytes,
    }
}

/// Filters candidate branch names down to those safe to delete, enforcing the
/// same safety rules as `all-delete-branches.yml`.
#[must_use]
pub fn plan_branch_deletes(
    candidates: &[String],
    open_pr_heads: &BTreeSet<String>,
    default_branch: &str,
) -> Vec<String> {
    let mut out = BTreeSet::new();
    for branch in candidates {
        let name = branch.trim();
        if name.is_empty()
            || name == default_branch
            || PROTECTED_BRANCHES.contains(&name)
            || open_pr_heads.contains(name)
        {
            continue;
        }
        out.insert(name.to_string());
    }
    out.into_iter().collect()
}

/// Minimal percent-encoding for Git branch ref path segments (`/` preserved).
#[must_use]
pub fn encode_ref_path(branch: &str) -> String {
    let mut out = String::with_capacity(branch.len());
    for b in branch.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' | b'/' => {
                out.push(char::from(b));
            }
            _ => {
                out.push_str(&format!("%{b:02X}"));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_iso8601_with_and_without_fractional_seconds() {
        let a = parse_iso8601_secs("2026-12-17T06:30:00Z").unwrap();
        let b = parse_iso8601_secs("2026-12-17T06:30:00.123456Z").unwrap();
        assert_eq!(a, b);
        assert_eq!(parse_iso8601_secs("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(parse_iso8601_secs("not-a-date"), None);
    }

    #[test]
    fn prunes_superseded_rust_caches_idle_caches_and_old_smoke_artifacts() {
        let now = parse_iso8601_secs("2026-12-17T06:30:00Z").unwrap();
        let caches = vec![
            ActionsCache {
                id: 1,
                key: "v0-rust-chores-linux-env1-lock1".into(),
                git_ref: "refs/heads/main".into(),
                created_at: "2026-12-16T01:00:00Z".into(),
                last_accessed_at: "2026-12-17T01:00:00Z".into(),
                size_in_bytes: 100,
            },
            ActionsCache {
                id: 2,
                key: "v0-rust-chores-linux-env2-lock2".into(),
                git_ref: "refs/heads/main".into(),
                created_at: "2026-12-17T02:00:00Z".into(),
                last_accessed_at: "2026-12-17T02:00:00Z".into(),
                size_in_bytes: 200,
            },
            ActionsCache {
                id: 3,
                key: "v0-rust-chores-linux-env1-lock1".into(),
                git_ref: "refs/pull/42/merge".into(),
                created_at: "2026-12-16T01:00:00Z".into(),
                last_accessed_at: "2026-12-17T01:00:00Z".into(),
                size_in_bytes: 150,
            },
            ActionsCache {
                id: 4,
                key: "other-cache".into(),
                git_ref: "refs/heads/main".into(),
                created_at: "2026-12-10T00:00:00Z".into(),
                last_accessed_at: "2026-12-12T00:00:00Z".into(),
                size_in_bytes: 300,
            },
        ];
        let artifacts = vec![
            ActionsArtifact {
                id: 10,
                name: "smoke-bear-down".into(),
                created_at: "2026-12-14T00:00:00Z".into(),
                size_in_bytes: 500,
                expired: false,
            },
            ActionsArtifact {
                id: 11,
                name: "smoke-fresh".into(),
                created_at: "2026-12-16T12:00:00Z".into(),
                size_in_bytes: 500,
                expired: false,
            },
            ActionsArtifact {
                id: 12,
                name: "coverage-report".into(),
                created_at: "2026-12-10T00:00:00Z".into(),
                size_in_bytes: 500,
                expired: false,
            },
        ];
        let plan = plan_storage_prune(&caches, &artifacts, now, 3, 2);
        // id 1 superseded by id 2 on main; id 3 kept (different ref); id 4 idle (>3d).
        assert_eq!(plan.cache_ids, vec![1, 4]);
        // id 10 old smoke-*; id 11 fresh; id 12 not smoke-*.
        assert_eq!(plan.artifact_ids, vec![10]);
        assert_eq!(plan.reclaim_bytes, 900);
    }

    #[test]
    fn protects_default_special_and_open_pr_branches() {
        let candidates = vec![
            "main".into(),
            "evals-results".into(),
            "claims".into(),
            "agt/open-pr".into(),
            "agt/merged-old".into(),
            "agt/merged-old".into(),
        ];
        let open: BTreeSet<String> = ["agt/open-pr".to_string()].into_iter().collect();
        assert_eq!(
            plan_branch_deletes(&candidates, &open, "main"),
            vec!["agt/merged-old".to_string()]
        );
    }
}
