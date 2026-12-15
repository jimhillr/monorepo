//! The limits, on an in-memory stand-in for the Workers binding that
//! counts calls in one window, as Cloudflare does in one location.

use std::cell::RefCell;
use std::collections::HashMap;

use super::*;
use crate::access::tests::run;

/// Counts calls per key up to `limit`, all in one window.
struct Window {
    limit: u32,
    seen: RefCell<HashMap<String, u32>>,
}

impl Window {
    fn new(limit: u32) -> Self {
        Self {
            limit,
            seen: RefCell::new(HashMap::new()),
        }
    }

    fn keys(&self) -> Vec<String> {
        self.seen.borrow().keys().cloned().collect()
    }
}

impl Limiter for Window {
    #[allow(clippy::unused_async_trait_impl)] // The binding's signature.
    async fn allow(&self, key: &str) -> Option<bool> {
        let mut seen = self.seen.borrow_mut();
        let count = seen.entry(key.to_owned()).or_insert(0);
        *count += 1;
        Some(*count <= self.limit)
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

fn learner(n: u32) -> String {
    format!("{n:064x}")
}

#[test]
fn one_device_flooding_is_refused_and_others_go_on() {
    let (by_key, by_ip) = (Window::new(PER_KEY), Window::new(PER_IP));
    let first = learner(1);
    for call in 1..=PER_KEY {
        let refused = run(check(&by_key, &by_ip, Some(&first), Some("203.0.113.7")));
        assert!(refused.is_none(), "call {call} is within the limit");
    }
    let refused = run(check(&by_key, &by_ip, Some(&first), Some("203.0.113.7")));
    let answer = refused.expect("the call past the limit is refused");
    assert_eq!(answer.status, 429);
    assert!(answer.body.contains("wait a minute"));
    // Another tablet in the same classroom is unaffected.
    let second = learner(2);
    assert!(run(check(&by_key, &by_ip, Some(&second), Some("203.0.113.7"))).is_none());
}

#[test]
fn made_up_keys_from_one_address_are_refused() {
    let (by_key, by_ip) = (Window::new(PER_KEY), Window::new(PER_IP));
    for n in 1..=PER_IP {
        assert!(
            run(check(
                &by_key,
                &by_ip,
                Some(&learner(n)),
                Some("198.51.100.9")
            ))
            .is_none()
        );
    }
    let answer = run(check(
        &by_key,
        &by_ip,
        Some(&learner(PER_IP + 1)),
        Some("198.51.100.9"),
    ))
    .expect("a fresh key from a flooding address is refused");
    assert_eq!(answer.status, 429);
    // Malformed keys count against the address too.
    assert_eq!(
        run(check(&by_key, &by_ip, None, Some("198.51.100.9"))).map(|a| a.status),
        Some(429)
    );
    assert!(run(check(&by_key, &by_ip, Some(&learner(1)), Some("192.0.2.1"))).is_none());
}

#[test]
fn the_limiter_never_sees_an_address() {
    let (by_key, by_ip) = (Window::new(PER_KEY), Window::new(PER_IP));
    run(check(
        &by_key,
        &by_ip,
        Some(&learner(1)),
        Some("203.0.113.7"),
    ));
    let keys = by_ip.keys();
    assert_eq!(keys.len(), 1);
    assert!(keys[0].starts_with("ip:") && !keys[0].contains("203.0.113.7"));
    assert_eq!(keys[0].len(), 3 + 64);
    assert_eq!(by_key.keys(), vec![key_of(&learner(1))]);
}

#[test]
fn a_limiter_that_cannot_answer_refuses() {
    let by_key = Window::new(PER_KEY);
    let refused = run(check(
        &by_key,
        &Broken,
        Some(&learner(1)),
        Some("203.0.113.7"),
    ));
    assert_eq!(refused.map(|a| a.status), Some(503));
    let refused = run(check(&Broken, &by_key, Some(&learner(1)), None));
    assert_eq!(refused.map(|a| a.status), Some(503));
}

/// The bindings in `wrangler.toml` are the ones the Worker asks for, with
/// these limits, and no other Worker in the repo uses their namespaces.
#[test]
fn wrangler_declares_both_limiters() {
    #[derive(serde::Deserialize)]
    struct Config {
        ratelimits: Vec<Binding>,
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
    let config: Config = toml::from_str(include_str!("../../../wrangler.toml")).unwrap();
    let find = |name: &str| {
        config
            .ratelimits
            .iter()
            .find(|b| b.name == name)
            .unwrap_or_else(|| panic!("wrangler.toml has no {name}"))
    };
    let by_key = find(KEY_LIMITER);
    let by_ip = find(IP_LIMITER);
    assert_eq!(
        (by_key.simple.limit, by_key.simple.period),
        (PER_KEY, PERIOD)
    );
    assert_eq!((by_ip.simple.limit, by_ip.simple.period), (PER_IP, PERIOD));
    assert_ne!(by_key.namespace_id, by_ip.namespace_id);
    // Namespaces are per account: telemetry and sponsor hold 1001 and 1002.
    for other in [
        "../../telemetry/wrangler.toml",
        "../../sponsor/wrangler.toml",
    ] {
        let text = std::fs::read_to_string(other).unwrap_or_default();
        for ours in [&by_key.namespace_id, &by_ip.namespace_id] {
            assert!(
                !text.contains(&format!("namespace_id = \"{ours}\"")),
                "{other} uses namespace {ours}"
            );
        }
    }
}
