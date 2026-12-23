use crate::dates::{civil, iso_date, long_date, rfc5322};
use crate::mail::{NoReply, answerable_address, one_line, parse, sender_rules_out};
use crate::reply::{Answer, base64, encode_header, raw, subject, text};
use crate::store::{
    ALL_DAY, Close, INSERT_SQL, OpenRow, PER_SENDER_DAY, REPLIES_DAY, Refuse, admit, due_at,
    erase_after, open_request, reply_allowed, request_id, valid_id,
};
use crate::{ADDRESS, DAY, version_json};

const MIGRATION: &str = include_str!("../migrations/0001_requests.sql");

/// 2026-12-23T05:34:19Z.
const NOW: u64 = 1_798_004_059;

fn message(extra_headers: &str, body: &str) -> Vec<u8> {
    format!(
        "From: Ana Person <Ana@Example.com>\r\n\
         To: privacy@jimhillr.com\r\n\
         Subject: Please delete my data\r\n\
         Message-ID: <abc123@example.com>\r\n\
         Date: Wed, 23 Dec 2026 05:00:00 +0000\r\n\
         {extra_headers}\
         Content-Type: text/plain; charset=utf-8\r\n\
         \r\n\
         {body}"
    )
    .into_bytes()
}

#[test]
fn dates_are_utc_calendar_days() {
    assert_eq!(civil(0), (1970, 1, 1));
    assert_eq!(civil(20_445), (2025, 12, 23));
    assert_eq!(iso_date(NOW), "2026-12-23");
    assert_eq!(long_date(NOW + 30 * DAY), "22 January 2027");
    assert_eq!(rfc5322(NOW), "Wed, 23 Dec 2026 05:34:19 +0000");
    assert_eq!(rfc5322(0), "Thu, 01 Jan 1970 00:00:00 +0000");
    assert_eq!(iso_date(951_782_400), "2000-02-29");
}

#[test]
fn reads_sender_subject_and_text() {
    let p = parse(
        &message("", "Hi, please delete everything.\r\n"),
        "ana@example.com",
    );
    assert_eq!(p.from, "ana@example.com");
    assert_eq!(p.from_name, "Ana Person");
    assert_eq!(p.subject, "Please delete my data");
    assert_eq!(p.message_id, "abc123@example.com");
    assert!(p.text.contains("please delete everything"));
    assert_eq!(p.no_reply, None);
}

#[test]
fn decodes_encoded_subjects_and_quoted_printable() {
    let raw = b"From: a@example.com\r\nSubject: =?UTF-8?B?w4l0w6k=?=\r\n\
        Content-Type: text/plain; charset=utf-8\r\nContent-Transfer-Encoding: quoted-printable\r\n\r\n\
        caf=C3=A9\r\n";
    let p = parse(raw, "a@example.com");
    assert_eq!(p.subject, "\u{c9}t\u{e9}");
    assert!(p.text.contains("caf\u{e9}"));
}

#[test]
fn garbage_still_parses_to_something() {
    let p = parse(b"\x00\x01not a message", "a@example.com");
    assert!(p.subject.is_empty());
}

#[test]
fn text_and_subject_are_capped() {
    let long = "x".repeat(50_000);
    let p = parse(&message("", &long), "a@example.com");
    assert_eq!(p.text.chars().count(), crate::mail::TEXT_CHARS);
    assert_eq!(one_line(&"y".repeat(500), 200).len(), 200);
}

#[test]
fn one_line_strips_header_injection() {
    assert_eq!(
        one_line("Hi\r\nBcc: x@evil.test", 200),
        "Hi Bcc: x@evil.test"
    );
    assert_eq!(one_line("  a \t b  ", 200), "a b");
}

#[test]
fn never_answers_bounces_programs_or_robots() {
    assert_eq!(sender_rules_out(""), Some(NoReply::Bounce));
    assert_eq!(sender_rules_out("<>"), Some(NoReply::Bounce));
    for program in [
        "MAILER-DAEMON@example.com",
        "no-reply@example.com",
        "owner-list@example.com",
        "list-request@example.com",
        "bounces+123@example.com",
        "not an address",
    ] {
        assert_eq!(
            sender_rules_out(program),
            Some(NoReply::Program),
            "{program}"
        );
    }
    assert_eq!(sender_rules_out("ana@example.com"), None);

    let cases = [
        ("Auto-Submitted: auto-replied\r\n", NoReply::Automatic),
        ("Auto-Submitted: auto-generated\r\n", NoReply::Automatic),
        (
            "X-Auto-Response-Suppress: OOF, AutoReply\r\n",
            NoReply::Automatic,
        ),
        ("Precedence: bulk\r\n", NoReply::Bulk),
        ("List-Id: <news.example.com>\r\n", NoReply::Bulk),
        (
            "List-Unsubscribe: <https://example.com/u>\r\n",
            NoReply::Bulk,
        ),
        (
            "Authentication-Results: mx.cloudflare.net; spf=pass smtp.mailfrom=example.com; dmarc=fail header.from=example.com\r\n",
            NoReply::Unauthenticated,
        ),
        (
            "ARC-Authentication-Results: i=1; mx.cloudflare.net; spf=fail smtp.mailfrom=example.com\r\n",
            NoReply::Unauthenticated,
        ),
        (
            "Received-SPF: fail (example.com: not permitted)\r\n",
            NoReply::Unauthenticated,
        ),
    ];
    for (header, want) in cases {
        let p = parse(&message(header, "hi"), "ana@example.com");
        assert_eq!(p.no_reply, Some(want), "{header}");
    }
    let report = b"From: a@example.com\r\nContent-Type: multipart/report; report-type=delivery-status; boundary=b\r\n\r\n--b--\r\n";
    assert_eq!(
        parse(report, "a@example.com").no_reply,
        Some(NoReply::Report)
    );
}

#[test]
fn answers_people_who_pass_or_have_no_verdict() {
    for header in [
        "Auto-Submitted: no\r\n",
        "Authentication-Results: mx.cloudflare.net; spf=pass; dkim=pass; dmarc=pass\r\n",
        "Received-SPF: pass (example.com)\r\n",
    ] {
        let p = parse(&message(header, "hi"), "ana@example.com");
        assert_eq!(p.no_reply, None, "{header}");
    }
}

#[test]
fn no_reply_names_round_trip() {
    for n in NoReply::ALL {
        assert_eq!(NoReply::parse(n.name()), Some(n));
        assert!(!n.says().is_empty());
    }
    assert_eq!(NoReply::parse("sent"), None);
}

#[test]
fn addresses_must_be_one_plain_mailbox() {
    assert!(answerable_address("ana@example.com"));
    for bad in [
        "",
        "@x",
        "a@",
        "a@b@c",
        "a b@c",
        "a@b\r\nBcc: x",
        "<a@b>",
        "a@b,c@d",
    ] {
        assert!(!answerable_address(bad), "{bad:?}");
    }
}

#[test]
fn the_answer_threads_and_marks_itself_automatic() {
    let answer = Answer {
        to: "ana@example.com",
        subject: "Please delete my data",
        message_id: "abc123@example.com",
        request_id: "19b49f0e2f8-1a2b3c4d",
        received_at: NOW,
    };
    let mail = raw(&answer, NOW).unwrap();
    let (head, body) = mail.split_once("\r\n\r\n").unwrap();
    assert!(head.contains(&format!("From: \"jimhillr privacy\" <{ADDRESS}>")));
    assert!(head.contains("To: <ana@example.com>"));
    assert!(head.contains("Subject: Re: Please delete my data"));
    assert!(head.contains("In-Reply-To: <abc123@example.com>"));
    assert!(head.contains("References: <abc123@example.com>"));
    assert!(head.contains("Auto-Submitted: auto-replied"));
    assert!(head.contains("Date: Wed, 23 Dec 2026 05:34:19 +0000"));
    assert!(head.contains("Message-ID: <answer-19b49f0e2f8-1a2b3c4d@jimhillr.com>"));
    assert!(body.contains("22 January 2027"));
    assert!(body.contains("Delete my account"));
    assert!(body.contains("19b49f0e2f8-1a2b3c4d"));
    assert!(body.is_ascii());
    assert!(!body.replace("\r\n", "").contains('\n'), "CRLF only");
    for line in body.split("\r\n") {
        assert!(line.len() < 78, "{line}");
    }
}

#[test]
fn the_answer_refuses_bad_addresses_and_odd_ids() {
    let mut answer = Answer {
        to: "a@b\r\nBcc: x@evil.test",
        subject: "x",
        message_id: "",
        request_id: "1",
        received_at: NOW,
    };
    assert!(raw(&answer, NOW).is_none());
    answer.to = "ana@example.com";
    answer.message_id = "a>\r\nBcc: <b";
    let mail = raw(&answer, NOW).unwrap();
    assert!(!mail.contains("In-Reply-To"));
    assert!(!mail.contains("\r\nBcc"));
}

#[test]
fn subjects_say_re_once_and_encode_non_ascii() {
    assert_eq!(subject(""), "We got your privacy request");
    assert_eq!(subject("RE: hello"), "RE: hello");
    assert_eq!(subject("hello\r\nBcc: x"), "Re: hello Bcc: x");
    assert_eq!(encode_header("plain"), "plain");
    assert_eq!(
        encode_header("Re: \u{c9}t\u{e9}"),
        "=?UTF-8?B?UmU6IMOJdMOp?="
    );
    let long = encode_header(&"\u{e9}".repeat(40));
    assert!(long.contains("\r\n "));
}

#[test]
fn base64_matches_the_rfc_vectors() {
    for (input, want) in [
        ("", ""),
        ("f", "Zg=="),
        ("fo", "Zm8="),
        ("foo", "Zm9v"),
        ("foob", "Zm9vYg=="),
        ("fooba", "Zm9vYmE="),
        ("foobar", "Zm9vYmFy"),
    ] {
        assert_eq!(base64(input.as_bytes()), want);
    }
}

#[test]
fn the_answer_promises_30_days_from_receipt() {
    assert!(text("x", NOW).contains("by\n22 January 2027"));
}

#[test]
fn admits_until_the_limits() {
    assert_eq!(admit(10, 0, 0), Ok(()));
    assert_eq!(admit(1024 * 1024 + 1, 0, 0), Err(Refuse::TooBig));
    assert_eq!(admit(10, PER_SENDER_DAY, 0), Err(Refuse::SenderBusy));
    assert_eq!(admit(10, 0, ALL_DAY), Err(Refuse::AllBusy));
    for r in [
        Refuse::TooBig,
        Refuse::SenderBusy,
        Refuse::AllBusy,
        Refuse::WrongAddress,
    ] {
        let reason = r.reason();
        assert!(reason.is_ascii() && !reason.contains(['\r', '\n']));
    }
}

#[test]
fn answers_once_a_day_per_sender_and_within_the_cap() {
    assert_eq!(reply_allowed(None, 0, 0), None);
    assert_eq!(reply_allowed(None, 1, 0), Some(NoReply::AlreadyAnswered));
    assert_eq!(reply_allowed(None, 0, REPLIES_DAY), Some(NoReply::DailyCap));
    assert_eq!(
        reply_allowed(Some(NoReply::Bulk), 0, 0),
        Some(NoReply::Bulk)
    );
}

#[test]
fn ids_are_unique_per_message_and_checked() {
    let a = request_id(1_798_004_059_123, b"one");
    let b = request_id(1_798_004_059_123, b"two");
    assert_ne!(a, b);
    assert!(valid_id(&a) && valid_id(&b));
    for bad in [
        "",
        "x",
        "1-2",
        "1-zzzzzzzz",
        "1-12345678-1",
        "'; DROP TABLE requests;--",
    ] {
        assert!(!valid_id(bad), "{bad}");
    }
}

#[test]
fn due_in_30_days_and_kept_two_years_after_answer() {
    assert_eq!(due_at(NOW), NOW + 30 * DAY);
    assert_eq!(erase_after(NOW), NOW + 730 * DAY);
}

#[test]
fn pane_sees_due_dates_and_the_auto_answer() {
    let row = OpenRow {
        id: "x-12345678".into(),
        received_at: NOW,
        due_at: due_at(NOW),
        envelope_from: "ana@example.com".into(),
        from_addr: "ana@example.com".into(),
        from_name: "Ana Person".into(),
        subject: "Delete".into(),
        text: "please".into(),
        raw_size: 300,
        reply: "sent".into(),
    };
    let open = open_request(row.clone(), NOW + DAY);
    assert_eq!(open.received, "2026-12-23");
    assert_eq!(open.due, "2027-01-22");
    assert_eq!(open.days_left, 29);
    assert_eq!(open.from, "Ana Person <ana@example.com>");
    assert_eq!(open.auto_answer, "sent at once");
    let late = open_request(
        OpenRow {
            reply: "unauthenticated".into(),
            from_name: String::new(),
            from_addr: String::new(),
            ..row
        },
        NOW + 31 * DAY,
    );
    assert_eq!(late.days_left, -1);
    assert_eq!(late.from, "ana@example.com");
    assert_eq!(late.auto_answer, "sender failed SPF or DMARC, not answered");
}

#[test]
fn closes_only_as_answered_or_spam() {
    assert_eq!(Close::parse("answered"), Some(Close::Answered));
    assert_eq!(Close::parse("spam"), Some(Close::Spam));
    assert_eq!(Close::parse("delete"), None);
}

#[test]
fn the_insert_matches_the_migration() {
    let columns = INSERT_SQL
        .split_once('(')
        .and_then(|(_, rest)| rest.split_once(')'))
        .map(|(cols, _)| cols)
        .unwrap();
    for column in columns.split(',').map(str::trim) {
        assert!(
            MIGRATION.contains(&format!("\n  {column} ")),
            "{column} is not in migrations/0001_requests.sql"
        );
    }
}

#[test]
fn version_json_names_the_deploy() {
    let v: serde_json::Value = serde_json::from_str(&version_json(|n| {
        (n == "DEPLOY_COMMIT").then(|| "abc".to_string())
    }))
    .unwrap();
    assert_eq!(v["commit"], "abc");
    assert_eq!(v["project"], "");
}
