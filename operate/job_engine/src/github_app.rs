//! GitHub App authentication helpers for `operate/job_engine` (forge decision
//! 0005: integrations use GitHub Apps, never static tokens).
//!
//! Pure RS256 JWT construction, PKCS#1 -> PKCS#8 DER conversion for WebCrypto
//! (`crypto.subtle` in `glue.rs`), and least-privilege per-job installation
//! token permission requests.

use serde_json::{Value, json};

use crate::runner::CommandKind;

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// Encodes `bytes` as unpadded base64url (RFC 4648).
#[must_use]
pub fn b64url(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let n = chunk
            .iter()
            .enumerate()
            .fold(0u32, |acc, (i, b)| acc | (u32::from(*b) << (16 - 8 * i)));
        for i in 0..=chunk.len() {
            let c = B64[((n >> (18 - 6 * i)) & 63) as usize];
            out.push(match c {
                b'+' => '-',
                b'/' => '_',
                c => char::from(c),
            });
        }
    }
    out
}

/// Decodes standard base64 text, ignoring ASCII whitespace and `=` padding.
pub fn b64_decode(text: &str) -> Result<Vec<u8>, String> {
    let mut out = Vec::with_capacity(text.len() * 3 / 4);
    let (mut acc, mut bits) = (0u32, 0u32);
    for c in text
        .bytes()
        .filter(|c| !c.is_ascii_whitespace() && *c != b'=')
    {
        let v = B64
            .iter()
            .position(|x| *x == c)
            .ok_or_else(|| "invalid base64 in PEM key".to_string())?;
        acc = (acc << 6) | u32::try_from(v).unwrap_or(0);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(u8::try_from((acc >> bits) & 0xff).unwrap_or(0));
        }
    }
    Ok(out)
}

/// Builds the RS256 JWT `header.payload` signing input (1 min back for clock
/// drift, valid 9 min).
#[must_use]
pub fn jwt_signing_input(app_id: &str, now_s: i64) -> String {
    let header = r#"{"alg":"RS256","typ":"JWT"}"#;
    let payload = format!(
        r#"{{"iat":{},"exp":{},"iss":"{app_id}"}}"#,
        now_s - 60,
        now_s + 540
    );
    format!(
        "{}.{}",
        b64url(header.as_bytes()),
        b64url(payload.as_bytes())
    )
}

/// Combines the signing input and raw RS256 signature into a compact JWT.
#[must_use]
pub fn jwt(signing_input: &str, signature: &[u8]) -> String {
    format!("{signing_input}.{}", b64url(signature))
}

fn der_len(len: usize) -> Vec<u8> {
    if len < 0x80 {
        vec![len as u8]
    } else if len <= 0xff {
        vec![0x81, len as u8]
    } else {
        vec![0x82, (len >> 8) as u8, (len & 0xff) as u8]
    }
}

/// Converts a GitHub App PEM private key (`BEGIN RSA PRIVATE KEY` PKCS#1 or
/// `BEGIN PRIVATE KEY` PKCS#8) into PKCS#8 DER bytes for WebCrypto import.
pub fn pkcs8_der(pem: &str) -> Result<Vec<u8>, String> {
    let body = |label: &str| -> Option<&str> {
        let start = format!("-----BEGIN {label}-----");
        let end = format!("-----END {label}-----");
        let from = pem.find(&start)? + start.len();
        let to = pem[from..].find(&end)? + from;
        Some(&pem[from..to])
    };
    if let Some(b) = body("PRIVATE KEY") {
        return b64_decode(b);
    }
    let pkcs1 = body("RSA PRIVATE KEY")
        .ok_or_else(|| "PEM must contain PRIVATE KEY or RSA PRIVATE KEY".to_string())?;
    let inner = b64_decode(pkcs1)?;
    // PKCS#8 PrivateKeyInfo wrapping PKCS#1 RSAPrivateKey:
    // SEQUENCE { INTEGER 0, AlgorithmIdentifier(rsaEncryption, NULL), OCTET STRING inner }
    const VERSION_AND_ALGO: &[u8] = &[
        0x02, 0x01, 0x00, // version = 0
        0x30, 0x0d, // AlgorithmIdentifier SEQUENCE
        0x06, 0x09, 0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x01, 0x01, 0x01, // rsaEncryption
        0x05, 0x00, // NULL
    ];
    let mut octet = Vec::with_capacity(1 + 3 + inner.len());
    octet.push(0x04);
    octet.extend_from_slice(&der_len(inner.len()));
    octet.extend_from_slice(&inner);

    let total = VERSION_AND_ALGO.len() + octet.len();
    let mut seq = Vec::with_capacity(1 + 3 + total);
    seq.push(0x30);
    seq.extend_from_slice(&der_len(total));
    seq.extend_from_slice(VERSION_AND_ALGO);
    seq.extend_from_slice(&octet);
    Ok(seq)
}

/// Builds the least-privilege `POST /app/installations/{id}/access_tokens`
/// body for a specific job command, scoped to a single repository.
#[must_use]
pub fn installation_token_request(repo_name: &str, kind: CommandKind) -> Value {
    let permissions = match kind {
        CommandKind::GithubPruneCaches => json!({
            "actions": "write",
            "metadata": "read",
        }),
        CommandKind::GithubDeleteBranches => json!({
            "contents": "write",
            "pull_requests": "read",
            "metadata": "read",
        }),
        CommandKind::HealthPing => json!({
            "metadata": "read",
        }),
    };
    json!({
        "repositories": [repo_name],
        "permissions": permissions,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_minimal_per_job_token_requests() {
        let prune = installation_token_request("monorepo", CommandKind::GithubPruneCaches);
        assert_eq!(prune["repositories"], json!(["monorepo"]));
        assert_eq!(prune["permissions"]["actions"], "write");
        assert!(prune["permissions"].get("contents").is_none());
        assert!(prune["permissions"].get("workflows").is_none());

        let branches = installation_token_request("monorepo", CommandKind::GithubDeleteBranches);
        assert_eq!(branches["permissions"]["contents"], "write");
        assert_eq!(branches["permissions"]["pull_requests"], "read");
        assert!(branches["permissions"].get("actions").is_none());
        assert!(branches["permissions"].get("administration").is_none());
    }

    #[test]
    fn encodes_jwt_and_wraps_pkcs1_key() {
        let input = jwt_signing_input("5979234", 1_700_000_000);
        assert!(input.contains('.'));
        assert_eq!(jwt("a.b", &[0xfb, 0xff]), "a.b.-_8");

        let pem = "-----BEGIN RSA PRIVATE KEY-----\nAQID\n-----END RSA PRIVATE KEY-----";
        let der = pkcs8_der(pem).unwrap();
        assert_eq!(der[0], 0x30);
        assert!(der.ends_with(&[1, 2, 3]));
        assert!(pkcs8_der("not-a-pem").is_err());
    }
}
