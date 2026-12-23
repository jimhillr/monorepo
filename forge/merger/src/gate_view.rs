//! What the `gate_state` Workers RPC method answers (`crate::gate_rpc`):
//! the coordinator's state, or only what an agent needs to know about one
//! head (forge issue `agents-read-coordinator-state`). Secret management
//! serves it to authorized agent sessions as `GET /gate[?head=<sha>]`, so a
//! thread can see why the gate holds an approved, green change without
//! asking Jim to open the Access-protected `GET /v1/coordinator`.
//!
//! Pure, so `cargo test` checks it natively.

use serde_json::{Value, json};

/// Shortest head prefix a caller may ask for, like `git`'s short SHAs.
pub const MIN_HEAD: usize = 7;

/// A head SHA or prefix a caller gave, lowercased, or why it isn't one.
///
/// # Errors
///
/// When it is shorter than [`MIN_HEAD`], longer than 40 or not hex.
pub fn parse_head(head: &str) -> Result<String, String> {
    let h = head.trim().to_ascii_lowercase();
    if h.len() < MIN_HEAD || h.len() > 40 || !h.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(format!(
            "head must be {MIN_HEAD} to 40 hex characters of a commit SHA, not {head:?}"
        ));
    }
    Ok(h)
}

fn starts(v: &Value, head: &str) -> bool {
    v.as_str().is_some_and(|s| s.starts_with(head))
}

/// The answer for `head`, from the coordinator's whole state (the JSON of
/// `coord::State`). Without a head, the state as it is.
///
/// With one: the ledger's `main`, any `stopped` reason, `git_wait` and
/// `lease` (the gate's own reasons to hold every change), the head's queue
/// entry under `queue_entry` (`blocked`, `waits_for`, `lfs`, `ready_since`
/// and `seen` per forge with `checks_ok` and `verdict`) and its `place` among
/// the changes waiting to land, and `landed_as` once the gate landed it.
/// `queue_entry` is null when the gate hasn't seen the head (not yet read,
/// pushed again, or closed).
///
/// # Errors
///
/// When `head` isn't a SHA prefix ([`parse_head`]).
pub fn view(state: &Value, head: Option<&str>) -> Result<Value, String> {
    let Some(head) = head.filter(|h| !h.trim().is_empty()) else {
        return Ok(state.clone());
    };
    let head = parse_head(head)?;
    let empty = vec![];
    let queue = state["queue"].as_array().unwrap_or(&empty);
    let entry = queue.iter().find(|c| starts(&c["head_sha"], &head));
    let place = entry.and_then(|e| {
        e["ready_since"].as_i64()?;
        let waiting = queue.iter().filter(|c| c["ready_since"].as_i64().is_some());
        Some(waiting.take_while(|c| !std::ptr::eq(*c, e)).count() + 1)
    });
    let landed_as = state["landed"]
        .as_array()
        .unwrap_or(&empty)
        .iter()
        .find(|p| starts(&p[0], &head))
        .map(|p| p[1].clone());
    Ok(json!({
        "head": head,
        "main": state["main"],
        "stopped": state["stopped"],
        "git_wait": state["git_wait"],
        "lease": state["lease"],
        "queue_entry": entry,
        "place": place,
        "landed_as": landed_as,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state() -> Value {
        json!({
            "main": "m1",
            "stopped": null,
            "lease": null,
            "queue": [
                {"head_sha": "aaaaaaa111", "ready_since": 5, "blocked": null, "waits_for": [], "seen": {}},
                {"head_sha": "bbbbbbb222", "ready_since": null, "blocked": null, "waits_for": [], "seen": {}},
                {"head_sha": "ccccccc333", "ready_since": 9, "blocked": "file conflict", "waits_for": ["d"],
                 "seen": {"github": {"checks_ok": true, "verdict": {"Ok": "approved by jimhillr"}}}},
            ],
            "landed": [["eeeeeee444", "m0"]],
        })
    }

    #[test]
    fn no_head_is_the_whole_state() {
        assert_eq!(view(&state(), None), Ok(state()));
        assert_eq!(view(&state(), Some(" ")), Ok(state()));
    }

    #[test]
    fn a_head_gets_its_entry_and_place() {
        let v = view(&state(), Some("CCCCCCC")).unwrap();
        assert_eq!(v["head"], "ccccccc");
        assert_eq!(v["queue_entry"]["blocked"], "file conflict");
        assert_eq!(v["queue_entry"]["waits_for"], json!(["d"]));
        assert_eq!(v["queue_entry"]["seen"]["github"]["checks_ok"], true);
        assert_eq!(v["place"], 2);
        assert_eq!(v["main"], "m1");
        assert_eq!(v["landed_as"], Value::Null);
    }

    #[test]
    fn not_ready_has_no_place() {
        let v = view(&state(), Some("bbbbbbb222")).unwrap();
        assert_eq!(v["queue_entry"]["head_sha"], "bbbbbbb222");
        assert_eq!(v["place"], Value::Null);
    }

    #[test]
    fn landed_and_unknown_heads() {
        let v = view(&state(), Some("eeeeeee")).unwrap();
        assert_eq!(v["landed_as"], "m0");
        assert_eq!(v["queue_entry"], Value::Null);
        let v = view(&state(), Some("1234567")).unwrap();
        assert_eq!(v["queue_entry"], Value::Null);
        assert_eq!(v["landed_as"], Value::Null);
    }

    #[test]
    fn bad_heads_are_refused() {
        assert!(view(&state(), Some("abc")).is_err());
        assert!(view(&state(), Some("zzzzzzzz")).is_err());
        assert!(parse_head(&"a".repeat(41)).is_err());
        assert_eq!(parse_head(" ABCDEF0 "), Ok("abcdef0".to_string()));
    }
}
