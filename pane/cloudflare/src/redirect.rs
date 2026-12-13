//! Pure Cloudflare Access cookie fallback, `/version.json` bypass, and
//! login-redirect helpers built on top of `auth_sdk_edge_flags::access`. Kept
//! free of Workers runtime types so `cargo test` checks every branch natively.

use std::fmt::Write as _;

use crate::access::{self, AccessPolicy};

/// Callback path where Cloudflare Access hands back an interactive token.
pub const AUTHORIZED_CALLBACK_PATH: &str = "/cdn-cgi/access/authorized";

/// Whether `method` and `path` are the public post-deploy status endpoint
/// bypassed for live deploy verification.
#[must_use]
pub fn is_public_bypass(method: &str, path: &str) -> bool {
    matches!(method, "GET" | "HEAD") && path == "/version.json"
}

/// Choose the Access JWT assertion: non-empty `Cf-Access-Jwt-Assertion`
/// header takes precedence over the `CF_Authorization` cookie fallback.
#[must_use]
pub fn extract_assertion<'a>(
    header: Option<&'a str>,
    cookie_header: Option<&'a str>,
) -> Option<&'a str> {
    header
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .or_else(|| access::cookie_token(cookie_header))
}

/// Whether an Access failure should redirect the browser to Cloudflare Access
/// login instead of returning a JSON error.
#[must_use]
pub fn should_redirect_to_login(method: &str, path: &str, status: u16) -> bool {
    status == 401
        && matches!(method, "GET" | "HEAD")
        && !crate::api::is_api(path)
        && path != AUTHORIZED_CALLBACK_PATH
}

/// Sanitize a post-login redirect target so only relative in-origin paths are
/// accepted, preventing open-redirect and header-injection payloads.
#[must_use]
pub fn sanitize_redirect_path(raw: Option<&str>) -> String {
    let Some(trimmed) = raw.map(str::trim) else {
        return "/".to_string();
    };
    let safe = trimmed.starts_with('/')
        && !trimmed.starts_with("//")
        && !trimmed.contains('\\')
        && trimmed.bytes().all(|b| b >= 0x20 && b != 0x7f);
    if safe {
        trimmed.to_string()
    } else {
        "/".to_string()
    }
}

fn is_valid_host(host: &str) -> bool {
    !host.is_empty()
        && host.len() <= 253
        && !host.starts_with(['.', ':'])
        && !host.ends_with(['.', ':'])
        && host
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b':'))
}

fn is_valid_team(team: &str) -> bool {
    !team.is_empty()
        && !team.starts_with('-')
        && !team.ends_with('-')
        && team.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
}

fn percent_encode(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for byte in input.bytes() {
        let unreserved = byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~');
        if unreserved {
            out.push(char::from(byte));
        } else {
            let _ = write!(out, "%{byte:02X}");
        }
    }
    out
}

/// Build the Cloudflare Access interactive login URL for `policy`, returning
/// `None` if `policy` or `host` is invalid.
#[must_use]
pub fn login_redirect_url(
    policy: &AccessPolicy,
    host: &str,
    path_and_query: &str,
) -> Option<String> {
    let host = host.trim();
    let team = policy.team.trim();
    let aud = policy.aud.trim();
    if !is_valid_host(host) || aud.is_empty() || !is_valid_team(team) {
        return None;
    }
    let redir = sanitize_redirect_path(Some(path_and_query));
    let aud_enc = percent_encode(aud);
    let redir_enc = percent_encode(&redir);
    Some(format!(
        "https://{team}.cloudflareaccess.com/cdn-cgi/access/login/{host}?kid={aud_enc}&redirect_url={redir_enc}"
    ))
}

/// Build a `Set-Cookie` header value for `CF_Authorization`, rejecting empty
/// tokens or bytes unsafe in cookie headers.
#[must_use]
pub fn auth_cookie_header(token: &str, max_age_secs: u64) -> Option<String> {
    let token = token.trim();
    let valid = !token.is_empty()
        && token
            .bytes()
            .all(|b| b > 0x20 && b != 0x7f && !matches!(b, b';' | b'"' | b'\\'));
    valid.then(|| {
        format!(
            "{}={token}; Path=/; Max-Age={max_age_secs}; HttpOnly; Secure; SameSite=Lax",
            access::COOKIE
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn policy() -> AccessPolicy {
        AccessPolicy {
            team: "example".to_string(),
            aud: "test-aud".to_string(),
            allowed_emails: Vec::new(),
        }
    }

    #[test]
    fn bypass_allows_only_get_and_head_version_json() {
        assert!(is_public_bypass("GET", "/version.json"));
        assert!(is_public_bypass("HEAD", "/version.json"));
        assert!(!is_public_bypass("POST", "/version.json"));
        assert!(!is_public_bypass("GET", "/"));
        assert!(!is_public_bypass("GET", "/data/snapshot.json"));
        assert!(!is_public_bypass("GET", "/api/health"));
    }

    #[test]
    fn extracts_assertion_header_before_cookie_fallback() {
        let cookie = "other=1; CF_Authorization=cookie.jwt.tok; tail=2";
        assert_eq!(
            extract_assertion(Some(" header.jwt.tok "), Some(cookie)),
            Some("header.jwt.tok")
        );
        assert_eq!(
            extract_assertion(Some("   "), Some(cookie)),
            Some("cookie.jwt.tok")
        );
        assert_eq!(extract_assertion(None, Some("CF_Authorization=")), None);
        assert_eq!(extract_assertion(None, None), None);
    }

    #[test]
    fn decides_login_redirect_only_for_unauthenticated_get_or_head_assets() {
        assert!(should_redirect_to_login("GET", "/", 401));
        assert!(should_redirect_to_login("HEAD", "/data/snapshot.json", 401));
        assert!(!should_redirect_to_login("POST", "/", 401));
        assert!(!should_redirect_to_login("GET", "/api/health", 401));
        assert!(!should_redirect_to_login(
            "GET",
            AUTHORIZED_CALLBACK_PATH,
            401
        ));
        assert!(!should_redirect_to_login("GET", "/", 503));
        assert!(!should_redirect_to_login("GET", "/", 403));
    }

    #[test]
    fn sanitizes_open_redirects_and_control_bytes() {
        assert_eq!(sanitize_redirect_path(None), "/");
        assert_eq!(
            sanitize_redirect_path(Some(" /projects/pane?a=1 ")),
            "/projects/pane?a=1"
        );
        assert_eq!(sanitize_redirect_path(Some("//example.com")), "/");
        assert_eq!(sanitize_redirect_path(Some("https://example.com")), "/");
        assert_eq!(sanitize_redirect_path(Some("/\\example.com")), "/");
        assert_eq!(sanitize_redirect_path(Some("/ok\r\nSet-Cookie: a=1")), "/");
        assert_eq!(sanitize_redirect_path(Some("/del\x7fpath")), "/");
    }

    #[test]
    fn builds_login_redirect_url_and_validates_host_and_policy() {
        let pol = policy();
        let url = login_redirect_url(&pol, "127.0.0.1:8787", "/data/snapshot.json?v=1");
        assert_eq!(
            url.as_deref(),
            Some(
                "https://example.cloudflareaccess.com/cdn-cgi/access/login/127.0.0.1:8787?kid=test-aud&redirect_url=%2Fdata%2Fsnapshot.json%3Fv%3D1"
            )
        );
        for bad_host in ["", ".bad", "bad.", ":80", "bad:", "bad/path", "bad host"] {
            assert_eq!(login_redirect_url(&pol, bad_host, "/"), None, "{bad_host}");
        }
        let mut bad_pol = pol.clone();
        bad_pol.aud = String::new();
        assert_eq!(login_redirect_url(&bad_pol, "pane.example", "/"), None);
        bad_pol.aud = "aud".to_string();
        bad_pol.team = "-bad".to_string();
        assert_eq!(login_redirect_url(&bad_pol, "pane.example", "/"), None);
    }

    #[test]
    fn builds_safe_auth_cookie_header() {
        assert_eq!(
            auth_cookie_header(" a.b.c ", 3600).as_deref(),
            Some("CF_Authorization=a.b.c; Path=/; Max-Age=3600; HttpOnly; Secure; SameSite=Lax")
        );
        for bad in ["", "   ", "a b", "a;b", "a\"b", "a\\b", "a\nb", "a\x7fb"] {
            assert_eq!(auth_cookie_header(bad, 60), None, "{bad:?}");
        }
    }
}
