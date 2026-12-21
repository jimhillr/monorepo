//! Who may mint, how much, and when to stop (forge decision 0005, secrets
//! plan section 4.8). Pure, so `cargo test` checks it natively.

use serde::{Deserialize, Serialize};

/// The identities this secrets mints for. Only the agent today: the gate and
/// the reviewer sign their own tokens from their own Worker secrets.
pub const AGENT: &str = "jimhillr-agt";

/// Hosts secret management knows. GitHub tokens are minted from the App key;
/// GitLab's is the jimhillr-agt service account token, held only here, so
/// sessions never hold it in an environment variable. Forgejo comes later.
pub const GITHUB: &str = "github.com";
pub const GITLAB: &str = "gitlab.com";

/// One-hour windows, the same as GitHub's installation token lifetime.
pub const WINDOW_SECS: u64 = 3600;

/// How long a stop lasts. Jim, 2026-11-28: stop all writes on any
/// rate-limit response. An hour matches GitHub's secondary limit reset.
pub const STOP_SECS: u64 = 3600;

/// Compare the presented agent key with the stored one without leaking how
/// many leading bytes matched.
pub fn key_matches(given: &str, expected: &str) -> bool {
    if expected.is_empty() {
        return false;
    }
    let (a, b) = (given.as_bytes(), expected.as_bytes());
    let mut diff = u8::from(a.len() != b.len());
    for (i, x) in b.iter().enumerate() {
        diff |= x ^ a.get(i).copied().unwrap_or(0);
    }
    diff == 0
}

/// The bearer token from an `Authorization` header value.
pub fn bearer(header: Option<&str>) -> Option<&str> {
    let v = header?.trim();
    let rest = v
        .strip_prefix("Bearer ")
        .or_else(|| v.strip_prefix("bearer "))?;
    let t = rest.trim();
    (!t.is_empty()).then_some(t)
}

/// The header a Claude cloud environment's network secret adds to every
/// request to secret management, so a session never holds the key itself.
pub const KEY_HEADER: &str = "X-Jimhillr-Agent-Key";

/// The key a caller presented: the network-secret header if present,
/// otherwise an `Authorization: Bearer` value.
pub fn presented_key<'a>(key_header: Option<&'a str>, auth: Option<&'a str>) -> Option<&'a str> {
    key_header
        .map(str::trim)
        .filter(|k| !k.is_empty())
        .or_else(|| bearer(auth))
}

/// What a caller asks for.
#[derive(Debug, Deserialize, PartialEq, Eq)]
pub struct MintRequest {
    pub host: String,
    #[serde(default = "agent")]
    pub identity: String,
}

fn agent() -> String {
    AGENT.to_string()
}

/// The budget state kept per host (in the `Budget` Durable Object).
#[derive(Debug, Default, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Budget {
    /// Start of the current window, in Unix seconds.
    pub window: u64,
    /// Mints in the current window.
    pub mints: u32,
    /// No mints before this time (a stop after a rate-limit answer).
    pub stopped_until: u64,
    /// Why it stopped, for the log and for `GET /status`.
    pub reason: String,
    /// When the queued writes end (Unix seconds): a push that spends now
    /// starts its writes here, so pushes never write at once
    /// ([`queue`], forge decision 0019 rule 5).
    #[serde(default)]
    pub busy_until: u64,
}

/// The verdict on one mint.
#[derive(Debug, PartialEq, Eq)]
pub enum Verdict {
    Mint,
    Refuse(String),
}

/// Decide a request and return the budget to store.
pub fn decide(req: &MintRequest, mut b: Budget, now: u64, max_per_hour: u32) -> (Verdict, Budget) {
    if req.identity != AGENT {
        return (
            Verdict::Refuse(format!("unknown identity {}", req.identity)),
            b,
        );
    }
    if req.host != GITHUB && req.host != GITLAB {
        return (Verdict::Refuse(format!("no root for host {}", req.host)), b);
    }
    if now < b.stopped_until {
        let why = format!("stopped until {} ({})", b.stopped_until, b.reason);
        return (Verdict::Refuse(why), b);
    }
    let window = now - now % WINDOW_SECS;
    if b.window != window {
        b.window = window;
        b.mints = 0;
    }
    if b.mints >= max_per_hour {
        return (
            Verdict::Refuse(format!("{max_per_hour} mints this hour")),
            b,
        );
    }
    b.mints += 1;
    (Verdict::Mint, b)
}

/// Spend `n` units of an hourly allowance (the relay's GitHub content
/// budget: GitHub's secondary limits allow about 500 content-creating calls
/// an hour). A stop refuses like a mint's; `n` over what is left refuses
/// without spending.
pub fn spend(mut b: Budget, now: u64, n: u32, max_per_hour: u32) -> (Verdict, Budget) {
    if now < b.stopped_until {
        let why = format!("stopped until {} ({})", b.stopped_until, b.reason);
        return (Verdict::Refuse(why), b);
    }
    let window = now - now % WINDOW_SECS;
    if b.window != window {
        b.window = window;
        b.mints = 0;
    }
    if b.mints.saturating_add(n) > max_per_hour {
        let left = max_per_hour.saturating_sub(b.mints);
        return (
            Verdict::Refuse(format!(
                "{n} GitHub API objects asked, {left} left this hour"
            )),
            b,
        );
    }
    b.mints += n;
    (Verdict::Mint, b)
}

/// Puts `n` writes in line behind the ones already queued, at `pace_ms`
/// apart, and says how many seconds the caller waits before its first.
/// More than `max_wait` seconds refuses without queuing (forge decision
/// 0019 rule 5: one write in flight, 40 content calls a minute).
pub fn queue(
    mut b: Budget,
    now: u64,
    n: u32,
    pace_ms: u64,
    max_wait: u64,
) -> Result<(u64, Budget), String> {
    let start = b.busy_until.max(now);
    let wait = start - now;
    if wait > max_wait {
        return Err(format!(
            "GitHub writes are queued for {wait} s; push again then, or push a new branch (it goes to GitLab while GitHub is busy)"
        ));
    }
    b.busy_until = start + (u64::from(n) * pace_ms).div_ceil(1000);
    Ok((wait, b))
}

/// Record a stop that a caller reported after a rate-limit answer.
pub fn stop(b: Budget, now: u64, reason: &str) -> Budget {
    stop_for(b, now, reason, STOP_SECS)
}

/// A stop for as long as the forge asked (its `Retry-After`), between a
/// minute and [`STOP_SECS`].
pub fn stop_for(mut b: Budget, now: u64, reason: &str, secs: u64) -> Budget {
    b.stopped_until = now + secs.clamp(60, STOP_SECS);
    b.reason = reason
        .chars()
        .filter(|c| !c.is_control())
        .take(200)
        .collect();
    b
}

/// How long a forge asked us to wait: `Retry-After` seconds, else the
/// `x-ratelimit-reset` time, else a full [`STOP_SECS`].
pub fn wait_secs(retry_after: Option<&str>, reset: Option<&str>, now: u64) -> u64 {
    if let Some(s) = retry_after.and_then(|v| v.trim().parse::<u64>().ok()) {
        return s;
    }
    if let Some(t) = reset.and_then(|v| v.trim().parse::<u64>().ok()) {
        return t.saturating_sub(now);
    }
    STOP_SECS
}

/// Say why GitLab refused a call, for secret management's error, without anything
/// secret: the status, the `server` header (so a block at an edge shows) and
/// GitLab's own reason, or the start of a body that isn't JSON. GitLab's
/// error bodies never echo the token.
pub fn gitlab_why(status: u16, server: &str, body: &str) -> String {
    let v: serde_json::Value = serde_json::from_str(body).unwrap_or_default();
    let reason = ["message", "error_description", "error"]
        .iter()
        .find_map(|k| match &v[*k] {
            serde_json::Value::String(s) => Some(s.clone()),
            serde_json::Value::Null => None,
            other => Some(other.to_string()),
        })
        .unwrap_or_else(|| {
            let start: String = body.chars().filter(|c| !c.is_control()).take(80).collect();
            format!("non-JSON body: {start}")
        });
    let server = if server.is_empty() { "?" } else { server };
    format!("{status} from {server}: {reason}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gh() -> MintRequest {
        MintRequest {
            host: GITHUB.into(),
            identity: AGENT.into(),
        }
    }

    #[test]
    fn key_must_match_exactly() {
        assert!(key_matches("abc123", "abc123"));
        assert!(!key_matches("abc12", "abc123"));
        assert!(!key_matches("abc1234", "abc123"));
        assert!(!key_matches("", ""));
        assert!(!key_matches("xbc123", "abc123"));
    }

    #[test]
    fn bearer_needs_a_value() {
        assert_eq!(bearer(Some("Bearer k")), Some("k"));
        assert_eq!(bearer(Some("Bearer ")), None);
        assert_eq!(bearer(Some("Basic k")), None);
        assert_eq!(bearer(None), None);
    }

    #[test]
    fn the_network_secret_header_wins_over_bearer() {
        assert_eq!(presented_key(Some(" k1 "), Some("Bearer k2")), Some("k1"));
        assert_eq!(presented_key(Some(""), Some("Bearer k2")), Some("k2"));
        assert_eq!(presented_key(None, Some("Bearer k2")), Some("k2"));
        assert_eq!(presented_key(None, None), None);
    }

    #[test]
    fn identity_defaults_to_the_agent() {
        let r: MintRequest = serde_json::from_str(r#"{"host":"github.com"}"#).unwrap_or(gh());
        assert_eq!(r, gh());
    }

    #[test]
    fn mints_up_to_the_hourly_cap_then_refuses() {
        let mut b = Budget::default();
        for _ in 0..3 {
            let (v, nb) = decide(&gh(), b, 7_200, 3);
            assert_eq!(v, Verdict::Mint);
            b = nb;
        }
        let (v, _) = decide(&gh(), b.clone(), 7_300, 3);
        assert!(matches!(v, Verdict::Refuse(_)));
        let (v, nb) = decide(&gh(), b, 10_800, 3);
        assert_eq!(v, Verdict::Mint);
        assert_eq!(nb.mints, 1);
    }

    #[test]
    fn spends_many_units_until_the_hour_is_used() {
        let (v, b) = spend(Budget::default(), 3600, 300, 400);
        assert_eq!(v, Verdict::Mint);
        let (v, b) = spend(b, 3700, 101, 400);
        assert!(matches!(v, Verdict::Refuse(_)));
        assert_eq!(b.mints, 300);
        let (v, b) = spend(b, 7200, 400, 400);
        assert_eq!((v, b.mints), (Verdict::Mint, 400));
        let stopped = stop(Budget::default(), 0, "429");
        assert!(matches!(spend(stopped, 10, 1, 400).0, Verdict::Refuse(_)));
    }

    #[test]
    fn pushes_queue_behind_each_other() {
        let (w, b) = queue(Budget::default(), 100, 20, 1500, 90).unwrap_or_default();
        assert_eq!((w, b.busy_until), (0, 130));
        // A second push 10 s later waits for the first to finish.
        let (w, b) = queue(b, 110, 40, 1500, 90).unwrap_or_default();
        assert_eq!((w, b.busy_until), (20, 190));
        // One that would wait over 90 s is refused and queues nothing.
        let r = queue(b.clone(), 111, 1, 1500, 60);
        assert!(r.is_err());
        // An idle queue starts now.
        let (w, b) = queue(b, 500, 1, 1500, 90).unwrap_or_default();
        assert_eq!((w, b.busy_until), (0, 502));
    }

    #[test]
    fn a_stop_refuses_for_an_hour() {
        let b = stop(Budget::default(), 1_000, "429 from api.github.com\n");
        assert_eq!(b.reason, "429 from api.github.com");
        let (v, _) = decide(&gh(), b.clone(), 1_000 + STOP_SECS - 1, 10);
        assert!(matches!(v, Verdict::Refuse(_)));
        let (v, _) = decide(&gh(), b, 1_000 + STOP_SECS, 10);
        assert_eq!(v, Verdict::Mint);
    }

    #[test]
    fn stops_last_as_long_as_the_forge_asked_within_bounds() {
        assert_eq!(wait_secs(Some("120"), None, 0), 120);
        assert_eq!(wait_secs(None, Some("1300"), 1000), 300);
        assert_eq!(wait_secs(Some("soon"), None, 0), STOP_SECS);
        assert_eq!(stop_for(Budget::default(), 0, "x", 5).stopped_until, 60);
        assert_eq!(
            stop_for(Budget::default(), 0, "x", 99_999).stopped_until,
            STOP_SECS
        );
        assert_eq!(stop_for(Budget::default(), 0, "x", 120).stopped_until, 120);
    }

    #[test]
    fn gitlab_why_names_the_reason() {
        assert_eq!(
            gitlab_why(
                403,
                "cloudflare",
                r#"{"error":"insufficient_scope","error_description":"needs api"}"#
            ),
            "403 from cloudflare: needs api"
        );
        assert_eq!(
            gitlab_why(403, "", r#"{"message":"403 Forbidden"}"#),
            "403 from ?: 403 Forbidden"
        );
        assert!(
            gitlab_why(403, "cloudflare", "<html>Attention Required</html>")
                .starts_with("403 from cloudflare: non-JSON body: <html>")
        );
    }
    #[test]
    fn gitlab_is_minted_too() {
        let r = MintRequest {
            host: GITLAB.into(),
            identity: AGENT.into(),
        };
        assert_eq!(decide(&r, Budget::default(), 0, 9).0, Verdict::Mint);
    }

    #[test]
    fn unknown_hosts_and_identities_are_refused() {
        let r = MintRequest {
            host: "codeberg.org".into(),
            identity: AGENT.into(),
        };
        assert!(matches!(
            decide(&r, Budget::default(), 0, 9).0,
            Verdict::Refuse(_)
        ));
        let r = MintRequest {
            host: GITHUB.into(),
            identity: "jimhillr-gate".into(),
        };
        assert!(matches!(
            decide(&r, Budget::default(), 0, 9).0,
            Verdict::Refuse(_)
        ));
    }
}
