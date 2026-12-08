//! PII-free Worker log line formatters.
//!
//! Pure functions compiled natively and for wasm, so `cargo test` verifies both
//! formatting hygiene and that Worker glue log calls never emit approver emails
//! or credentials.

/// Strip control characters and bound a session identifier before logging.
fn sanitize_log_id(session_id: &str) -> String {
    session_id
        .chars()
        .filter(|c| !c.is_control())
        .take(64)
        .collect()
}

/// Format the Worker log line for an approved session without approver PII.
#[must_use]
pub fn session_approved(session_id: &str) -> String {
    format!("session {} approved", sanitize_log_id(session_id))
}

/// Format the Worker log line for a revoked session without approver PII.
#[must_use]
pub fn session_revoked(session_id: &str) -> String {
    format!("session {} revoked", sanitize_log_id(session_id))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn collect_macro_calls<'a>(mut rest: &'a str, pat: &str, out: &mut Vec<&'a str>) {
        while let Some(pos) = rest.find(pat) {
            let after = &rest[pos + pat.len()..];
            let Some(end) = find_closing_paren(after) else {
                break;
            };
            out.push(&after[..end]);
            rest = &after[end..];
        }
    }

    fn extract_log_calls(src: &str) -> Vec<&str> {
        const MACROS: [&str; 6] = [
            "console_log!(",
            "console_warn!(",
            "console_error!(",
            "console_debug!(",
            "println!(",
            "eprintln!(",
        ];
        let mut calls = Vec::new();
        for pat in MACROS {
            collect_macro_calls(src, pat, &mut calls);
        }
        calls
    }

    fn step_string_byte(b: u8, in_str: &mut bool, escaped: &mut bool) {
        if *escaped {
            *escaped = false;
        } else if b == b'\\' {
            *escaped = true;
        } else if b == b'"' {
            *in_str = false;
        }
    }

    fn find_closing_paren(s: &str) -> Option<usize> {
        let mut depth = 1usize;
        let mut in_str = false;
        let mut escaped = false;
        for (i, b) in s.bytes().enumerate() {
            if in_str {
                step_string_byte(b, &mut in_str, &mut escaped);
                continue;
            }
            match b {
                b'"' => in_str = true,
                b'(' => depth += 1,
                b')' if depth == 1 => return Some(i),
                b')' => depth -= 1,
                _ => {}
            }
        }
        None
    }

    fn assert_call_has_no_banned_tokens(file: &str, call: &str) {
        const BANNED: [&str; 13] = [
            "approver",
            "email",
            "jwt",
            "authorization",
            "assertion",
            "access_token",
            "refresh_token",
            "device_code",
            "pem",
            "bearer",
            "cookie",
            "m.token",
            "@",
        ];
        let lower = call.to_ascii_lowercase();
        for token in BANNED {
            assert!(
                !lower.contains(token),
                "{file} log call contains banned token `{token}`: {call}"
            );
        }
    }

    #[test]
    fn session_log_formatters_omit_approver_pii_and_control_chars() {
        assert_eq!(session_approved("s1"), "session s1 approved");
        assert_eq!(session_revoked("s1"), "session s1 revoked");
        assert_eq!(
            session_approved("s1\nforged\rline"),
            "session s1forgedline approved"
        );
        assert_eq!(session_revoked("s1\t\x1b[31m"), "session s1[31m revoked");
    }

    #[test]
    fn worker_logs_never_emit_approver_pii_or_secrets() {
        let sources = [
            ("glue_sessions.rs", include_str!("glue_sessions.rs")),
            ("glue.rs", include_str!("glue.rs")),
        ];
        for (file, src) in sources {
            let calls = extract_log_calls(src);
            assert!(!calls.is_empty(), "expected log calls in {file}");
            for call in calls {
                assert_call_has_no_banned_tokens(file, call);
            }
        }
    }
}
