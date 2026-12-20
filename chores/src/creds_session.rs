//! Browser-approved secrets session cache (`~/.cache/jimhillr/creds/session.json`),
//! device-code login (`chores creds login`), and automatic rotating refresh
//! (24-hour access token, 5-day absolute maximum lifetime).

use std::io::Write;
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};

use crate::creds::{post_raw, secrets_url};

/// Refresh a 24-hour session access token when under 10 minutes remain.
pub const REFRESH_MARGIN_SECS: u64 = 10 * 60;

/// Stored session credentials for `jimhillr-secrets` (mode 0600, never printed).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SessionCreds {
    pub session_id: String,
    pub access_token: String,
    pub access_expires_at: u64,
    pub refresh_token: String,
    pub hard_expires_at: u64,
}

/// Decision for how to authenticate the next secrets request from cached creds.
#[derive(Debug, PartialEq, Eq)]
pub enum SessionAuth<'a> {
    Usable(&'a str),
    NeedsRefresh(&'a str),
    Expired,
}

/// Pure check of whether cached session creds are usable, need refresh, or hit
/// the 5-day hard expiry.
pub fn session_auth(creds: &SessionCreds, now: u64) -> SessionAuth<'_> {
    if now >= creds.hard_expires_at {
        return SessionAuth::Expired;
    }
    if !creds.access_token.is_empty() && now + REFRESH_MARGIN_SECS < creds.access_expires_at {
        return SessionAuth::Usable(&creds.access_token);
    }
    if !creds.refresh_token.is_empty() {
        return SessionAuth::NeedsRefresh(&creds.refresh_token);
    }
    SessionAuth::Expired
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

fn session_path() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cache")))?;
    Some(base.join("jimhillr/creds/session.json"))
}

fn read_session() -> Option<SessionCreds> {
    let p = session_path()?;
    serde_json::from_str(&std::fs::read_to_string(p).ok()?).ok()
}

fn write_session(creds: &SessionCreds) -> Result<()> {
    let Some(p) = session_path() else {
        return Ok(());
    };
    if let Some(dir) = p.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let mut opts = std::fs::OpenOptions::new();
    opts.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut opts, 0o600);
    opts.open(&p)?
        .write_all(serde_json::to_string(creds)?.as_bytes())?;
    Ok(())
}

pub(crate) fn erase_session() {
    if let Some(p) = session_path() {
        let _ = std::fs::remove_file(p);
    }
}

/// Parse a secret management service response from `/device/poll` or `/device/refresh`.
pub fn parse_issued(v: &serde_json::Value) -> Result<SessionCreds> {
    let session_id = v["session_id"].as_str().unwrap_or_default().to_string();
    let access_token = v["access_token"].as_str().unwrap_or_default().to_string();
    let refresh_token = v["refresh_token"].as_str().unwrap_or_default().to_string();
    let access_expires_at = v["access_expires_at"].as_u64().unwrap_or(0);
    let hard_expires_at = v["hard_expires_at"].as_u64().unwrap_or(0);
    if session_id.is_empty() || access_token.is_empty() || refresh_token.is_empty() {
        bail!("secret management answered with incomplete session credentials");
    }
    Ok(SessionCreds {
        session_id,
        access_token,
        access_expires_at,
        refresh_token,
        hard_expires_at,
    })
}

/// Resolve a cached secrets session bearer token, refreshing automatically when
/// the 24-hour access token nears expiry (within the 5-day hard cap).
pub fn bearer_for_secrets() -> Result<Option<String>> {
    let Some(creds) = read_session() else {
        return Ok(None);
    };
    match session_auth(&creds, now_secs()) {
        SessionAuth::Usable(tok) => Ok(Some(tok.to_string())),
        SessionAuth::Expired => {
            erase_session();
            bail!("secrets session reached its 5-day maximum lifetime; run `chores creds login`");
        }
        SessionAuth::NeedsRefresh(rt) => {
            let body = serde_json::json!({ "refresh_token": rt }).to_string();
            let (out, status) =
                post_raw(&format!("{}/device/refresh", secrets_url()), None, &body)?;
            let v: serde_json::Value = serde_json::from_str(&out).unwrap_or_default();
            if status != 200 {
                let why = v["error"].as_str().unwrap_or("refresh refused");
                if status == 401 || status == 403 {
                    erase_session();
                }
                bail!("secrets session refresh failed ({status}): {why}; run `chores creds login`");
            }
            let next = parse_issued(&v)?;
            write_session(&next)?;
            Ok(Some(next.access_token))
        }
    }
}

/// Interactive device-code login: prints the Cloudflare Access approval URL
/// and polls until approved, saving the 24h/5d session pair to `session.json`.
pub fn login(label: Option<&str>, timeout_secs: u64) -> Result<()> {
    let base = secrets_url();
    let start_body = serde_json::json!({
        "label": label.unwrap_or("agent-session"),
    })
    .to_string();
    let (out, status) = post_raw(&format!("{base}/device/start"), None, &start_body)?;
    let v: serde_json::Value = serde_json::from_str(&out).unwrap_or_default();
    if status != 200 {
        let why = v["error"].as_str().unwrap_or("no answer");
        bail!("secret management refused session start ({status}): {why}");
    }
    let device_code = v["device_code"].as_str().unwrap_or_default();
    let user_code = v["user_code"].as_str().unwrap_or_default();
    let url = v["verification_url"].as_str().unwrap_or_default();
    let interval = v["interval"].as_u64().unwrap_or(3).clamp(1, 15);
    if device_code.is_empty() || user_code.is_empty() || url.is_empty() {
        bail!("secret management answered with incomplete device authorization data");
    }

    eprintln!("Approve this session in your browser:");
    eprintln!("  URL:  {url}");
    eprintln!("  Code: {user_code}");
    eprintln!("Waiting for approval...");

    let deadline = now_secs().saturating_add(timeout_secs);
    let poll_body = serde_json::json!({ "device_code": device_code }).to_string();
    loop {
        if now_secs() >= deadline {
            bail!("timed out waiting for browser approval; run `chores creds login` again");
        }
        std::thread::sleep(Duration::from_secs(interval));
        let (poll_out, poll_status) = post_raw(&format!("{base}/device/poll"), None, &poll_body)?;
        if poll_status == 202 {
            continue;
        }
        let pv: serde_json::Value = serde_json::from_str(&poll_out).unwrap_or_default();
        if poll_status == 200 && pv["status"].as_str() == Some("approved") {
            let creds = parse_issued(&pv)?;
            write_session(&creds)?;
            println!(
                "creds: session {} active (24h access token, refreshable up to 5 days)",
                creds.session_id
            );
            return Ok(());
        }
        let why = pv["error"].as_str().unwrap_or("session expired");
        bail!("session approval failed ({poll_status}): {why}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(access_exp: u64, hard_exp: u64) -> SessionCreds {
        SessionCreds {
            session_id: "s1".to_string(),
            access_token: "at-1".to_string(),
            access_expires_at: access_exp,
            refresh_token: "rt-1".to_string(),
            hard_expires_at: hard_exp,
        }
    }

    #[test]
    fn selects_usable_refresh_or_expired() {
        let c = sample(2_000, 10_000);
        assert_eq!(session_auth(&c, 1_000), SessionAuth::Usable("at-1"));
        assert_eq!(
            session_auth(&c, 2_000 - REFRESH_MARGIN_SECS),
            SessionAuth::NeedsRefresh("rt-1")
        );
        assert_eq!(session_auth(&c, 5_000), SessionAuth::NeedsRefresh("rt-1"));
        assert_eq!(session_auth(&c, 10_000), SessionAuth::Expired);
    }

    #[test]
    fn parses_issued_session_and_rejects_incomplete() {
        let ok = parse_issued(&serde_json::json!({
            "session_id": "s1",
            "access_token": "a",
            "refresh_token": "r",
            "access_expires_at": 100,
            "hard_expires_at": 500,
        }));
        assert!(ok.is_ok());
        assert!(parse_issued(&serde_json::json!({"session_id": "s1"})).is_err());
    }
}
