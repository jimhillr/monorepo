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

/// The body of `POST /app/installations/{id}/access_tokens` for the relay:
/// one repository, with `workflows: write` enabled so agents can open GitHub
/// PRs touching `.github/workflows/` (protected by Jim's required review).
/// Still no Administration, Secrets or Environments. This token never
/// leaves the Worker: the relay refuses main and tags (`git_relay.rs`), so
/// sessions can't write main even when GitHub doesn't enforce the `Main`
/// ruleset (a private repository on GitHub Free).
pub fn relay_token_request() -> serde_json::Value {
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

/// The body for the token `POST /mint {"host":"github.com"}` hands an agent
/// session: the same App and repository as [`relay_token_request`], but
/// read only. A session clones, fetches and reads pull requests, checks and
/// Actions with it; every write goes through the relay
/// ([forge decision 0014](../../../forge/docs/decisions/0014-app-only-push-through-broker.md)).
pub fn session_token_request() -> serde_json::Value {
    serde_json::json!({
        "repositories": [REPO],
        "permissions": {
            "contents": "read",
            "pull_requests": "read",
            "checks": "read",
            "statuses": "read",
            "actions": "read",
            "metadata": "read",
        }
    })
}

/// The body of `POST /app/installations/{id}/access_tokens` for the git 429
/// probe (`forge/probe`, forge issue `github-git-429-probe`): the same App
/// and repository as [`relay_token_request`], but read only, since the probe
/// only reads `info/refs`. A probe token can't push, open a pull request or
/// read Actions.
pub fn probe_token_request() -> serde_json::Value {
    serde_json::json!({
        "repositories": [REPO],
        "permissions": {
            "contents": "read",
            "metadata": "read",
        }
    })
}

/// The same for the weekly drift check on the job runner
/// (`operate/job_runner`), from the read-only `jimhillr-infra-read` App: it
/// compares the repository's settings and rulesets with the code, so it reads
/// them and nothing else, not even the code.
pub fn infra_read_token_request() -> serde_json::Value {
    serde_json::json!({
        "repositories": [REPO],
        "permissions": {
            "administration": "read",
            "metadata": "read",
        }
    })
}

/// What secret management returns: the token and when it expires. The token goes
/// to the caller only, never to a log.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct Minted {
    pub token: String,
    pub expires_at: String,
}

/// The relay reuses a cached installation token while more than this is
/// left (GitHub's App guidance: cache tokens, don't mint per request).
pub const RELAY_MARGIN_SECS: u64 = 600;

/// `/mint` hands a cached token to a session only with more than this
/// left: `chores creds` keeps a token until ten minutes before it expires,
/// so a session gets at least twenty minutes of use from it.
pub const SESSION_MARGIN_SECS: u64 = 1800;

/// Unix seconds for a GitHub `expires_at` such as `2026-12-19T23:59:00Z`.
/// None for anything else, so an odd answer is never cached.
pub fn expires_secs(at: &str) -> Option<u64> {
    let b = at.as_bytes();
    if b.len() != 20 || b[4] != b'-' || b[7] != b'-' || b[10] != b'T' || b[19] != b'Z' {
        return None;
    }
    let n = |r: std::ops::Range<usize>| at.get(r)?.parse::<u64>().ok();
    let (y, mo, d) = (n(0..4)?, n(5..7)?, n(8..10)?);
    let (h, mi, s) = (n(11..13)?, n(14..16)?, n(17..19)?);
    if !(1..=12).contains(&mo) || !(1..=31).contains(&d) || h > 23 || mi > 59 || s > 60 {
        return None;
    }
    // Days from 1970-01-01 to y-mo-d (Howard Hinnant's civil algorithm).
    let (y, mo) = if mo <= 2 {
        (y - 1, mo + 9)
    } else {
        (y, mo - 3)
    };
    let era = y / 400;
    let yoe = y - era * 400;
    let doy = (153 * mo + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = (era * 146_097 + doe).checked_sub(719_468)?;
    Some(days * 86_400 + h * 3_600 + mi * 60 + s)
}

/// Whether a token that expires at `expires_at` (Unix seconds) can still
/// be handed out at `now` with more than `margin` seconds left.
pub fn reusable(expires_at: u64, now: u64, margin: u64) -> bool {
    expires_at > now + margin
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
    fn relay_token_is_one_repo_and_no_admin() {
        let r = relay_token_request();
        assert_eq!(r["repositories"], serde_json::json!(["monorepo"]));
        let p = r["permissions"].as_object().cloned().unwrap_or_default();
        for banned in ["administration", "secrets", "environments"] {
            assert!(!p.contains_key(banned), "{banned}");
        }
        assert_eq!(p["contents"], "write");
        assert_eq!(p["workflows"], "write");
    }

    #[test]
    fn session_token_only_reads() {
        let r = session_token_request();
        assert_eq!(r["repositories"], serde_json::json!(["monorepo"]));
        let p = r["permissions"].as_object().cloned().unwrap_or_default();
        assert!(p.values().all(|v| v == "read"), "{p:?}");
        for want in [
            "contents",
            "pull_requests",
            "checks",
            "statuses",
            "actions",
            "metadata",
        ] {
            assert_eq!(p.get(want).and_then(|v| v.as_str()), Some("read"), "{want}");
        }
        for banned in ["workflows", "issues", "administration", "secrets"] {
            assert!(!p.contains_key(banned), "{banned}");
        }
    }

    #[test]
    fn probe_token_only_reads() {
        let r = probe_token_request();
        assert_eq!(r["repositories"], serde_json::json!(["monorepo"]));
        let p = r["permissions"].as_object().cloned().unwrap_or_default();
        assert_eq!(p.len(), 2);
        assert!(p.values().all(|v| v == "read"), "{p:?}");
    }

    #[test]
    fn the_drift_token_only_reads_settings() {
        let r = infra_read_token_request();
        assert_eq!(r["repositories"], serde_json::json!(["monorepo"]));
        assert_eq!(
            r["permissions"],
            serde_json::json!({ "administration": "read", "metadata": "read" })
        );
    }

    #[test]
    fn reads_github_expiry_times() {
        assert_eq!(expires_secs("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(expires_secs("2000-03-01T00:00:00Z"), Some(951_868_800));
        assert_eq!(expires_secs("2026-12-19T23:59:00Z"), Some(1_797_724_740));
        assert_eq!(expires_secs("2026-12-19T23:59:00+00:00"), None);
        assert_eq!(expires_secs("2026-13-19T23:59:00Z"), None);
        assert_eq!(expires_secs(""), None);
    }

    #[test]
    fn reuses_a_token_until_the_margin_is_left() {
        assert!(reusable(10_000, 10_000 - 601, RELAY_MARGIN_SECS));
        assert!(!reusable(10_000, 10_000 - 600, RELAY_MARGIN_SECS));
        assert!(!reusable(10_000, 10_000 - 1_000, SESSION_MARGIN_SECS));
        assert!(!reusable(10_000, 20_000, RELAY_MARGIN_SECS));
    }
}
