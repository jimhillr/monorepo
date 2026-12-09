use getrandom::SysRng;
use getrandom::rand_core::UnwrapErr;

use super::*;

fn key(product: &str) -> OpeningKey {
    OpeningKey::generate(product, &mut UnwrapErr(SysRng)).unwrap()
}

fn seal(recipient: &Recipient, subject: &str) -> Result<String, Error> {
    recipient.seal(subject, &mut UnwrapErr(SysRng))
}

#[test]
fn a_sealed_grant_opens_with_its_key() {
    let key = key("sparkhill");
    let sealed = seal(&key.recipient(), "auth0|abc123").unwrap();
    assert!(sealed.starts_with("jimhillr-authz-sealed v1\n"));
    assert!(!sealed.contains("abc123"));
    assert_eq!(key.open(&sealed).unwrap(), "auth0|abc123");
}

#[test]
fn every_grant_is_the_same_size_and_sealing_twice_differs() {
    let recipient = key("sparkhill").recipient();
    let short = seal(&recipient, "a").unwrap();
    let long = seal(&recipient, &"x".repeat(255)).unwrap();
    let again = seal(&recipient, "a").unwrap();
    assert_eq!(short.len(), long.len());
    assert_ne!(short, again);
    assert!(short.lines().skip(1).all(|line| line.len() <= 64));
}

#[test]
fn subjects_must_fit() {
    let recipient = key("sparkhill").recipient();
    assert!(seal(&recipient, "").is_err());
    assert!(seal(&recipient, &"x".repeat(256)).is_err());
}

#[test]
fn keys_and_recipients_round_trip_through_text() {
    let key = key("sparkhill");
    let text = key.to_text();
    assert!(text.starts_with("jimhillr-authz-key v1 sparkhill\n"));
    let again = OpeningKey::parse(&text).unwrap();
    assert_eq!(again.product(), "sparkhill");

    let recipient = Recipient::parse(&key.recipient().to_text()).unwrap();
    assert_eq!(recipient.product(), "sparkhill");
    assert_eq!(recipient.to_text(), key.recipient().to_text());
    let sealed = seal(&recipient, "auth0|abc").unwrap();
    assert_eq!(again.open(&sealed).unwrap(), "auth0|abc");
    assert!(!format!("{again:?}").contains(&text[32..]));
}

#[test]
fn another_products_key_does_not_open_it() {
    let sparkhill = key("sparkhill");
    let cookbook = key("cookbook");
    let sealed = seal(&sparkhill.recipient(), "auth0|abc").unwrap();
    assert!(cookbook.open(&sealed).is_err());
}

#[test]
fn a_grant_replayed_into_another_product_does_not_open() {
    // The same key pair, relabelled as another product: the associated
    // data differs, so the file is refused.
    let sparkhill = key("sparkhill");
    let text = sparkhill.to_text().replace(" sparkhill\n", " cookbook\n");
    let relabelled = OpeningKey::parse(&text).unwrap();
    let sealed = seal(&sparkhill.recipient(), "auth0|abc").unwrap();
    let message = relabelled.open(&sealed).unwrap_err().to_string();
    assert!(message.contains("cookbook"), "{message}");
}

#[test]
fn a_changed_grant_does_not_open() {
    let key = key("sparkhill");
    let sealed = seal(&key.recipient(), "auth0|abc").unwrap();
    let mut lines: Vec<String> = sealed.lines().map(str::to_owned).collect();
    let last = lines.len() - 2;
    let flipped = if lines[last].starts_with('A') {
        "B"
    } else {
        "A"
    };
    lines[last].replace_range(0..1, flipped);
    assert!(key.open(&lines.join("\n")).is_err());
}

#[test]
fn malformed_files_are_refused() {
    let key = key("sparkhill");
    for text in [
        "",
        "jimhillr-authz-sealed v2\nAAAA\n",
        "jimhillr-authz-recipient v1 sparkhill\nAAAA\n",
        "jimhillr-authz-sealed v1\nnot base64!\n",
        "jimhillr-authz-sealed v1\nAAAA\n",
        "jimhillr-authz-sealed v1 extra\nAAAA\n",
    ] {
        assert!(
            matches!(key.open(text), Err(Error::Seal { .. })),
            "{text:?}"
        );
    }
    assert!(Recipient::parse("jimhillr-authz-recipient v1\nAAAA\n").is_err());
    assert!(Recipient::parse("jimhillr-authz-recipient v1 Bad\nAAAA\n").is_err());
    assert!(OpeningKey::parse("jimhillr-authz-key v1 sparkhill\nAAAA\n").is_err());
    assert!(OpeningKey::generate("Sparkhill", &mut UnwrapErr(SysRng)).is_err());
}

#[test]
fn errors_never_hold_the_subject() {
    let sparkhill = key("sparkhill");
    let sealed = seal(&sparkhill.recipient(), "auth0|secret-subject").unwrap();
    let message = key("cookbook").open(&sealed).unwrap_err().to_string();
    assert!(!message.contains("secret-subject"));
}

#[test]
fn the_shape_is_checked_without_a_key() {
    let sealed = seal(&key("sparkhill").recipient(), "auth0|abc").unwrap();
    assert_eq!(check_sealed(&sealed), Ok(()));
    assert!(check_sealed("jimhillr-authz-sealed v1\nAAAA\n").is_err());
    assert!(check_sealed(&sealed.replace("sealed v1", "sealed v2")).is_err());
}
