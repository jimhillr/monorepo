use events_envelope::webhook::Secret;

use super::*;
use crate::merged::{Merged, Refused, Signed};

const NOW: u64 = 1_800_000_000;

fn secret(letter: &str) -> Secret {
    // 44 base64 characters: 33 bytes.
    Secret::parse(&format!("whsec_{}", letter.repeat(44))).unwrap()
}

fn body(targets: &str) -> String {
    let commit = "a".repeat(40);
    format!(r#"{{"seq":43,"commit":"{commit}","targets":{targets}}}"#)
}

fn read(signer: &Secret, original: &str, body: &str, now: u64) -> Result<Merged, Refused> {
    let signature = signer.sign("landed:43", NOW, original).unwrap();
    let headers = Signed {
        id: "landed:43",
        timestamp: &NOW.to_string(),
        signature: &signature,
    };
    Merged::read(&secret("A"), headers, body, now)
}

#[test]
fn a_signed_landing_says_what_each_target_needs() {
    let body = body(r#"[{"target":"infra"},{"target":"operate/events","after":["infra"]}]"#);
    let event = read(&secret("A"), &body, &body, NOW).unwrap();
    let wanted: Vec<_> = event.wanted().collect();
    assert_eq!(wanted[0].0, &name("infra"));
    assert_eq!(wanted[0].1.needs, Needs::new());
    assert_eq!(wanted[1].0, &name("operate/events"));
    assert_eq!(wanted[1].1.seq, 43);
    assert_eq!(wanted[1].1.needs, Needs::from([(name("infra"), 43)]));
}

#[test]
fn a_landing_the_gate_did_not_sign_is_refused() {
    let (ours, body) = (secret("A"), body("[]"));
    let refused = Err(Refused::Unsigned);
    assert_eq!(read(&secret("B"), &body, &body, NOW), refused);
    let changed = body.replace("43", "44");
    assert_eq!(read(&ours, &body, &changed, NOW), refused);
    assert_eq!(read(&ours, &body, &body, NOW + 301), refused);
}

#[test]
fn a_signed_landing_that_makes_no_sense_is_refused() {
    for targets in [
        r#"[{"target":"a b"}]"#,
        r#"[{"target":""}]"#,
        r#"[{"target":"a","after":["a"]}]"#,
        r#"[{"target":"a","more":1}]"#,
    ] {
        let body = body(targets);
        let answer = read(&secret("A"), &body, &body, NOW);
        assert!(matches!(answer, Err(Refused::Unreadable(_))), "{targets}");
    }
}
