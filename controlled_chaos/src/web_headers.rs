//! Checks on `web/_headers`, the response headers Cloudflare Pages sends
//! with every page of the web build (`bevy-release.sh` copies it into
//! `dist/web`). CHAOS-009 promises a CSP that runs only the game's own
//! scripts and forbids framing; these tests hold the file to that, whole
//! directive by whole directive, so an extra script host can't slip in.

/// The file Pages serves the headers from.
pub const HEADERS: &str = include_str!("../web/_headers");

/// Every source `script-src` may name (CHAOS-009). `'self'` is the game's
/// own files; Bevy's wasm needs `'wasm-unsafe-eval'` to compile; the
/// Cloudflare Web Analytics beacon is the one named outside host
/// (telemetry/issues/web-analytics-beacon-snippet.md).
pub const SCRIPT_SOURCES: [&str; 3] = [
    "'self'",
    "'wasm-unsafe-eval'",
    "https://static.cloudflareinsights.com",
];

/// The value of header `name` in [`HEADERS`], if the file sends it.
pub fn header(name: &str) -> Option<&'static str> {
    HEADERS
        .lines()
        .find_map(|line| line.trim().strip_prefix(name)?.strip_prefix(':'))
        .map(str::trim)
}

/// The sources of CSP directive `name` in `csp`, if it has that directive.
pub fn directive<'a>(csp: &'a str, name: &str) -> Option<Vec<&'a str>> {
    csp.split(';')
        .map(str::trim)
        .find(|d| d.split_whitespace().next() == Some(name))
        .map(|d| d.split_whitespace().skip(1).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn csp() -> &'static str {
        header("Content-Security-Policy").unwrap_or_else(|| panic!("_headers sends no CSP"))
    }

    #[test]
    fn web_headers_csp_runs_only_our_own_scripts() {
        let csp = csp();
        let sources = directive(csp, "script-src")
            .unwrap_or_else(|| panic!("the CSP has no script-src: {csp}"));
        assert_eq!(sources, SCRIPT_SOURCES, "{csp}");
        // Without script-src a browser falls back to default-src, so it
        // must allow nothing either.
        assert_eq!(directive(csp, "default-src"), Some(vec!["'none'"]));
        // A second script-src is ignored by browsers but would fool a
        // reader, so there is exactly one.
        let count = csp
            .split(';')
            .filter(|d| d.split_whitespace().next() == Some("script-src"))
            .count();
        assert_eq!(count, 1, "{csp}");
        // No script-src-elem or script-src-attr widens it.
        for name in ["script-src-elem", "script-src-attr"] {
            assert_eq!(directive(csp, name), None, "{csp}");
        }
    }

    #[test]
    fn web_headers_forbid_framing_and_sniffing() {
        assert_eq!(directive(csp(), "frame-ancestors"), Some(vec!["'none'"]));
        assert_eq!(header("X-Content-Type-Options"), Some("nosniff"));
        assert_eq!(header("X-Frame-Options"), Some("DENY"));
        assert!(header("Referrer-Policy").is_some_and(|v| !v.is_empty()));
        assert!(header("Strict-Transport-Security").is_some_and(|v| v.starts_with("max-age=")));
    }

    #[test]
    fn web_headers_directive_reads_whole_names() {
        let csp = "script-src-elem 'self' x; script-src 'self'";
        assert_eq!(directive(csp, "script-src"), Some(vec!["'self'"]));
        assert_eq!(directive(csp, "style-src"), None);
    }
}
