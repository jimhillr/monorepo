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
    // Keep Cache-Control off `/*` so more specific rules don't emit two
    // conflicting Cache-Control headers.
    assert_eq!(rule_headers("/*", "Cache-Control"), [] as [&str; 0]);
}

#[test]
fn hashed_assets_are_cached_as_immutable() {
    assert_eq!(
        rule_headers("/assets/*", "Cache-Control"),
        vec![IMMUTABLE_CACHE]
    );
}

#[test]
fn html_and_nightly_json_revalidate() {
    for path in [
        "/",
        "/index.html",
        "/rooting.json",
        "/teams/*",
        "/archive/*",
        "/version.json",
        "/money",
        "/standings",
        "/results.json",
        "/injuries",
        "/injuries.json",
        "/injuries.js",
        "/stats",
        "/stats/*",
        "/stats.json",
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
