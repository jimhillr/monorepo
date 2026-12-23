use super::*;

const PUSH: &str = r#"
name = "agent-inbox"
description = "Wakes the coordinating agent when an ask changes."
types = ["forge.change.landed", "forge.change.approved"]

[deliver]
binding = "INBOX"
path = "/events"
secret = "AGENT_INBOX_WEBHOOK_SECRET"

[batch]
wait_seconds = 30
"#;

#[test]
fn a_push_and_a_pull_subscription_read() {
    let s = parse("genai", "agent-inbox", PUSH).unwrap();
    assert_eq!(s.key, "genai/agent-inbox");
    assert!(s.on);
    assert_eq!(
        s.types,
        [EventType::ChangeApproved, EventType::ChangeLanded]
    );
    assert_eq!(s.batch.wait_seconds, 30);
    assert_eq!(s.batch.max_events, 50);
    assert_eq!(s.deliver.secret(), Some("AGENT_INBOX_WEBHOOK_SECRET"));

    let pull = PUSH.split("[deliver]").next().unwrap();
    let s = parse("genai", "agent-inbox", pull).unwrap();
    assert_eq!(s.deliver, Deliver::Pull);
    let off = format!("state = \"off\"\n{pull}");
    assert!(!parse("genai", "agent-inbox", &off).unwrap().on);

    let https = PUSH.replace(
        "binding = \"INBOX\"\npath = \"/events\"",
        "url = \"https://hub.example.com/events\"",
    );
    assert!(matches!(
        parse("genai", "agent-inbox", &https).unwrap().deliver,
        Deliver::Https { .. }
    ));
}

#[test]
fn a_bad_file_says_what_is_wrong() {
    assert!(parse("genai", "other", PUSH).is_err());
    for (from, to) in [
        ("\"forge.change.landed\", ", "\"forge.everything\", "),
        ("\"forge.change.landed\", ", "\"forge.change.approved\", "),
        ("\"forge.change.landed\", \"forge.change.approved\"", ""),
        ("wait_seconds = 30", "wait_seconds = 601"),
        ("wait_seconds = 30", "max_events = 0"),
        ("wait_seconds = 30", "max_events = 101"),
        ("wait_seconds = 30", "every = 1"),
        ("AGENT_INBOX_WEBHOOK_SECRET", "whsec_abc"),
        ("AGENT_INBOX_WEBHOOK_SECRET", "AGENT_INBOX_KEY"),
        ("\"INBOX\"", "\"inbox\""),
        ("path = \"/events\"\n", ""),
        ("\"/events\"", "\"events?x=1\""),
        (
            "binding = \"INBOX\"\npath = \"/events\"",
            "url = \"http://a.example/x\"",
        ),
        (
            "binding = \"INBOX\"\npath = \"/events\"",
            "url = \"https://10.0.0.1/x\"",
        ),
        (
            "binding = \"INBOX\"\npath = \"/events\"",
            "url = \"https://a@b.example/x\"",
        ),
        (
            "binding = \"INBOX\"",
            "binding = \"INBOX\"\nurl = \"https://a.example/x\"",
        ),
        ("Wakes the coordinating agent when an ask changes.", " "),
    ] {
        let text = PUSH.replace(from, to);
        assert_ne!(text, PUSH, "{from}");
        assert!(parse("genai", "agent-inbox", &text).is_err(), "{to}");
    }
}

#[test]
fn no_two_subscriptions_share_a_secret() {
    let a = parse("genai", "agent-inbox", PUSH).unwrap();
    let b = parse("pane", "agent-inbox", PUSH).unwrap();
    assert_eq!(check_all(std::slice::from_ref(&a)).len(), 0);
    assert_eq!(check_all(&[a, b]).len(), 1);
}
