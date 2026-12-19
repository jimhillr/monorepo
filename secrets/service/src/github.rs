//! GitHub App tokens: the App JWT and the installation token request
//! (forge plan section 2.1). Pure, so `cargo test` checks it natively. The
//! RS256 signature itself is made by the Workers runtime's WebCrypto in
//! `glue`, not by a Rust RSA crate (the `rsa` crate has an open timing
//! advisory, RUSTSEC-2023-0071).

use base64::Engine;
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};

/// The repository the agent's tokens are limited to.
pub const OWNER: &str = "jimhillr";
pub const REPO: &str = "monorepo";
/// The monorepo on GitLab, URL-encoded for the API.
pub const GITLAB_PROJECT: &str = "jim.hill.r%2Fmonorepo";

/// The key as PKCS#8 DER, which WebCrypto imports. GitHub downloads PKCS#1
/// (`BEGIN RSA PRIVATE KEY`), which is wrapped; PKCS#8 passes through.
pub fn pkcs8_der(pem: &str) -> Result<Vec<u8>, String> {
    let bad = || "GITHUB_APP_KEY is not an RSA private key".to_string();
    let pem = pem.trim();
    let (label, rest) = pem
        .strip_prefix("-----BEGIN ")
        .and_then(|r| r.split_once("-----"))
        .ok_or_else(bad)?;
    let end = format!("-----END {label}-----");
    let body = rest.trim().strip_suffix(end.as_str()).ok_or_else(bad)?;
    let b64: String = body.chars().filter(|c| !c.is_whitespace()).collect();
    let der = STANDARD.decode(b64).map_err(|_| bad())?;
    match label {
        "PRIVATE KEY" => Ok(der),
        "RSA PRIVATE KEY" => Ok(wrap_pkcs1(&der)),
        _ => Err(bad()),
    }
}

/// DER length bytes.
fn der_len(n: usize) -> Vec<u8> {
    if n < 0x80 {
        // Fits in one byte by the check above.
        return vec![u8::try_from(n).unwrap_or(0)];
    }
    let bytes: Vec<u8> = n
        .to_be_bytes()
        .into_iter()
        .skip_while(|b| *b == 0)
        .collect();
    let mut out = vec![0x80 | u8::try_from(bytes.len()).unwrap_or(0)];
    out.extend(bytes);
    out
}

fn der(tag: u8, content: &[u8]) -> Vec<u8> {
    let mut out = vec![tag];
    out.extend(der_len(content.len()));
    out.extend_from_slice(content);
    out
}

/// PKCS#8 `PrivateKeyInfo` around a PKCS#1 `RSAPrivateKey`: version 0, the
/// rsaEncryption algorithm with NULL parameters, and the key as an octet
/// string.
pub fn wrap_pkcs1(pkcs1: &[u8]) -> Vec<u8> {
    // SEQUENCE { OID 1.2.840.113549.1.1.1, NULL }
    const ALG: [u8; 15] = [
        0x30, 0x0d, 0x06, 0x09, 0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x01, 0x01, 0x01, 0x05, 0x00,
    ];
    let mut content = vec![0x02, 0x01, 0x00];
    content.extend_from_slice(&ALG);
    content.extend(der(0x04, pkcs1));
    der(0x30, &content)
}

/// The JWT's signed part: header and claims, issued a minute in the past
/// for clock skew and valid 9 minutes (GitHub's maximum is 10).
pub fn jwt_signing_input(app_id: &str, now: u64) -> String {
    let header = URL_SAFE_NO_PAD.encode(br#"{"alg":"RS256","typ":"JWT"}"#);
    let claims = serde_json::json!({
        "iat": now.saturating_sub(60),
        "exp": now + 540,
        "iss": app_id,
    });
    format!("{header}.{}", URL_SAFE_NO_PAD.encode(claims.to_string()))
}

/// The whole JWT, given the RS256 signature over the signing input.
pub fn jwt(signing_input: &str, signature: &[u8]) -> String {
    format!("{signing_input}.{}", URL_SAFE_NO_PAD.encode(signature))
}

/// The body of `POST /app/installations/{id}/access_tokens` for the agent:
/// one repository, with `workflows: write` enabled so agents can open GitHub
/// PRs touching `.github/workflows/` (protected by Jim's required review).
/// Still no Administration, Secrets or Environments.
pub fn agent_token_request() -> serde_json::Value {
    serde_json::json!({
        "repositories": [REPO],
        "permissions": {
            "contents": "write",
            "workflows": "write",
            "pull_requests": "write",
            "issues": "write",
            "checks": "read",
            "statuses": "read",
            "actions": "read",
            "metadata": "read",
        }
    })
}

/// What secret management returns: the token and when it expires. The token goes
/// to the caller only, never to a log.
#[derive(Debug, serde::Deserialize, serde::Serialize)]
pub struct Minted {
    pub token: String,
    pub expires_at: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pem(label: &str, der: &[u8]) -> String {
        format!(
            "-----BEGIN {label}-----\n{}\n-----END {label}-----\n",
            STANDARD.encode(der)
        )
    }

    #[test]
    fn signing_input_names_the_app() {
        let input = jwt_signing_input("12345", 1_000_000);
        let (h, c) = input.split_once('.').unwrap_or_default();
        let header = URL_SAFE_NO_PAD.decode(h).unwrap_or_default();
        assert_eq!(header, br#"{"alg":"RS256","typ":"JWT"}"#);
        let claims: serde_json::Value =
            serde_json::from_slice(&URL_SAFE_NO_PAD.decode(c).unwrap_or_default())
                .unwrap_or_default();
        assert_eq!(claims["iss"], "12345");
        assert_eq!(claims["iat"], 999_940);
        assert_eq!(claims["exp"], 1_000_540);
        assert_eq!(jwt("a.b", &[0xfb, 0xff]), "a.b.-_8");
    }

    #[test]
    fn wraps_pkcs1_in_pkcs8() {
        // A 2048-bit PKCS#1 key is about 1190 bytes: long-form lengths.
        let inner = vec![0x30; 1190];
        let w = pkcs8_der(&pem("RSA PRIVATE KEY", &inner)).unwrap_or_default();
        // 1212 = 3 (version) + 15 (algorithm) + 4 + 1190 (octet string)
        assert_eq!(&w[..4], &[0x30, 0x82, 0x04, 0xbc]);
        assert_eq!(&w[4..7], &[0x02, 0x01, 0x00]);
        assert_eq!(&w[7..9], &[0x30, 0x0d]);
        assert_eq!(&w[22..26], &[0x04, 0x82, 0x04, 0xa6]);
        assert_eq!(&w[26..], inner.as_slice());
        assert_eq!(w.len(), 1216);
    }

    #[test]
    fn pkcs8_passes_through_and_junk_fails() {
        let der = vec![1, 2, 3];
        assert_eq!(pkcs8_der(&pem("PRIVATE KEY", &der)), Ok(der));
        assert!(pkcs8_der("not a key").is_err());
        assert!(pkcs8_der(&pem("PUBLIC KEY", &[1])).is_err());
        let junk = "-----BEGIN RSA PRIVATE KEY-----\n!!\n-----END RSA PRIVATE KEY-----";
        assert!(pkcs8_der(junk).is_err());
    }

    #[test]
    fn short_lengths_are_one_byte() {
        assert_eq!(der_len(5), vec![5]);
        assert_eq!(der_len(0x80), vec![0x81, 0x80]);
        assert_eq!(der_len(0x1234), vec![0x82, 0x12, 0x34]);
    }

    #[test]
    fn agent_token_is_one_repo_and_no_admin() {
        let r = agent_token_request();
        assert_eq!(r["repositories"], serde_json::json!(["monorepo"]));
        let p = r["permissions"].as_object().cloned().unwrap_or_default();
        for banned in ["administration", "secrets", "environments"] {
            assert!(!p.contains_key(banned), "{banned}");
        }
        assert_eq!(p["contents"], "write");
        assert_eq!(p["workflows"], "write");
    }
}
