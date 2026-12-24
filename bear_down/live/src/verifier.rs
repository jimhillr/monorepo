//! Who checks a Turnstile token before `POST /v1/pass` mints a site pass:
//! Turnstile's `siteverify`, for the site in `ALLOWED_ORIGIN`. In the load
//! lab only (`mise run perf`), a stub on the same machine answers instead,
//! so a load run asks nothing Cloudflare runs (PERF-107). Plain Rust, so
//! the rules are tested.

use pay_gate::turnstile::SITEVERIFY_URL;

/// Where a page's token is checked, and what the answer must say.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verifier {
    /// The host the token must have been solved on.
    pub site_host: String,
    /// Where the token is posted.
    pub url: String,
    /// The lab's own origin, when this is the lab.
    lab: Option<String>,
}

impl Verifier {
    /// The verifier for the Worker's vars: `ALLOWED_ORIGIN`,
    /// `JIMHILLR_PERF` and `SITEVERIFY_STUB`. The stub is used only when
    /// `perf` is `1` and both the site and the stub are `http` on
    /// 127.0.0.1. Production's site is on `https`, so there it is always
    /// Turnstile, whatever the other two say.
    #[must_use]
    pub fn of(allowed_origin: &str, perf: &str, stub: &str) -> Self {
        if perf == "1" && on_this_machine(allowed_origin) && on_this_machine(stub) {
            return Self {
                site_host: "127.0.0.1".into(),
                url: stub.into(),
                lab: Some(allowed_origin.into()),
            };
        }
        Self {
            site_host: allowed_origin
                .strip_prefix("https://")
                .unwrap_or_default()
                .into(),
            url: SITEVERIFY_URL.into(),
            lab: None,
        }
    }

    /// Whether a request's `Origin` is the site's own.
    #[must_use]
    pub fn sent_from_the_site(&self, origin: Option<&str>) -> bool {
        match &self.lab {
            Some(lab) => origin == Some(lab.as_str()),
            None => pay_gate::origin_is(origin, &self.site_host),
        }
    }
}

/// Exactly `http://127.0.0.1:<port>`, with nothing after it.
fn on_this_machine(url: &str) -> bool {
    url.strip_prefix("http://127.0.0.1:")
        .is_some_and(|port| port.parse::<u16>().is_ok_and(|p| p.to_string() == port))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SITE: &str = "https://bear-down.jimhillr.com";
    const LAB: &str = "http://127.0.0.1:8790";
    const STUB: &str = "http://127.0.0.1:8791";

    #[test]
    fn production_always_asks_turnstile() {
        for (perf, stub) in [("", ""), ("1", ""), ("1", STUB), ("", STUB)] {
            let v = Verifier::of(SITE, perf, stub);
            assert_eq!(v.url, SITEVERIFY_URL, "{perf} {stub}");
            assert_eq!(v.site_host, "bear-down.jimhillr.com");
            assert!(v.sent_from_the_site(Some(SITE)));
            assert!(!v.sent_from_the_site(Some(LAB)));
            assert!(!v.sent_from_the_site(None));
        }
    }

    #[test]
    fn the_lab_asks_the_stub() {
        let v = Verifier::of(LAB, "1", STUB);
        assert_eq!(v.url, STUB);
        assert_eq!(v.site_host, "127.0.0.1");
        assert!(v.sent_from_the_site(Some(LAB)));
        assert!(!v.sent_from_the_site(Some(STUB)));
        assert!(!v.sent_from_the_site(Some(SITE)));
        assert!(!v.sent_from_the_site(None));
    }

    #[test]
    fn a_stub_that_isnt_on_this_machine_is_ignored() {
        for stub in [
            "https://example.com",
            "http://example.com:8791",
            "http://127.0.0.1.example.com:8791",
            "http://127.0.0.1:8791@example.com",
            "http://127.0.0.1:8791/../x",
            "http://127.0.0.1:",
            "http://127.0.0.1:+80",
            "http://127.0.0.1",
            "http://10.0.0.1:8791",
            "",
        ] {
            let v = Verifier::of(LAB, "1", stub);
            assert_eq!(v.url, SITEVERIFY_URL, "{stub}");
            assert!(!v.sent_from_the_site(Some(LAB)), "{stub}");
        }
    }

    #[test]
    fn the_stub_needs_the_perf_var() {
        for perf in ["", "0", "true", "11"] {
            assert_eq!(Verifier::of(LAB, perf, STUB).url, SITEVERIFY_URL, "{perf}");
        }
    }
}
