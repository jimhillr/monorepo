//! A service's traffic profile: the `[traffic]` table of a project's
//! `docs/cost.toml` (cost decision 0004, point 2), and the default profile
//! in `cost/pricing/default-traffic.toml` that stands in for a product that
//! hasn't declared one (point 3).
//!
//! Metric names are the `limits.toml` keys without their period
//! (`workers_requests_per_day` is `workers_requests`), and every number is
//! a month: `per_user` for one monthly active user, `fixed` whatever the
//! number of users.

use std::collections::BTreeMap;

use serde::Deserialize;

/// Where the default profile lives, repo-relative.
pub const DEFAULT_TRAFFIC_FILE: &str = "cost/pricing/default-traffic.toml";

/// The metric Auth0 counts, worked out from a profile's
/// [`Traffic::signed_in_percent`] rather than declared per user.
pub const AUTH0_MAU: &str = "auth0_mau";

/// Whose users drive a service's traffic.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Driver {
    /// The product's own monthly active users.
    Own,
    /// Every product's users together (a shared-plane service).
    Suite,
    /// No users: only `fixed` counts (a dev-plane service).
    None,
}

/// A `[traffic]` table.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Traffic {
    pub driver: Driver,
    /// The share of users who sign in, in whole percent: what counts toward
    /// Auth0's monthly active users.
    #[serde(default)]
    pub signed_in_percent: u8,
    /// `true` until measured traffic replaces the numbers (decision 0004,
    /// phase 5).
    #[serde(default = "yes")]
    pub guess: bool,
    /// The reasoning behind the numbers.
    #[serde(default)]
    pub notes: Option<String>,
    /// A month of use by one monthly active user, by metric.
    #[serde(default)]
    pub per_user: BTreeMap<String, u64>,
    /// A month of use whatever the number of users, by metric.
    #[serde(default)]
    pub fixed: BTreeMap<String, u64>,
}

fn yes() -> bool {
    true
}

impl Traffic {
    /// A month of use of every metric at `users` monthly active users:
    /// `per_user` times users plus `fixed`, and Auth0's monthly active
    /// users from the signed-in share (rounded up, so any signed-in user
    /// counts).
    #[must_use]
    pub fn usage(&self, users: u64) -> BTreeMap<String, u64> {
        let mut out = self.fixed.clone();
        for (metric, &each) in &self.per_user {
            let add = each.saturating_mul(users);
            let entry = out.entry(metric.clone()).or_insert(0);
            *entry = entry.saturating_add(add);
        }
        if self.signed_in_percent > 0 {
            let signed_in = users
                .saturating_mul(u64::from(self.signed_in_percent))
                .div_ceil(100);
            let entry = out.entry(AUTH0_MAU.to_string()).or_insert(0);
            *entry = entry.saturating_add(signed_in);
        }
        out
    }
}

/// `cost/pricing/default-traffic.toml`: a `[traffic]` table of its own.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DefaultTrafficFile {
    /// When the numbers were last reasoned about or measured, `YYYY-MM-DD`.
    pub checked: String,
    pub traffic: Traffic,
}

/// Parses `cost/pricing/default-traffic.toml`.
///
/// # Errors
///
/// A one-line message when the file doesn't parse.
pub fn parse_default_traffic(text: &str) -> Result<DefaultTrafficFile, String> {
    toml::from_str(text).map_err(|e| e.message().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profile(text: &str) -> Traffic {
        toml::from_str(text).expect("parses")
    }

    #[test]
    fn test_usage_multiplies_per_user_and_adds_fixed() {
        let t = profile(
            "driver = \"own\"\n[per_user]\nworkers_requests = 40\nd1_rows_read = 100\n[fixed]\nworkers_requests = 1000\n",
        );
        let used = t.usage(1_000);
        assert_eq!(used["workers_requests"], 41_000);
        assert_eq!(used["d1_rows_read"], 100_000);
        assert!(t.guess, "a profile is a guess unless it says otherwise");
        assert!(!used.contains_key(AUTH0_MAU));
    }

    #[test]
    fn test_signed_in_share_becomes_auth0_mau_rounded_up() {
        let t = profile("driver = \"own\"\nsigned_in_percent = 30\n");
        assert_eq!(t.usage(1_000)[AUTH0_MAU], 300);
        assert_eq!(t.usage(1)[AUTH0_MAU], 1);
        assert_eq!(t.usage(0).get(AUTH0_MAU), Some(&0));
    }

    #[test]
    fn test_rejects_unknown_fields_and_drivers() {
        assert!(toml::from_str::<Traffic>("driver = \"own\"\ncolor = 1\n").is_err());
        assert!(toml::from_str::<Traffic>("driver = \"everyone\"\n").is_err());
    }

    #[test]
    fn test_parses_the_default_file() {
        let file = parse_default_traffic(include_str!("../../pricing/default-traffic.toml"))
            .expect("the committed default parses");
        assert_eq!(file.traffic.driver, Driver::Own);
        assert!(file.traffic.guess);
        assert!(file.traffic.per_user["workers_requests"] > 0);
    }
}
