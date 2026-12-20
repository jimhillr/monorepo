//! Browser-approved per-session tokens for agent environments without a
//! static secrets store (secrets decision 0002 option E).
//!
//! - Device authorization starts pending for 10 minutes (`PENDING_TTL_SECS`).
//! - Approval issues a 24-hour `access_token` (`ACCESS_TTL_SECS`) and a
//!   single-use rotating `refresh_token` capped at 5 days (`MAX_SESSION_SECS`).
//! - Only SHA-256 hashes of tokens are retained once claimed; replaying an
//!   already-rotated refresh token revokes the entire session.

use serde::{Deserialize, Serialize};

use crate::policy::key_matches;

/// Pending device authorization expires after 10 minutes.
pub const PENDING_TTL_SECS: u64 = 10 * 60;
/// Each session access token lasts 24 hours (clamped to `hard_expires_at`).
pub const ACCESS_TTL_SECS: u64 = 24 * 3600;
/// Maximum total lifetime of a browser-approved session, including refreshes.
pub const MAX_SESSION_SECS: u64 = 5 * 24 * 3600;
/// Maximum `/sessions/start` calls per hour across all callers.
pub const MAX_STARTS_PER_HOUR: u32 = 30;
/// Maximum stored session records before pruning oldest completed entries.
const MAX_STORED_RECORDS: usize = 200;
const START_WINDOW_SECS: u64 = 3600;
/// Unambiguous uppercase characters (no 0/O/1/I) for human-typed user codes.
const CODE_ALPHABET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";

/// Newly minted token pair (plaintext values for one-time delivery + hashes).
#[derive(Debug, Clone)]
pub struct TokenPair {
    pub access_token: String,
    pub access_hash: String,
    pub refresh_token: String,
    pub refresh_hash: String,
}

/// Parameters for starting a new pending session.
#[derive(Debug, Clone)]
pub struct StartInput {
    pub id: String,
    pub label: String,
    pub device_code_hash: String,
    pub user_code: String,
}

/// Lifecycle state of one browser-approved session.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SessionState {
    Pending {
        device_code_hash: String,
        user_code: String,
        expires_at: u64,
    },
    /// Approved in the browser and waiting for the CLI's single poll to claim
    /// the token pair; plaintext values are erased as soon as claimed.
    ApprovedUnclaimed {
        device_code_hash: String,
        claim_expires_at: u64,
        access_token: String,
        refresh_token: String,
        access_hash: String,
        refresh_hash: String,
        access_expires_at: u64,
        hard_expires_at: u64,
        approved_by: String,
        approved_at: u64,
    },
    Active {
        access_hash: String,
        refresh_hash: String,
        prev_refresh_hash: Option<String>,
        access_expires_at: u64,
        hard_expires_at: u64,
        approved_by: String,
        approved_at: u64,
        last_used_at: u64,
    },
    Revoked {
        reason: String,
        revoked_at: u64,
        approved_by: Option<String>,
    },
}

/// Stored record for one session.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SessionRecord {
    pub id: String,
    pub label: String,
    pub created_at: u64,
    pub state: SessionState,
}

/// Durable storage state for all secret management sessions.
#[derive(Debug, Default, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SessionStore {
    pub start_window: u64,
    pub starts_in_window: u32,
    pub records: Vec<SessionRecord>,
}

/// Non-secret view of a pending session shown on `/approve`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingView {
    pub id: String,
    pub label: String,
    pub user_code: String,
    pub expires_at: u64,
}

/// Non-secret summary of a session shown on `/sessions`.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct SessionSummary {
    pub id: String,
    pub label: String,
    pub status: String,
    pub approved_by: Option<String>,
    pub created_at: u64,
    pub access_expires_at: Option<u64>,
    pub hard_expires_at: Option<u64>,
    pub last_used_at: Option<u64>,
}

/// Returned to the CLI when a session is claimed or refreshed.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct IssuedSession {
    pub session_id: String,
    pub access_token: String,
    pub access_expires_at: u64,
    pub refresh_token: String,
    pub hard_expires_at: u64,
}

/// Result of `POST /sessions/poll`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PollOutcome {
    Pending,
    Approved(IssuedSession),
    ExpiredOrUnknown,
}

/// Error returned by `POST /sessions/refresh`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RefreshError {
    Invalid,
    Expired,
    Replayed(String),
}

/// Format 8 random bytes into an `XXXX-XXXX` user verification code.
#[must_use]
pub fn format_user_code(random_bytes: &[u8]) -> String {
    let chars: String = random_bytes
        .iter()
        .take(8)
        .map(|b| CODE_ALPHABET[usize::from(*b) % CODE_ALPHABET.len()] as char)
        .collect();
    if chars.len() == 8 {
        format!("{}-{}", &chars[..4], &chars[4..])
    } else {
        chars
    }
}

/// Normalize a user-typed code (`abcd 1234` -> `ABCD-1234`).
#[must_use]
pub fn normalize_user_code(input: &str) -> String {
    let clean: String = input
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_uppercase())
        .collect();
    if clean.len() == 8 {
        format!("{}-{}", &clean[..4], &clean[4..])
    } else {
        clean
    }
}

/// Strip control characters and bound a caller-supplied session label.
#[must_use]
pub fn sanitize_label(label: Option<&str>) -> String {
    let clean: String = label
        .unwrap_or_default()
        .chars()
        .filter(|c| !c.is_control())
        .collect::<String>()
        .trim()
        .chars()
        .take(80)
        .collect();
    if clean.is_empty() {
        "agent-session".to_string()
    } else {
        clean
    }
}

/// The custom domain browsers use to approve and manage secret management sessions
/// (avoids Safe Browsing false positives on `*.workers.dev`).
pub const PUBLIC_ORIGIN: &str = "https://secrets.jimhillr.com";

/// Build the browser approval URL returned by `POST /device/start`.
///
/// Always uses [`PUBLIC_ORIGIN`] unless a non-empty `PUBLIC_ORIGIN` override
/// is configured, so callers still reaching secret management on `*.workers.dev`
/// hand the user a `secrets.jimhillr.com` approval link.
#[must_use]
pub fn approval_url(public_origin: Option<&str>, user_code: &str) -> String {
    let origin = public_origin
        .map(str::trim)
        .filter(|s| s.starts_with("https://") || s.starts_with("http://localhost"))
        .unwrap_or(PUBLIC_ORIGIN)
        .trim_end_matches('/');
    format!("{origin}/admin/approve?code={user_code}")
}

/// Drop expired pending/unclaimed records and cap total stored history.
pub fn prune(store: &mut SessionStore, now: u64) {
    store.records.retain(|r| match &r.state {
        SessionState::Pending { expires_at, .. } => now < *expires_at,
        SessionState::ApprovedUnclaimed {
            claim_expires_at, ..
        } => now < *claim_expires_at,
        SessionState::Active {
            hard_expires_at, ..
        } => now < *hard_expires_at + 24 * 3600,
        SessionState::Revoked { revoked_at, .. } => now < *revoked_at + 7 * 24 * 3600,
    });
    if store.records.len() > MAX_STORED_RECORDS {
        let drop_n = store.records.len() - MAX_STORED_RECORDS;
        store.records.drain(..drop_n);
    }
}

/// Register a new pending device-authorization session.
///
/// # Errors
///
/// Returns an error if the hourly `/sessions/start` rate limit is reached.
pub fn start_session(store: &mut SessionStore, input: StartInput, now: u64) -> Result<u64, String> {
    prune(store, now);
    let window = now - now % START_WINDOW_SECS;
    if store.start_window != window {
        store.start_window = window;
        store.starts_in_window = 0;
    }
    if store.starts_in_window >= MAX_STARTS_PER_HOUR {
        return Err(format!(
            "too many session starts ({MAX_STARTS_PER_HOUR} per hour)"
        ));
    }
    store.starts_in_window += 1;
    let expires_at = now + PENDING_TTL_SECS;
    store.records.push(SessionRecord {
        id: input.id,
        label: sanitize_label(Some(&input.label)),
        created_at: now,
        state: SessionState::Pending {
            device_code_hash: input.device_code_hash,
            user_code: normalize_user_code(&input.user_code),
            expires_at,
        },
    });
    Ok(expires_at)
}

/// Look up a pending session by `user_code` for display on `/approve`.
#[must_use]
pub fn find_pending(store: &SessionStore, raw_code: &str, now: u64) -> Option<PendingView> {
    let want = normalize_user_code(raw_code);
    if want.is_empty() {
        return None;
    }
    store.records.iter().find_map(|r| match &r.state {
        SessionState::Pending {
            user_code,
            expires_at,
            ..
        } if now < *expires_at && key_matches(&want, user_code) => Some(PendingView {
            id: r.id.clone(),
            label: r.label.clone(),
            user_code: user_code.clone(),
            expires_at: *expires_at,
        }),
        _ => None,
    })
}

/// Approve a pending session in the browser, minting a 24h access token and
/// 5-day-capped rotating refresh token.
///
/// # Errors
///
/// Returns an error if the code does not match an unexpired pending session.
pub fn approve_session(
    store: &mut SessionStore,
    raw_code: &str,
    approver: &str,
    tokens: TokenPair,
    now: u64,
) -> Result<String, String> {
    prune(store, now);
    let want = normalize_user_code(raw_code);
    let Some(rec) = store.records.iter_mut().find(|r| match &r.state {
        SessionState::Pending {
            user_code,
            expires_at,
            ..
        } => now < *expires_at && key_matches(&want, user_code),
        _ => false,
    }) else {
        return Err("code not found or expired".to_string());
    };
    let device_code_hash = match &rec.state {
        SessionState::Pending {
            device_code_hash, ..
        } => device_code_hash.clone(),
        _ => return Err("session is no longer pending".to_string()),
    };
    rec.state = SessionState::ApprovedUnclaimed {
        device_code_hash,
        claim_expires_at: now + PENDING_TTL_SECS,
        access_token: tokens.access_token,
        refresh_token: tokens.refresh_token,
        access_hash: tokens.access_hash,
        refresh_hash: tokens.refresh_hash,
        access_expires_at: now + ACCESS_TTL_SECS,
        hard_expires_at: now + MAX_SESSION_SECS,
        approved_by: approver.to_string(),
        approved_at: now,
    };
    Ok(rec.id.clone())
}

/// Poll for approval; on first poll after approval, returns the tokens and
/// strips plaintext values from storage.
pub fn poll_session(store: &mut SessionStore, device_code_hash: &str, now: u64) -> PollOutcome {
    prune(store, now);
    for rec in &mut store.records {
        match &rec.state {
            SessionState::Pending {
                device_code_hash: stored,
                expires_at,
                ..
            } if now < *expires_at && key_matches(device_code_hash, stored) => {
                return PollOutcome::Pending;
            }
            SessionState::ApprovedUnclaimed {
                device_code_hash: stored,
                claim_expires_at,
                ..
            } if now < *claim_expires_at && key_matches(device_code_hash, stored) => {
                let prev = std::mem::replace(
                    &mut rec.state,
                    SessionState::Revoked {
                        reason: String::new(),
                        revoked_at: now,
                        approved_by: None,
                    },
                );
                if let SessionState::ApprovedUnclaimed {
                    access_token,
                    refresh_token,
                    access_hash,
                    refresh_hash,
                    access_expires_at,
                    hard_expires_at,
                    approved_by,
                    approved_at,
                    ..
                } = prev
                {
                    rec.state = SessionState::Active {
                        access_hash,
                        refresh_hash,
                        prev_refresh_hash: None,
                        access_expires_at,
                        hard_expires_at,
                        approved_by,
                        approved_at,
                        last_used_at: now,
                    };
                    return PollOutcome::Approved(IssuedSession {
                        session_id: rec.id.clone(),
                        access_token,
                        access_expires_at,
                        refresh_token,
                        hard_expires_at,
                    });
                }
            }
            _ => {}
        }
    }
    PollOutcome::ExpiredOrUnknown
}

/// Verify a hashed bearer session access token and record `last_used_at`.
pub fn verify_access_token(store: &mut SessionStore, token_hash: &str, now: u64) -> Option<String> {
    for rec in &mut store.records {
        if let SessionState::Active {
            access_hash,
            access_expires_at,
            hard_expires_at,
            last_used_at,
            ..
        } = &mut rec.state
            && now < *access_expires_at
            && now < *hard_expires_at
            && key_matches(token_hash, access_hash)
        {
            *last_used_at = now;
            return Some(rec.id.clone());
        }
    }
    None
}

/// Exchange a rotating refresh token for a new 24h access token (clamped to
/// the 5-day `hard_expires_at`). Replaying the prior refresh token revokes
/// the entire session immediately.
///
/// # Errors
///
/// Returns `RefreshError::Expired` past the 5-day cap, `RefreshError::Replayed`
/// when a rotated token is reused, or `RefreshError::Invalid` otherwise.
pub fn refresh_session(
    store: &mut SessionStore,
    refresh_hash: &str,
    next: TokenPair,
    now: u64,
) -> Result<IssuedSession, RefreshError> {
    for rec in &mut store.records {
        if let SessionState::Active {
            access_hash,
            refresh_hash: current_refresh,
            prev_refresh_hash,
            access_expires_at,
            hard_expires_at,
            approved_by,
            last_used_at,
            ..
        } = &mut rec.state
        {
            if prev_refresh_hash
                .as_deref()
                .is_some_and(|p| key_matches(refresh_hash, p))
            {
                let id = rec.id.clone();
                let by = Some(approved_by.clone());
                rec.state = SessionState::Revoked {
                    reason: "refresh token replay detected".to_string(),
                    revoked_at: now,
                    approved_by: by,
                };
                return Err(RefreshError::Replayed(id));
            }
            if key_matches(refresh_hash, current_refresh) {
                if now >= *hard_expires_at {
                    let by = Some(approved_by.clone());
                    rec.state = SessionState::Revoked {
                        reason: "5-day maximum session lifetime reached".to_string(),
                        revoked_at: now,
                        approved_by: by,
                    };
                    return Err(RefreshError::Expired);
                }
                let new_access_exp = (now + ACCESS_TTL_SECS).min(*hard_expires_at);
                let hard_exp = *hard_expires_at;
                *prev_refresh_hash = Some(current_refresh.clone());
                *access_hash = next.access_hash;
                *current_refresh = next.refresh_hash;
                *access_expires_at = new_access_exp;
                *last_used_at = now;
                return Ok(IssuedSession {
                    session_id: rec.id.clone(),
                    access_token: next.access_token,
                    access_expires_at: new_access_exp,
                    refresh_token: next.refresh_token,
                    hard_expires_at: hard_exp,
                });
            }
        }
    }
    Err(RefreshError::Invalid)
}

/// Revoke one session by id.
pub fn revoke_session(store: &mut SessionStore, id: &str, reason: &str, now: u64) -> bool {
    let Some(rec) = store.records.iter_mut().find(|r| r.id == id) else {
        return false;
    };
    let approved_by = match &rec.state {
        SessionState::ApprovedUnclaimed { approved_by, .. }
        | SessionState::Active { approved_by, .. } => Some(approved_by.clone()),
        SessionState::Revoked { approved_by, .. } => approved_by.clone(),
        SessionState::Pending { .. } => None,
    };
    rec.state = SessionState::Revoked {
        reason: reason.to_string(),
        revoked_at: now,
        approved_by,
    };
    true
}

/// Non-secret session list ordered newest first.
#[must_use]
pub fn list_sessions(store: &SessionStore, now: u64) -> Vec<SessionSummary> {
    store
        .records
        .iter()
        .rev()
        .map(|r| match &r.state {
            SessionState::Pending { expires_at, .. } => SessionSummary {
                id: r.id.clone(),
                label: r.label.clone(),
                status: if now < *expires_at {
                    "pending".to_string()
                } else {
                    "expired".to_string()
                },
                approved_by: None,
                created_at: r.created_at,
                access_expires_at: None,
                hard_expires_at: None,
                last_used_at: None,
            },
            SessionState::ApprovedUnclaimed {
                claim_expires_at,
                access_expires_at,
                hard_expires_at,
                approved_by,
                ..
            } => SessionSummary {
                id: r.id.clone(),
                label: r.label.clone(),
                status: if now < *claim_expires_at {
                    "approved (unclaimed)".to_string()
                } else {
                    "expired".to_string()
                },
                approved_by: Some(approved_by.clone()),
                created_at: r.created_at,
                access_expires_at: Some(*access_expires_at),
                hard_expires_at: Some(*hard_expires_at),
                last_used_at: None,
            },
            SessionState::Active {
                access_expires_at,
                hard_expires_at,
                approved_by,
                last_used_at,
                ..
            } => SessionSummary {
                id: r.id.clone(),
                label: r.label.clone(),
                status: if now < *hard_expires_at {
                    "active".to_string()
                } else {
                    "expired".to_string()
                },
                approved_by: Some(approved_by.clone()),
                created_at: r.created_at,
                access_expires_at: Some(*access_expires_at),
                hard_expires_at: Some(*hard_expires_at),
                last_used_at: Some(*last_used_at),
            },
            SessionState::Revoked {
                reason,
                approved_by,
                ..
            } => SessionSummary {
                id: r.id.clone(),
                label: r.label.clone(),
                status: format!("revoked ({reason})"),
                approved_by: approved_by.clone(),
                created_at: r.created_at,
                access_expires_at: None,
                hard_expires_at: None,
                last_used_at: None,
            },
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pair(tag: &str) -> TokenPair {
        TokenPair {
            access_token: format!("at-{tag}"),
            access_hash: format!("ath-{tag}"),
            refresh_token: format!("rt-{tag}"),
            refresh_hash: format!("rth-{tag}"),
        }
    }

    #[test]
    fn formats_and_normalizes_user_codes() {
        let code = format_user_code(&[0, 1, 2, 3, 4, 5, 6, 7]);
        assert_eq!(code, "ABCD-EFGH");
        assert_eq!(normalize_user_code("abcd 1234"), "ABCD-1234");
        assert_eq!(normalize_user_code("  wxyz-2345 "), "WXYZ-2345");
    }

    #[test]
    fn full_lifecycle_24h_access_and_5d_refresh_cap() {
        let mut store = SessionStore::default();
        let t0 = 1_000_000;
        let exp = start_session(
            &mut store,
            StartInput {
                id: "s1".to_string(),
                label: "antigravity".to_string(),
                device_code_hash: "dch-1".to_string(),
                user_code: "ABCD-EFGH".to_string(),
            },
            t0,
        );
        assert_eq!(exp, Ok(t0 + PENDING_TTL_SECS));
        assert_eq!(
            poll_session(&mut store, "dch-1", t0 + 5),
            PollOutcome::Pending
        );
        assert!(find_pending(&store, "abcdefgh", t0 + 5).is_some());

        let approved = approve_session(
            &mut store,
            "abcd-efgh",
            "jim@jimhillr.com",
            pair("1"),
            t0 + 10,
        );
        assert_eq!(approved.as_deref(), Ok("s1"));

        let claimed = poll_session(&mut store, "dch-1", t0 + 15);
        let PollOutcome::Approved(issued) = claimed else {
            panic!("expected approved outcome");
        };
        assert_eq!(issued.access_token, "at-1");
        assert_eq!(issued.access_expires_at, t0 + 10 + ACCESS_TTL_SECS);
        assert_eq!(issued.hard_expires_at, t0 + 10 + MAX_SESSION_SECS);

        // Plaintext tokens are gone after claiming; a second poll finds nothing.
        assert_eq!(
            poll_session(&mut store, "dch-1", t0 + 16),
            PollOutcome::ExpiredOrUnknown
        );

        // Access token works for 24 hours, then stops.
        assert_eq!(
            verify_access_token(&mut store, "ath-1", t0 + 10 + ACCESS_TTL_SECS - 1).as_deref(),
            Some("s1")
        );
        assert_eq!(
            verify_access_token(&mut store, "ath-1", t0 + 10 + ACCESS_TTL_SECS),
            None
        );

        // Refresh on day 4.5 clamps access expiry to the 5-day hard cap.
        let t_late = t0 + 10 + MAX_SESSION_SECS - 3600;
        let refreshed = refresh_session(&mut store, "rth-1", pair("2"), t_late);
        assert!(refreshed.is_ok());
        if let Ok(r) = refreshed {
            assert_eq!(r.access_token, "at-2");
            assert_eq!(r.access_expires_at, t0 + 10 + MAX_SESSION_SECS);
            assert_eq!(r.hard_expires_at, t0 + 10 + MAX_SESSION_SECS);
        }

        // At 5 days, refresh fails closed.
        let at_cap = refresh_session(&mut store, "rth-2", pair("3"), t0 + 10 + MAX_SESSION_SECS);
        assert_eq!(at_cap, Err(RefreshError::Expired));
        assert_eq!(
            verify_access_token(&mut store, "ath-2", t0 + 10 + MAX_SESSION_SECS),
            None
        );
    }

    #[test]
    fn replaying_rotated_refresh_token_revokes_session() {
        let mut store = SessionStore::default();
        let t0 = 10_000;
        let _ = start_session(
            &mut store,
            StartInput {
                id: "s1".to_string(),
                label: "antigravity".to_string(),
                device_code_hash: "dch-1".to_string(),
                user_code: "WXYZ-2345".to_string(),
            },
            t0,
        );
        let _ = approve_session(
            &mut store,
            "WXYZ-2345",
            "jim@jimhillr.com",
            pair("1"),
            t0 + 1,
        );
        let _ = poll_session(&mut store, "dch-1", t0 + 2);
        assert!(refresh_session(&mut store, "rth-1", pair("2"), t0 + 100).is_ok());

        // Replaying rth-1 must revoke the entire session, invalidating ath-2 and rth-2.
        assert_eq!(
            refresh_session(&mut store, "rth-1", pair("3"), t0 + 105),
            Err(RefreshError::Replayed("s1".to_string()))
        );
        assert_eq!(verify_access_token(&mut store, "ath-2", t0 + 106), None);
        assert_eq!(
            refresh_session(&mut store, "rth-2", pair("4"), t0 + 107),
            Err(RefreshError::Invalid)
        );
    }

    #[test]
    fn enforces_start_rate_limit_and_manual_revocation() {
        let mut store = SessionStore::default();
        let t0 = 7200;
        for i in 0..MAX_STARTS_PER_HOUR {
            let res = start_session(
                &mut store,
                StartInput {
                    id: format!("s{i}"),
                    label: "test".to_string(),
                    device_code_hash: format!("d{i}"),
                    user_code: format!("AAAA-22{:02}", i % 99),
                },
                t0,
            );
            assert!(res.is_ok());
        }
        assert!(
            start_session(
                &mut store,
                StartInput {
                    id: "over".to_string(),
                    label: "test".to_string(),
                    device_code_hash: "over".to_string(),
                    user_code: "BBBB-2222".to_string(),
                },
                t0 + 10,
            )
            .is_err()
        );
        assert!(revoke_session(&mut store, "s0", "revoked by Jim", t0 + 20));
        let listed = list_sessions(&store, t0 + 20);
        assert!(
            listed
                .iter()
                .any(|s| s.id == "s0" && s.status.contains("revoked"))
        );
    }

    #[test]
    fn approval_url_uses_custom_domain_by_default() {
        assert_eq!(
            approval_url(None, "W7SB-SHZL"),
            "https://secrets.jimhillr.com/admin/approve?code=W7SB-SHZL"
        );
        assert_eq!(
            approval_url(Some(""), "W7SB-SHZL"),
            "https://secrets.jimhillr.com/admin/approve?code=W7SB-SHZL"
        );
        assert_eq!(
            approval_url(Some("https://secrets.jimhillr.com/"), "W7SB-SHZL"),
            "https://secrets.jimhillr.com/admin/approve?code=W7SB-SHZL"
        );
        assert_eq!(
            approval_url(Some("http://localhost:8787"), "W7SB-SHZL"),
            "http://localhost:8787/admin/approve?code=W7SB-SHZL"
        );
        // Non-https remote origins fall back to PUBLIC_ORIGIN.
        assert_eq!(
            approval_url(Some("http://evil.example"), "W7SB-SHZL"),
            "https://secrets.jimhillr.com/admin/approve?code=W7SB-SHZL"
        );
    }
}
