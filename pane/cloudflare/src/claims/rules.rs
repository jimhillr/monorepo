//! The claims rules: who may claim what, as SQL each op runs (pane decision
//! 0002). Every check that decides a claim is inside one SQL statement, so
//! two holders racing for the last slot on a project can't both win: SQLite
//! (and D1) run one statement atomically.

use serde::Deserialize;

/// How long a holder lives without a heartbeat, by kind. `chores claims`
/// beats every 10 minutes, so an agent survives two missed beats; a person
/// claiming from pane keeps a claim for a working day.
pub fn lease_secs(kind: &str) -> Option<i64> {
    match kind {
        "agent" | "tool" => Some(30 * 60),
        "person" => Some(24 * 60 * 60),
        _ => None,
    }
}

/// Holders per project unless the claim says otherwise (work prioritization
/// plan, section 3: the thread cap).
pub const DEFAULT_MAX_HOLDERS: i64 = 2;
/// The most live holders at once, so a runaway loop can't fill the table.
pub const MAX_HOLDERS: i64 = 100;
/// The longest a label, link, project or item may be.
const MAX_FIELD: usize = 200;

/// The body of `POST /<op>`. Unused fields are ignored.
#[derive(Debug, Default, Deserialize)]
pub struct Ask {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub link: String,
    #[serde(default)]
    pub project: String,
    #[serde(default)]
    pub item: String,
    /// The project's cap; [`DEFAULT_MAX_HOLDERS`] when missing or 0.
    #[serde(default)]
    pub max_holders: i64,
}

/// A refusal: HTTP status and a reason in words.
#[derive(Debug, PartialEq, Eq)]
pub struct Refusal(pub u16, pub String);

pub fn refuse(status: u16, why: impl Into<String>) -> Refusal {
    Refusal(status, why.into())
}

fn field(name: &str, value: &str, required: bool) -> Result<(), Refusal> {
    if required && value.trim().is_empty() {
        return Err(refuse(400, format!("{name} is required")));
    }
    if value.len() > MAX_FIELD || value.chars().any(char::is_control) {
        return Err(refuse(
            400,
            format!("{name} must be at most {MAX_FIELD} printable characters"),
        ));
    }
    Ok(())
}

/// A project is a repo path such as `cookbook` or `cahokia/web`, or `repo`.
pub fn check_project(project: &str) -> Result<(), Refusal> {
    field("project", project, true)?;
    let ok = project
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '/' | '.'));
    if ok && !project.contains("..") && !project.starts_with('/') {
        Ok(())
    } else {
        Err(refuse(400, "project must be a repo path like cahokia/web"))
    }
}

/// Check a `register` ask and return its lease.
pub fn check_register(ask: &Ask) -> Result<i64, Refusal> {
    let lease =
        lease_secs(&ask.kind).ok_or_else(|| refuse(400, "kind must be agent, person or tool"))?;
    field("label", &ask.label, true)?;
    field("link", &ask.link, false)?;
    Ok(lease)
}

/// Check a `claim` ask and return its cap.
pub fn check_claim(ask: &Ask) -> Result<i64, Refusal> {
    field("id", &ask.id, true)?;
    check_project(ask.project.trim())?;
    field("item", &ask.item, false)?;
    Ok(if ask.max_holders > 0 {
        ask.max_holders
    } else {
        DEFAULT_MAX_HOLDERS
    })
}

/// A holder is live while `last_seen + lease_secs > now` (`?now`).
const LIVE: &str = "h.last_seen + h.lease_secs > ?1";

/// Drops every lapsed holder and its claim. Params: now.
pub const PRUNE_CLAIMS: &str = "DELETE FROM pane_claims WHERE holder_id IN \
     (SELECT id FROM pane_claim_holders WHERE last_seen + lease_secs <= ?1)";
pub const PRUNE_HOLDERS: &str = "DELETE FROM pane_claim_holders WHERE last_seen + lease_secs <= ?1";

/// Adds a holder while fewer than [`MAX_HOLDERS`] are live. Params: now,
/// kind, label, link, lease, max. Returns the new row's id.
pub fn register_sql() -> String {
    format!(
        "INSERT INTO pane_claim_holders (id, kind, label, link, started, last_seen, lease_secs) \
         SELECT lower(hex(randomblob(8))), ?2, ?3, ?4, ?1, ?1, ?5 \
         WHERE (SELECT count(*) FROM pane_claim_holders h WHERE {LIVE}) < ?6 \
         RETURNING id"
    )
}

/// Refreshes a live holder's lease. Params: now, id.
pub fn heartbeat_sql() -> String {
    "UPDATE pane_claim_holders SET last_seen = ?1 WHERE id = ?2 AND last_seen + lease_secs > ?1"
        .to_string()
}

/// Claims a project (and item) for a live holder, replacing its old claim,
/// only while no other live holder has the item and fewer than the cap
/// other live holders have the project. Params: now, id, project, item, cap.
pub fn claim_sql() -> String {
    format!(
        "INSERT INTO pane_claims (holder_id, project, item, claimed_at) \
         SELECT ?2, ?3, ?4, ?1 \
         WHERE EXISTS (SELECT 1 FROM pane_claim_holders h WHERE h.id = ?2 AND {LIVE}) \
         AND (?4 = '' OR NOT EXISTS (SELECT 1 FROM pane_claims c JOIN pane_claim_holders h ON h.id = c.holder_id \
              WHERE c.item = ?4 AND c.holder_id <> ?2 AND {LIVE})) \
         AND (SELECT count(*) FROM pane_claims c JOIN pane_claim_holders h ON h.id = c.holder_id \
              WHERE c.project = ?3 AND c.holder_id <> ?2 AND {LIVE}) < ?5 \
         ON CONFLICT (holder_id) DO UPDATE SET \
           project = excluded.project, item = excluded.item, claimed_at = excluded.claimed_at"
    )
}

/// Why a claim was refused, for the answer. Params: now, id, project, item.
pub fn why_refused_sql() -> String {
    format!(
        "SELECT \
         (SELECT count(*) FROM pane_claim_holders h WHERE h.id = ?2 AND {LIVE}) AS live, \
         (SELECT count(*) FROM pane_claims c JOIN pane_claim_holders h ON h.id = c.holder_id \
            WHERE ?4 <> '' AND c.item = ?4 AND c.holder_id <> ?2 AND {LIVE}) AS item_taken, \
         (SELECT count(*) FROM pane_claims c JOIN pane_claim_holders h ON h.id = c.holder_id \
            WHERE c.project = ?3 AND c.holder_id <> ?2 AND {LIVE}) AS on_project"
    )
}

/// Turn the counts from [`why_refused_sql`] into a refusal.
pub fn refusal(live: i64, item_taken: i64, on_project: i64, ask: &Ask, cap: i64) -> Refusal {
    if live == 0 {
        refuse(404, format!("no live holder {}: register again", ask.id))
    } else if item_taken > 0 {
        refuse(409, format!("{} is claimed by another holder", ask.item))
    } else {
        refuse(
            409,
            format!(
                "{} has {on_project} holders, at its cap of {cap}",
                ask.project
            ),
        )
    }
}

/// Params: id.
pub const RELEASE: &str = "DELETE FROM pane_claims WHERE holder_id = ?1";
pub const LEAVE: &str = "DELETE FROM pane_claim_holders WHERE id = ?1";

/// Every live holder with its claim, without its id: the id is the
/// holder's handle, so only the holder can heartbeat, release or leave.
/// Params: now.
pub fn list_sql() -> String {
    format!(
        "SELECT h.kind, h.label, h.link, h.started, h.last_seen, \
           h.last_seen + h.lease_secs AS expires_at, \
           c.project, c.item, c.claimed_at \
         FROM pane_claim_holders h LEFT JOIN pane_claims c ON c.holder_id = h.id \
         WHERE {LIVE} ORDER BY c.project, h.started"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_statement_stays_in_panes_segment() {
        let all = [
            PRUNE_CLAIMS.to_string(),
            PRUNE_HOLDERS.to_string(),
            register_sql(),
            heartbeat_sql(),
            claim_sql(),
            why_refused_sql(),
            RELEASE.to_string(),
            LEAVE.to_string(),
            list_sql(),
        ];
        for sql in all {
            let words: Vec<&str> = sql.split_whitespace().collect();
            for pair in words.windows(2) {
                // `DO UPDATE SET` names no table.
                if matches!(pair[0], "FROM" | "INTO" | "UPDATE" | "JOIN") && pair[1] != "SET" {
                    assert!(pair[1].starts_with("pane_"), "{sql}");
                }
            }
        }
    }

    #[test]
    fn leases_by_kind() {
        assert_eq!(lease_secs("agent"), Some(1800));
        assert_eq!(lease_secs("person"), Some(86400));
        assert_eq!(lease_secs("robot"), None);
    }

    #[test]
    fn projects_are_repo_paths() {
        for bad in ["", "../etc", "/etc", "a b", "x;rm"] {
            assert!(check_project(bad).is_err(), "{bad}");
        }
        assert!(check_project("cahokia/web").is_ok());
    }

    #[test]
    fn register_needs_a_kind_and_label() {
        let mut ask = Ask {
            kind: "agent".into(),
            ..Ask::default()
        };
        assert_eq!(check_register(&ask).err().map(|r| r.0), Some(400));
        ask.label = "claude".into();
        assert_eq!(check_register(&ask), Ok(1800));
        ask.link = "x\ny".into();
        assert!(check_register(&ask).is_err());
    }

    #[test]
    fn the_cap_defaults_to_two() {
        let ask = Ask {
            id: "a".into(),
            project: "pane".into(),
            ..Ask::default()
        };
        assert_eq!(check_claim(&ask), Ok(2));
    }
}
