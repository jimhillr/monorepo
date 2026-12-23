//! Read-only GitHub App authentication and strict route allowlist for Pane
//! (`forge/docs/plans/2026-12-private-github.md`, Phase 6).
//!
//! Pure RS256 JWT construction, PKCS#1 -> PKCS#8 DER conversion for WebCrypto
//! (`crypto.subtle` in `lib.rs`), least-privilege read-only installation token
//! request, and the five allowlisted read-only GitHub API paths Pane uses.

use serde_json::{Value, json};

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
pub fn jwt_signing_input(app_id: &str, now_s: u64) -> String {
    let header = r#"{"alg":"RS256","typ":"JWT"}"#;
    let payload = format!(
        r#"{{"iat":{},"exp":{},"iss":"{app_id}"}}"#,
        now_s.saturating_sub(60),
        now_s.saturating_add(540)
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
    const VERSION_AND_ALGO: &[u8] = &[
        0x02, 0x01, 0x00, 0x30, 0x0d, 0x06, 0x09, 0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x01, 0x01,
        0x01, 0x05, 0x00,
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

/// Builds the strictly read-only `POST /app/installations/{id}/access_tokens`
/// request body for Pane, scoped to a single repository.
#[must_use]
pub fn read_only_token_request(repo_name: &str) -> Value {
    json!({
        "repositories": [repo_name],
        "permissions": {
            "contents": "read",
            "pull_requests": "read",
            "checks": "read",
            "metadata": "read",
        }
    })
}

/// Like [`read_only_token_request`], but only what the health lights need
/// (pane decision 0003): read the workflow runs, nothing else. Asked for on
/// its own so a missing Actions permission on the App greys the lights
/// without breaking the other `/api/github/*` routes.
#[must_use]
pub fn actions_token_request(repo_name: &str) -> Value {
    json!({
        "repositories": [repo_name],
        "permissions": {
            "actions": "read",
            "metadata": "read",
        }
    })
}

/// The GitHub API path for the latest finished run of `workflow` on `main`,
/// or `None` when `workflow` isn't a plain workflow file name.
#[must_use]
pub fn latest_main_run_path(repo: &str, workflow: &str) -> Option<String> {
    let ok = (workflow.ends_with(".yml") || workflow.ends_with(".yaml"))
        && workflow
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
        && !workflow.contains("..");
    ok.then(|| {
        format!(
            "/repos/{repo}/actions/workflows/{workflow}/runs?branch=main&status=completed&exclude_pull_requests=true&per_page=1"
        )
    })
}

/// Maps an `/api/github/<rest>` subpath + optional query string to the exact
/// read-only GitHub REST API path for `repo` (e.g. `"jimhillr/monorepo"`).
/// Returns `None` for any disallowed route or malformed parameter.
#[must_use]
pub fn allowlisted_github_path(repo: &str, subpath: &str, query: Option<&str>) -> Option<String> {
    let encoded_repo = repo.replace('/', "%2F");
    match subpath {
        "/pulls" => Some(format!("/repos/{repo}/pulls?state=open&per_page=100")),
        "/ready" => Some(format!(
            "/search/issues?q=repo%3A{encoded_repo}+is%3Apr+is%3Aopen+review%3Arequired+status%3Asuccess&per_page=100"
        )),
        "/merged" => {
            let since = param(query?, "since")?;
            let page = parse_page(param(query?, "page"))?;
            if !is_iso_date(since) {
                return None;
            }
            Some(format!(
                "/search/issues?q=repo%3A{encoded_repo}+is%3Apr+is%3Amerged+merged%3A%3E%3D{since}&per_page=100&page={page}"
            ))
        }
        "/commits" => {
            let since = param(query?, "since")?;
            let page = parse_page(param(query?, "page"))?;
            if !is_iso_date(since) {
                return None;
            }
            Some(format!(
                "/repos/{repo}/commits?sha=main&since={since}T00%3A00%3A00Z&per_page=100&page={page}"
            ))
        }
        other => {
            let num_str = other.strip_prefix("/reviews/")?;
            if num_str.is_empty() || !num_str.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            let number: u64 = num_str.parse().ok()?;
            (number > 0).then(|| format!("/repos/{repo}/pulls/{number}/reviews?per_page=100"))
        }
    }
}

fn param<'a>(query: &'a str, key: &str) -> Option<&'a str> {
    query.split('&').find_map(|pair| {
        let (k, v) = pair.split_once('=')?;
        (k == key).then_some(v)
    })
}

fn parse_page(raw: Option<&str>) -> Option<u32> {
    let page: u32 = match raw {
        Some(s) => s.parse().ok()?,
        None => 1,
    };
    (1..=20).contains(&page).then_some(page)
}

fn is_iso_date(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 10
        && b[4] == b'-'
        && b[7] == b'-'
        && b.iter()
            .enumerate()
            .all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn actions_token_reads_runs_only() {
        let body = actions_token_request("monorepo");
        assert_eq!(body["repositories"], json!(["monorepo"]));
        assert_eq!(
            body["permissions"],
            json!({ "actions": "read", "metadata": "read" })
        );
    }

    #[test]
    fn latest_run_path_takes_only_workflow_files() {
        assert_eq!(
            latest_main_run_path("o/r", "push-main.yml").as_deref(),
            Some(
                "/repos/o/r/actions/workflows/push-main.yml/runs?branch=main&status=completed&exclude_pull_requests=true&per_page=1"
            )
        );
        for bad in ["push-main", "../x.yml", "a/b.yml", "a?b.yml", ".."] {
            assert_eq!(latest_main_run_path("o/r", bad), None, "{bad}");
        }
    }

    #[test]
    fn token_request_is_read_only_and_single_repo() {
        let body = read_only_token_request("monorepo");
        assert_eq!(body["repositories"], json!(["monorepo"]));
        let perms = body["permissions"].as_object().cloned().unwrap_or_default();
        assert_eq!(perms.len(), 4);
        for (k, v) in perms {
            assert_eq!(v, "read", "permission {k} must be read-only");
        }
    }

    #[test]
    fn maps_all_five_pane_routes_and_rejects_everything_else() {
        let repo = "jimhillr/monorepo";
        assert_eq!(
            allowlisted_github_path(repo, "/pulls", None).as_deref(),
            Some("/repos/jimhillr/monorepo/pulls?state=open&per_page=100")
        );
        assert_eq!(
            allowlisted_github_path(repo, "/ready", None).as_deref(),
            Some(
                "/search/issues?q=repo%3Ajimhillr%2Fmonorepo+is%3Apr+is%3Aopen+review%3Arequired+status%3Asuccess&per_page=100"
            )
        );
        assert_eq!(
            allowlisted_github_path(repo, "/merged", Some("since=2026-12-01&page=2")).as_deref(),
            Some(
                "/search/issues?q=repo%3Ajimhillr%2Fmonorepo+is%3Apr+is%3Amerged+merged%3A%3E%3D2026-12-01&per_page=100&page=2"
            )
        );
        assert_eq!(
            allowlisted_github_path(repo, "/commits", Some("since=2026-12-01&page=1")).as_deref(),
            Some(
                "/repos/jimhillr/monorepo/commits?sha=main&since=2026-12-01T00%3A00%3A00Z&per_page=100&page=1"
            )
        );
        assert_eq!(
            allowlisted_github_path(repo, "/reviews/42", None).as_deref(),
            Some("/repos/jimhillr/monorepo/pulls/42/reviews?per_page=100")
        );
        assert_eq!(allowlisted_github_path(repo, "/secrets", None), None);
        assert_eq!(allowlisted_github_path(repo, "/reviews/0", None), None);
        assert_eq!(
            allowlisted_github_path(repo, "/merged", Some("since=bad&page=1")),
            None
        );
    }

    #[test]
    fn encodes_jwt_and_wraps_pkcs1_key() {
        let input = jwt_signing_input("5981137", 1_700_000_000);
        assert!(input.contains('.'));
        assert_eq!(jwt("a.b", &[0xfb, 0xff]), "a.b.-_8");
        let pem = "-----BEGIN RSA PRIVATE KEY-----\nAQID\n-----END RSA PRIVATE KEY-----";
        let der = pkcs8_der(pem).unwrap_or_default();
        assert_eq!(der.first().copied(), Some(0x30));
        assert!(der.ends_with(&[1, 2, 3]));
        assert!(pkcs8_der("not-a-pem").is_err());
    }
}
