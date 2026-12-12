//! Security headers for the forge Workers' responses (rule 3 in
//! standards/docs/security.md, THR-007). The merger and the reviewer answer
//! only JSON and short text to machines, so the CSP allows nothing at all.

/// Every header rule 3 asks a public Worker to send, with its value.
pub const SECURITY_HEADERS: [(&str, &str); 5] = [
    (
        "Content-Security-Policy",
        "default-src 'none'; frame-ancestors 'none'",
    ),
    ("X-Content-Type-Options", "nosniff"),
    ("Referrer-Policy", "no-referrer"),
    ("X-Frame-Options", "DENY"),
    (
        "Strict-Transport-Security",
        "max-age=31536000; includeSubDomains",
    ),
];

#[cfg(test)]
mod tests {
    use super::SECURITY_HEADERS;

    #[test]
    fn sets_every_header_the_live_check_asks_for() {
        let names: Vec<&str> = SECURITY_HEADERS.iter().map(|(n, _)| *n).collect();
        for want in [
            "Content-Security-Policy",
            "X-Content-Type-Options",
            "Referrer-Policy",
            "X-Frame-Options",
            "Strict-Transport-Security",
        ] {
            assert!(names.contains(&want), "{want} missing");
        }
    }

    #[test]
    fn csp_allows_nothing() {
        let csp = SECURITY_HEADERS
            .iter()
            .find(|(n, _)| *n == "Content-Security-Policy")
            .map(|(_, v)| *v)
            .unwrap_or_default();
        assert!(csp.contains("default-src 'none'"));
        assert!(csp.contains("frame-ancestors 'none'"));
    }
}
