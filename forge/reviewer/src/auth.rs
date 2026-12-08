//! Constant-time webhook signature (`X-Hub-Signature-256`) and sweep bearer
//! authentication helpers. Pure Rust, tested natively with `cargo test`.

use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;

type HmacSha256 = Hmac<Sha256>;

/// Constant-time equality over two byte slices.
///
/// Compares every byte up to the shorter slice's length and folds the length
/// difference into the accumulator so no early return leaks prefix matches.
pub fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    let mut diff = a.len() ^ b.len();
    for (&x, &y) in a.iter().zip(b.iter()) {
        diff |= usize::from(x ^ y);
    }
    diff == 0
}

/// Computes lowercase hex `sha256=<64 hex chars>` for `body` under `secret`.
pub fn sign_github_webhook(secret: &str, body: &[u8]) -> String {
    let Ok(mut mac) = HmacSha256::new_from_slice(secret.as_bytes()) else {
        // HMAC accepts keys of any length; this branch is unreachable.
        return String::new();
    };
    mac.update(body);
    let digest = mac.finalize().into_bytes();
    let mut out = String::with_capacity(7 + digest.len() * 2);
    out.push_str("sha256=");
    for byte in digest {
        use std::fmt::Write;
        let _ = write!(&mut out, "{byte:02x}");
    }
    out
}

/// Verifies GitHub's `X-Hub-Signature-256` header against `body` and `secret`
/// using constant-time byte comparison. Empty secrets always fail closed.
pub fn verify_github_signature(secret: &str, body: &[u8], header: Option<&str>) -> bool {
    if secret.is_empty() {
        return false;
    }
    let Some(sig) = header.map(str::trim) else {
        return false;
    };
    let Some(hex_part) = sig.strip_prefix("sha256=") else {
        return false;
    };
    let Some(given) = decode_hex_32(hex_part) else {
        return false;
    };
    let Ok(mut mac) = HmacSha256::new_from_slice(secret.as_bytes()) else {
        return false;
    };
    mac.update(body);
    let expected = mac.finalize().into_bytes();
    constant_time_eq(&expected, &given)
}

/// Verifies an `Authorization: Bearer <token>` header against `expected` using
/// constant-time comparison. Empty expected secrets always fail closed.
pub fn verify_bearer(expected: &str, auth_header: Option<&str>) -> bool {
    if expected.is_empty() {
        return false;
    }
    let Some(raw) = auth_header.map(str::trim) else {
        return false;
    };
    let Some((scheme, token)) = raw.split_once(' ') else {
        return false;
    };
    if !scheme.eq_ignore_ascii_case("bearer") {
        return false;
    }
    constant_time_eq(token.trim().as_bytes(), expected.as_bytes())
}

fn decode_hex_32(hex: &str) -> Option<[u8; 32]> {
    let bytes = hex.as_bytes();
    if bytes.len() != 64 {
        return None;
    }
    let mut out = [0u8; 32];
    let (chunks, _) = bytes.as_chunks::<2>();
    for (slot, &[hi_b, lo_b]) in out.iter_mut().zip(chunks) {
        let hi = hex_nibble(hi_b)?;
        let lo = hex_nibble(lo_b)?;
        *slot = (hi << 4) | lo;
    }
    Some(out)
}

fn hex_nibble(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_github_docs_hmac_sha256_vector() {
        // Official GitHub webhook verification test vector.
        let sig = "sha256=757107ea0eb2509fc211221cce984b8a37570b6d7586c22c46f4379c8b043e17";
        assert_eq!(
            sign_github_webhook("It's a Secret to Everybody", b"Hello, World!"),
            sig
        );
        assert!(verify_github_signature(
            "It's a Secret to Everybody",
            b"Hello, World!",
            Some(sig)
        ));
        // Uppercase hex is also accepted.
        let upper = format!(
            "sha256={}",
            sig.trim_start_matches("sha256=").to_ascii_uppercase()
        );
        assert!(verify_github_signature(
            "It's a Secret to Everybody",
            b"Hello, World!",
            Some(&upper)
        ));
    }

    #[test]
    fn rejects_missing_malformed_or_wrong_signatures() {
        let secret = "top-secret";
        let body = br#"{"action":"opened"}"#;
        let valid = sign_github_webhook(secret, body);
        assert!(verify_github_signature(secret, body, Some(&valid)));
        assert!(!verify_github_signature("", body, Some(&valid)));
        assert!(!verify_github_signature(secret, body, None));
        assert!(!verify_github_signature(
            secret,
            body,
            Some("sha1=deadbeef")
        ));
        assert!(!verify_github_signature(
            secret,
            body,
            Some("sha256=nothex")
        ));
        assert!(!verify_github_signature(secret, b"tampered", Some(&valid)));
        assert!(!verify_github_signature("other-secret", body, Some(&valid)));
    }

    #[test]
    fn verifies_bearer_tokens_and_fails_closed_on_empty() {
        assert!(verify_bearer("s3cr3t", Some("Bearer s3cr3t")));
        assert!(verify_bearer("s3cr3t", Some("bearer s3cr3t")));
        assert!(!verify_bearer("s3cr3t", Some("Basic s3cr3t")));
        assert!(!verify_bearer("s3cr3t", Some("Bearer wrong")));
        assert!(!verify_bearer("s3cr3t", None));
        assert!(!verify_bearer("", Some("Bearer ")));
        assert!(!verify_bearer("", None));
    }
}
