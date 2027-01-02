//! Cloudflare Pages sends `public/_headers` as HTTP response headers. These
//! tests keep the security headers and WEB-305 caching rules in place.

const PAGES_HEADERS: &str = include_str!("../public/_headers");

const IMMUTABLE_CACHE: &str = "public, max-age=31536000, immutable";
const REVALIDATE_CACHE: &str = "public, max-age=0, must-revalidate";

/// Returns every value set for `name` inside the rule matching `rule_path`.
fn rule_headers(rule_path: &str, name: &str) -> Vec<&'static str> {
    let prefix = format!("{name}:");
    let mut in_rule = false;
    let mut values = Vec::new();
    for line in PAGES_HEADERS.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            in_rule = false;
            continue;
        }
        if line.starts_with(char::is_whitespace) {
            if in_rule && let Some(value) = trimmed.strip_prefix(prefix.as_str()) {
                values.push(value.trim());
            }
        } else {
            in_rule = trimmed == rule_path;
        }
    }
    values
}

#[test]
fn pages_headers_send_security_headers_and_no_wildcard_cache_control() {
    // Nothing to other sites, and the page before to our own: visits are told
    // apart by it (src/visits.rs), and `no-referrer` would hide it from us too.
    assert_eq!(rule_headers("/*", "Referrer-Policy"), vec!["same-origin"]);
    assert_eq!(
        rule_headers("/*", "X-Content-Type-Options"),
        vec!["nosniff"]
    );
    assert_eq!(rule_headers("/*", "X-Frame-Options"), vec!["DENY"]);
    assert_eq!(
        rule_headers("/*", "Strict-Transport-Security"),
        vec!["max-age=31536000; includeSubDomains"]
    );
    assert_eq!(
        rule_headers("/*", "Permissions-Policy"),
        vec!["camera=(), microphone=(), geolocation=(), payment=(), usb=()"]
    );
    assert_eq!(
        rule_headers("/*", "Cross-Origin-Opener-Policy"),
        vec!["same-origin"]
    );
    // Bear Down counts its own visits (decision 0023): no other counter loads.
    assert!(!PAGES_HEADERS.contains("cloudflareinsights"));
    // Keep Cache-Control off `/*` so more specific rules don't emit two
    // conflicting Cache-Control headers.
    assert_eq!(rule_headers("/*", "Cache-Control"), [] as [&str; 0]);
}

#[test]
fn hashed_assets_are_cached_as_immutable() {
    for path in ["/assets/*", "/admin/assets/*"] {
        assert_eq!(rule_headers(path, "Cache-Control"), vec![IMMUTABLE_CACHE]);
    }
}

#[test]
fn only_the_admins_page_may_call_sign_in_and_nothing_measures_it() {
    const SIGN_IN: &str = "https://account.jimhillr.com";
    let policies: Vec<&str> = PAGES_HEADERS
        .lines()
        .filter_map(|line| line.trim().strip_prefix("Content-Security-Policy:"))
        .collect();
    assert_eq!(policies.len(), 2, "the fans' pages' and /admin's");
    let admin = rule_headers("/admin", "Content-Security-Policy");
    assert!(admin[0].contains(SIGN_IN), "{admin:?}");
    assert!(!rule_headers("/*", "Content-Security-Policy")[0].contains(SIGN_IN));
    for left_out in ["challenges.cloudflare.com", "'unsafe-inline'"] {
        assert!(!admin[0].contains(left_out), "{left_out}");
    }
    // Without this both policies would apply, and sign-in would be blocked.
    assert!(PAGES_HEADERS.contains("/admin\n  ! Content-Security-Policy\n"));
    assert_eq!(rule_headers("/admin", "X-Robots-Tag"), vec!["noindex"]);
}

#[test]
fn html_and_nightly_json_revalidate() {
    for path in [
        "/",
        "/index.html",
        "/admin",
        "/rooting.json",
        "/teams/*",
        "/threats",
        "/threats/*",
        "/archive/*",
        "/version.json",
        "/money",
        "/standings",
        "/standings/*",
        "/results.json",
        "/injuries",
        "/injuries/*",
        "/injuries.json",
        "/newer.js",
        "/first-score.js",
        "/stats",
        "/stats/*",
        "/stats.json",
        "/matchups",
        "/matchups/*",
        "/pages.css",
        "/pages.js",
        "/stale.js",
    ] {
        assert_eq!(
            rule_headers(path, "Cache-Control"),
            vec![REVALIDATE_CACHE],
            "expected must-revalidate Cache-Control on {path}"
        );
    }
}

#[test]
fn styles_are_files_so_the_csp_allows_no_inline_styles() {
    let csp = rule_headers("/*", "Content-Security-Policy");
    assert_eq!(csp.len(), 1, "one CSP on /*");
    let style_src = csp[0]
        .split(';')
        .map(str::trim)
        .find(|d| d.starts_with("style-src"))
        .unwrap_or_default();
    assert_eq!(style_src, "style-src 'self'");
    assert!(!csp[0].contains("'unsafe-inline'"), "{}", csp[0]);
}
