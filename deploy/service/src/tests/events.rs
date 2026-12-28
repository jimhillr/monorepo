use events_envelope::event::{Change, Landed};
use events_envelope::webhook::Secret;
use events_envelope::{Branch, CommitId, Data, Event, EventId, Link, Paths, Source, Time};

use super::*;
use crate::landed::{Refused, Signed, read, wanted};
use crate::targets::Targets;

const NOW: u64 = 1_800_000_000;
const MAP: &str = r#"{
    "infra": { "paths": ["infra/"] },
    "operate/events": { "paths": ["operate/events/", "standards/tasks/worker.toml"], "after": ["infra"] },
    "pane": { "paths": ["pane/"] }
}"#;

fn secret(letter: &str) -> Secret {
    // 44 base64 characters: 33 bytes.
    Secret::parse(&format!("whsec_{}", letter.repeat(44))).unwrap()
}

fn landed(seq: Seq, changed: Option<&[&str]>) -> Landed {
    Landed {
        number: 7,
        commit: super::wanted(seq).commit,
        link: Link::parse("https://github.com/jimhillr/monorepo/pull/7").unwrap(),
        seq: seq.try_into().unwrap(),
        changed: changed.and_then(|c| Paths::fitting(c.iter().map(ToString::to_string))),
    }
}

fn event(landed: Landed) -> Event {
    let branch = Branch::parse("claude/x").unwrap();
    Event::landed(Time::from_unix(NOW), branch, landed).unwrap()
}

/// A hub's delivery with a landing, and a close that is not for us.
fn delivery() -> String {
    let link = Link::parse("https://github.com/jimhillr/monorepo/pull/8").unwrap();
    let head = CommitId::parse(&"a".repeat(40)).unwrap();
    let closed = Event::new(
        EventId::parse("github:8").unwrap(),
        Source::GitHub,
        Time::from_unix(NOW),
        Branch::parse("claude/y").unwrap(),
        Data::ChangeClosed(Change {
            number: 8,
            head,
            link,
        }),
    );
    serde_json::to_string(&[closed.unwrap(), event(landed(43, Some(&["infra/a.tf"])))]).unwrap()
}

fn read_as(signer: &Secret, original: &str, body: &str, now: u64) -> Result<Vec<Landed>, Refused> {
    let signature = signer.sign("delivery-1", NOW, original).unwrap();
    let headers = Signed {
        id: "delivery-1",
        timestamp: &NOW.to_string(),
        signature: &signature,
    };
    read(&secret("A"), headers, body, now)
}

#[test]
fn a_signed_delivery_gives_its_landings() {
    let body = delivery();
    let landings = read_as(&secret("A"), &body, &body, NOW).unwrap();
    assert_eq!(landings, [landed(43, Some(&["infra/a.tf"]))]);
}

#[test]
fn a_delivery_the_hub_did_not_sign_is_refused() {
    let (ours, body) = (secret("A"), delivery());
    let refused = Err(Refused::Unsigned);
    assert_eq!(read_as(&secret("B"), &body, &body, NOW), refused);
    let changed = body.replace("43", "44");
    assert_eq!(read_as(&ours, &body, &changed, NOW), refused);
    assert_eq!(read_as(&ours, &body, &body, NOW + 301), refused);
}

#[test]
fn a_signed_delivery_that_makes_no_sense_is_refused() {
    let no_place = delivery().replace(r#""seq":43"#, r#""seq":0"#);
    for body in ["", "{}", "[1]", &no_place] {
        let answer = read_as(&secret("A"), body, body, NOW);
        assert_eq!(answer, Err(Refused::Unreadable), "{body}");
    }
}

fn touched(changed: Option<&[&str]>) -> Vec<(TargetName, Wanted)> {
    wanted(&landed(43, changed), &Targets::parse(MAP).unwrap())
}

#[test]
fn a_landing_asks_only_the_targets_it_touches() {
    let names = |changed: Option<&[&str]>| -> Vec<String> {
        let all = touched(changed);
        all.iter().map(|(name, _)| name.to_string()).collect()
    };
    assert_eq!(names(Some(&["pane/web/a.rs", "README.md"])), ["pane"]);
    assert_eq!(
        names(Some(&["standards/tasks/worker.toml"])),
        ["operate/events"]
    );
    assert_eq!(names(Some(&["panels/a.rs"])), [""; 0]);
    assert_eq!(names(Some(&[])), [""; 0]);
    // A folder the gate didn't look into touches what is in it.
    assert_eq!(names(Some(&["operate/"])), ["operate/events"]);
    // The gate couldn't tell.
    assert_eq!(names(None), ["infra", "operate/events", "pane"]);
}

#[test]
fn a_target_waits_for_what_the_same_landing_changes_before_it() {
    let both = touched(Some(&["infra/a.tf", "operate/events/src/log.rs"]));
    assert_eq!(both[0].1, super::wanted(43));
    assert_eq!(both[1].1.needs, Needs::from([(name("infra"), 43)]));
    let alone = touched(Some(&["operate/events/src/log.rs"]));
    assert_eq!(alone, [(name("operate/events"), super::wanted(43))]);
}

#[test]
fn a_map_that_could_leave_a_target_waiting_is_refused() {
    for bad in [
        "{}",
        r#"{"a": {"paths": []}}"#,
        r#"{"a b": {"paths": ["a/"]}}"#,
        r#"{"a": {"paths": ["a/"], "after": ["a"]}}"#,
        r#"{"a": {"paths": ["a/"], "after": ["gone"]}}"#,
        r#"{"a": {"paths": ["a/"], "after": ["b"]}, "b": {"paths": ["b/"], "after": ["a"]}}"#,
    ] {
        assert!(Targets::parse(bad).is_err(), "{bad}");
    }
    let chain = r#"{"a": {"paths": ["a/"], "after": ["b"]}, "b": {"paths": ["b/"], "after": ["c"]}, "c": {"paths": ["c/"]}}"#;
    assert!(Targets::parse(chain).is_ok());
}
