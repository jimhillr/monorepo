//! The weekly secrets scan (SEC-001): gitleaks over every commit on every
//! branch and tag, so a new rule finds an old secret within a week. Its report
//! ([`crate::problems`]) is for pane's "Secrets in history" light, and names a
//! finding's rule, file and commit, never the secret.
//!
//! The rules are `.gitleaks.toml` and `.gitleaksignore` on `main`, which the
//! hooks and PR CI use too (`standards/scripts/secrets-check.sh`).

/// Where the latest report is kept.
pub const REPORT_KEY: &str = "reports/secrets-history.json";
