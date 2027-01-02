use super::*;
use crate::coord::{Approval, Next, PAGE_AFTER_MS, REFUSED_RETRY_MS, Report, Seen, Snapshot};

const T0: i64 = 1_798_019_644_000;
const CONFLICT: &str = "this branch and main both changed docs/a.md since 1234abcd, \
                        from the newest shared commit: update the branch onto main";
const REFUSED: &str = "github refused main: GH013";

fn read(s: &mut State, head: &str, approved: bool, now: i64) {
    let approvals = if approved {
        vec![Approval {
            forge: "github".into(),
            login: "jimhillr".into(),
            name: "Jim Hill".into(),
            at: "2026-12-23T09:00:00Z".into(),
        }]
    } else {
        vec![]
    };
    let seen = Seen {
        forge: "github".into(),
        reference: "#12".into(),
        head_sha: head.into(),
        approvals,
        checks_ok: true,
        verdict: if approved {
            Ok("approved".into())
        } else {
            Err("not approved".into())
        },
        ..Seen::default()
    };
    let snap = Snapshot {
        forge: "github".into(),
        main_sha: "m0".into(),
        open: vec![head.into()],
        refs: [(head.to_string(), "#12".to_string())].into(),
        changes: vec![seen],
        withdrawn: vec![],
    };
    s.observe(snap, now);
}

/// Leases the ready change and reports that it failed with `why`.
fn fail(s: &mut State, why: &str, now: i64) {
    let Next::Dispatch(l) = s.next(now) else {
        panic!("a lease")
    };
    let lease_id = s.take(*l).expect("taken").lease_id;
    s.report(Report {
        lease_id,
        error: Some(why.into()),
        ..Report::default()
    })
    .expect("reported");
}

fn failed(why: &str) -> State {
    let mut s = State::default();
    read(&mut s, "h1", true, T0);
    fail(&mut s, why, T0);
    s
}

#[test]
fn a_conflict_is_told_once_for_each_head_and_never_pages() {
    let mut s = failed(CONFLICT);
    let told = s.to_tell_blocked();
    assert_eq!(told.len(), 1);
    let (forge, reference, head, note) = &told[0];
    assert_eq!(
        (forge.as_str(), reference.as_str(), head.as_str()),
        ("github", "#12", "h1")
    );
    assert!(note.contains("docs/a.md"), "names the file: {note}");
    assert!(note.contains("merge `main` into the branch"), "{note}");
    s.told_blocked("h1");
    read(&mut s, "h1", true, T0 + 1);
    assert!(s.to_tell_blocked().is_empty(), "told once");
    // Nothing is broken, so it doesn't count toward the page.
    assert_eq!(s.to_page(T0 + 2 * PAGE_AFTER_MS), None);
    // A new commit that conflicts again is told again.
    read(&mut s, "h2", true, T0 + 2);
    assert!(s.to_tell_blocked().is_empty());
    fail(&mut s, CONFLICT, T0 + 2);
    assert_eq!(s.to_tell_blocked()[0].2, "h2");
}

#[test]
fn a_forge_refusing_main_is_told_once_across_its_retries() {
    let mut s = failed(REFUSED);
    let note = &s.to_tell_blocked()[0].3;
    assert!(note.contains("the approval stands"), "{note}");
    s.told_blocked("h1");
    let later = T0 + REFUSED_RETRY_MS;
    read(&mut s, "h1", true, later);
    fail(&mut s, REFUSED, later);
    assert!(s.to_tell_blocked().is_empty(), "the same news");
    // The retry after that finds a conflict, which the author must fix.
    read(&mut s, "h1", true, later + REFUSED_RETRY_MS);
    fail(&mut s, CONFLICT, later + REFUSED_RETRY_MS);
    assert!(
        s.to_tell_blocked()[0]
            .3
            .contains("merge `main` into the branch")
    );
}

#[test]
fn an_unfinished_landing_or_a_lost_approval_says_nothing() {
    let s = failed("not finished: GitHub limited this run");
    assert!(s.to_tell_blocked().is_empty(), "retried by itself");
    let mut s = failed(CONFLICT);
    read(&mut s, "h1", false, T0 + 1);
    assert!(s.to_tell_blocked().is_empty(), "no longer approved");
}

#[test]
fn a_file_name_cant_leave_its_code_span() {
    let why = "this branch and main both changed a`@jimhillr`\n[x](https://x.test)";
    let note = note(Block::NeedsUpdate, why);
    let line = note
        .lines()
        .find(|l| l.starts_with("Why: "))
        .expect("the reason");
    assert_eq!(line.matches('`').count(), 2, "{line}");
    assert!(line.ends_with('`'), "{line}");
}

#[test]
fn state_saved_before_this_field_still_loads() {
    let c: Change = serde_json::from_str(
        r#"{"head_sha": "h1", "seen": {}, "ready_since": null, "blocked": "conflict"}"#,
    )
    .expect("loads");
    assert_eq!(c.blocked_told, None);
}
