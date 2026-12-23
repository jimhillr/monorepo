//! Each zone's rate limiting rule, so a flood is blocked at the edge
//! before it spends the account's 100,000 Worker requests a day
//! (bear_down/docs/isolation.md, BEAR-T7 in its risk model).
//!
//! The free plan allows one rule per zone, counted per IP and data center
//! over 10 seconds, with a 10-second block, so a zone has at most one rule
//! and it lists every host it covers. A host is listed by its label in the
//! zone (see `zones.rs`).

use super::worker_paths::worker_paths;
use super::zones::Zone;
use crate::tfschema::cloudflare::{BuildRuleset, BuildRuleset_Rules, BuildRuleset_Rules_Ratelimit};

/// The free plan's only counting period and block time, in seconds.
pub const PERIOD_SECONDS: f64 = 10.0;

/// Requests one IP may send a host in `PERIOD_SECONDS` before it is
/// blocked. Bear Down's page polls the live scores at most once every 10
/// seconds, so 20 leaves room for a few tabs behind one address.
pub const REQUESTS_PER_PERIOD: f64 = 20.0;

/// The rate limited hosts of each zone, by the zone's name.
pub fn limited_hosts(zone: &str) -> &'static [&'static str] {
    match zone {
        // Bear Down's API Worker (live scores, on its API host; cost
        // decision 0005 point 9): every request it answers counts
        // against the account's Workers budget; its own daily cap and
        // per-client shares hold the total (bear_down decision 0015,
        // docs/isolation.md), and this rule holds the rate.
        "jimhillr.com" => &["api.bear-down"],
        _ => &[],
    }
}

/// The rate limited paths of hosts that Pages serves: a page load asks for
/// many files, so only what a Worker answers is counted.
fn limited_paths(zone: &Zone) -> Vec<String> {
    worker_paths(zone.name)
        .iter()
        .map(|path| {
            format!(
                "(http.host eq \"{}\" and starts_with(http.request.uri.path, \"{}\"))",
                zone.fqdn(path.label),
                path.prefix
            )
        })
        .collect()
}

/// The rule's match: any of the zone's rate limited hosts or paths.
fn expression(zone: &Zone, labels: &[&str]) -> String {
    let hosts: Vec<String> = labels
        .iter()
        .map(|label| format!("\"{}\"", zone.fqdn(label)))
        .collect();
    let mut any = vec![format!("(http.host in {{{}}})", hosts.join(" "))];
    any.extend(limited_paths(zone));
    any.join(" or ")
}

/// Add the zone's `http_ratelimit` ruleset, if any of its hosts is limited.
pub fn add(stack: &mut terrars::Stack, zone: &Zone) {
    let labels = limited_hosts(zone.name);
    if labels.is_empty() {
        return;
    }
    let rule = BuildRuleset_Rules {
        action: "block".into(),
        expression: expression(zone, labels).into(),
    }
    .build()
    .set_ref("rate_limit_per_ip")
    .set_description(format!(
        "Block an IP for {PERIOD_SECONDS}s after {REQUESTS_PER_PERIOD} requests in {PERIOD_SECONDS}s to {}",
        labels
            .iter()
            .map(ToString::to_string)
            .chain(
                worker_paths(zone.name)
                    .iter()
                    .map(|p| format!("{}{}*", p.label, p.prefix))
            )
            .collect::<Vec<_>>()
            .join(", ")
    ))
    .set_enabled(true)
    .set_ratelimit(
        BuildRuleset_Rules_Ratelimit {
            // The free plan counts per IP; Cloudflare requires the data
            // center with it.
            characteristics: vec!["cf.colo.id".into(), "ip.src".into()].into(),
            period: PERIOD_SECONDS.into(),
        }
        .build()
        .set_requests_per_period(REQUESTS_PER_PERIOD)
        .set_mitigation_timeout(PERIOD_SECONDS),
    );
    BuildRuleset {
        tf_id: format!("{}_rate_limit", zone.tf_name()),
        kind: "zone".into(),
        name: format!("{} rate limits", zone.name).into(),
        phase: "http_ratelimit".into(),
    }
    .build(stack)
    .set_zone_id(zone.id)
    .set_description("Rate limiting, managed by infra (cloudflare stack)")
    .set_rules(vec![rule])
    .set_prevent_destroy(true);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stacks::zones::zones;

    #[test]
    fn every_limited_host_is_a_host_of_its_zone() {
        for zone in zones() {
            for label in limited_hosts(zone.name) {
                assert!(
                    zone.hosts.iter().any(|h| h.label == *label),
                    "{label} is rate limited but not a host of {}",
                    zone.name
                );
            }
        }
    }

    #[test]
    fn the_rule_matches_each_limited_host_by_name() {
        let Some(zone) = zones().into_iter().find(|z| z.name == "jimhillr.com") else {
            panic!("no jimhillr.com zone");
        };
        assert_eq!(
            expression(&zone, &["api.bear-down", "telemetry"]),
            "(http.host in {\"api.bear-down.jimhillr.com\" \"telemetry.jimhillr.com\"}) or \
             (http.host eq \"bear-down.jimhillr.com\" and starts_with(http.request.uri.path, \"/api/\"))"
        );
    }

    #[test]
    fn a_fan_polling_from_a_few_tabs_is_never_blocked() {
        // One poll every 10 seconds per tab; three tabs behind one address
        // plus a page load stay under the limit.
        let polls_per_tab = PERIOD_SECONDS / 10.0;
        assert!(3.0 * polls_per_tab + 4.0 < REQUESTS_PER_PERIOD);
    }
}
