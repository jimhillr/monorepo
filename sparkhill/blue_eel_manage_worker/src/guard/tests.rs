//! The signed-in and status limits, on in-memory stand-ins for the
//! Workers binding.

use std::cell::Cell;

use super::*;
use crate::access::tests::run;

/// Allows `limit` calls, all in one window, whatever the key.
struct Window {
    limit: u32,
    seen: Cell<u32>,
}

impl Limiter for Window {
    #[allow(clippy::unused_async_trait_impl)] // The binding's signature.
    async fn allow(&self, key: &str) -> Option<bool> {
        assert!(key.starts_with("ip:") && !key.contains("203.0.113.7"));
        self.seen.set(self.seen.get() + 1);
        Some(self.seen.get() <= self.limit)
    }
}

/// A limiter whose binding is missing.
struct Broken;

impl Limiter for Broken {
    #[allow(clippy::unused_async_trait_impl)] // The binding's signature.
    async fn allow(&self, _key: &str) -> Option<bool> {
        None
    }
}

#[test]
fn an_address_past_its_limit_gets_a_429() {
    let window = Window {
        limit: 2,
        seen: Cell::new(0),
    };
    let ip = Some("203.0.113.7");
    assert_eq!(run(limit(&window, ip, false)), None);
    assert_eq!(run(limit(&window, ip, false)), None);
    let refused = run(limit(&window, ip, false)).map(|r| r.status);
    assert_eq!(refused, Some(429));
}

#[test]
fn a_missing_binding_refuses_signed_in_calls_but_not_status_checks() {
    let ip = Some("203.0.113.7");
    assert_eq!(run(limit(&Broken, ip, false)).map(|r| r.status), Some(503));
    assert_eq!(run(limit(&Broken, ip, true)), None);
}

#[test]
fn a_request_with_no_address_is_not_counted() {
    assert_eq!(run(limit(&Broken, None, false)), None);
    assert_eq!(run(limit(&Broken, Some("  "), false)), None);
}

#[test]
fn every_route_that_reads_a_token_is_limited_and_no_other() {
    for route in [
        Route::Me,
        Route::Access,
        Route::AccessRequest,
        Route::Feedback,
        Route::Tracings,
        Route::Guardian,
        Route::Grants,
        Route::LearnerSession,
        Route::Flags,
        Route::CallerFlags,
        Route::ProductHealth,
    ] {
        assert!(signed_in(route), "{route:?}");
    }
    for route in [
        Route::Health,
        Route::Preflight,
        Route::WrongMethod,
        Route::NotFound,
    ] {
        assert!(!signed_in(route), "{route:?}");
    }
}

#[test]
fn every_answer_forbids_running_framing_and_sniffing() {
    let names: Vec<&str> = SECURITY_HEADERS.iter().map(|(n, _)| *n).collect();
    for name in [
        "content-security-policy",
        "x-content-type-options",
        "referrer-policy",
        "x-frame-options",
        "strict-transport-security",
    ] {
        assert!(names.contains(&name), "{name}");
    }
    assert!(SECURITY_HEADERS[0].1.contains("default-src 'none'"));
}

/// `wrangler.toml` declares both limiters with these limits, in
/// namespaces no other binding uses, and sends every status path to the
/// Worker rather than the single-page fallback.
#[test]
fn wrangler_declares_the_limiters_and_the_status_paths() {
    #[derive(serde::Deserialize)]
    struct Config {
        assets: Assets,
        ratelimits: Vec<Binding>,
    }
    #[derive(serde::Deserialize)]
    struct Assets {
        run_worker_first: Vec<String>,
    }
    #[derive(serde::Deserialize)]
    struct Binding {
        name: String,
        namespace_id: String,
        simple: Simple,
    }
    #[derive(serde::Deserialize)]
    struct Simple {
        limit: u32,
        period: u32,
    }
    let config: Config = toml::from_str(include_str!("../../wrangler.toml")).unwrap();
    let find = |name: &str| {
        config
            .ratelimits
            .iter()
            .find(|b| b.name == name)
            .unwrap_or_else(|| panic!("wrangler.toml has no {name}"))
    };
    let adult = find(ADULT_LIMITER);
    let status = find(STATUS_LIMITER);
    assert_eq!(
        (adult.simple.limit, adult.simple.period),
        (PER_IP_SIGNED_IN, 60)
    );
    assert_eq!(
        (status.simple.limit, status.simple.period),
        (PER_IP_STATUS, 60)
    );
    let join = find(crate::guardians::join::JOIN_LIMITER);
    assert_eq!(
        (join.simple.limit, join.simple.period),
        (crate::guardians::join::PER_IP_JOIN, 60)
    );
    let mut namespaces: Vec<&str> = config
        .ratelimits
        .iter()
        .map(|b| b.namespace_id.as_str())
        .collect();
    namespaces.sort_unstable();
    namespaces.dedup();
    assert_eq!(namespaces.len(), config.ratelimits.len());
    for path in crate::status::PATHS {
        assert!(
            config.assets.run_worker_first.iter().any(|p| p == path),
            "{path} would get the app's page"
        );
    }
}

/// The sign-in, status and join limits all key on [`ip_of`], which names a
/// sender as `pay_gate` does.
#[test]
fn a_sender_is_counted_the_same_way_as_everywhere_else() {
    let key = |ip: &str| {
        let client = Client::of(Some(ip));
        format!("ip:{}", crate::guardians::check::hash(client.limiter_key()))
    };
    for ip in ["203.0.113.7", " 203.0.113.7 ", "2001:db8:1:2::7"] {
        assert_eq!(ip_of(ip), key(ip));
    }
}
