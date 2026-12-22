//! The reader on the host: the parse (against the API Worker's own
//! `body`), failing closed, holding the answer for the session, and the
//! zero-flags build making no call.

use std::cell::Cell;

use auth_sdk_authz::flags::decl::{Flags, Personas};
use auth_sdk_authz::flags::{Resolved, UserSetting, api, codegen};

use super::*;

const DECLARED: &[Declared] = &[
    Declared {
        key: "sponsor",
        choices: &["off", "on"],
        default: "off",
    },
    Declared {
        key: "theme",
        choices: &["classic", "earthy", "bright"],
        default: "classic",
    },
];

const FLAGS: &str = r#"
    [[flag]]
    key = "sponsor"
    description = "The sponsor buttons."

    [[flag]]
    key = "theme"
    description = "The colors."
    choices = ["classic", "earthy", "bright"]
"#;

const PERSONAS: &str = r#"
    [[sample]]
    key = "sample_family"
    description = "A sample family."

    [[persona]]
    key = "new_fan"
    name = "New \"fan\" <b>"
    description = "Someone new."
    flags = { theme = "bright" }
    sample = "sample_family"
"#;

fn setting(flag: &str, choice: &str, expires_at: Option<u64>) -> UserSetting {
    UserSetting {
        sub: "auth0|me".to_owned(),
        flag: flag.to_owned(),
        choice: choice.to_owned(),
        expires_at,
        set_by: "auth0|me".to_owned(),
        set_at: 1,
        why: "testing".to_owned(),
    }
}

#[test]
fn reads_what_the_api_worker_writes() {
    let flags = Flags::parse(FLAGS).unwrap_or_default();
    let personas = Personas::parse(PERSONAS, &flags, None).unwrap_or_default();
    let mine = [
        setting("sponsor", "on", None),
        setting("@persona", "new_fan", Some(5_000)),
    ];
    let resolved = Resolved::resolve(&flags, &personas, None, Some(&mine), 10);
    let choices = Choices::parse(DECLARED, &api::body(&resolved));
    assert_eq!(
        choices
            .as_ref()
            .map(|c| (c.choice("sponsor"), c.choice("theme"))),
        Ok((Some("on"), Some("bright")))
    );
    let persona = choices.ok().and_then(|c| c.persona().cloned());
    assert_eq!(
        persona,
        Some(Persona {
            key: "new_fan".to_owned(),
            name: "New \"fan\" <b>".to_owned(),
            sample: Some("sample_family".to_owned()),
            expires_at: 5_000,
        })
    );
    assert_eq!(api::PATH, PATH);
}

#[test]
fn the_defaults_answer_reads_as_the_defaults() {
    let flags = Flags::parse(FLAGS).unwrap_or_default();
    let body = api::body(&Resolved::defaults(&flags));
    assert_eq!(
        Choices::parse(DECLARED, &body),
        Ok(Choices::defaults(DECLARED))
    );
}

#[test]
fn unknown_flags_and_choices_fall_back_per_flag() {
    let body = r#"{"flags":{"sponsor":"maybe","theme":"earthy","later":"on"},"persona":null}"#;
    let choices = Choices::read(DECLARED, body);
    assert!(choices.is("sponsor", "off"));
    assert!(choices.is("theme", "earthy"));
    assert_eq!(choices.choice("later"), None);
    assert!(!choices.is("later", "on"));
    assert_eq!(choices.persona(), None);
}

#[test]
fn a_missing_flag_gets_its_default() {
    let choices = Choices::read(DECLARED, r#"{"flags":{"theme":"bright"}}"#);
    assert!(choices.is("sponsor", "off"));
    assert!(choices.is("theme", "bright"));
}

#[test]
fn a_wrong_shape_gives_every_default() {
    for body in [
        "",
        "<html>",
        "[]",
        r#"{"persona":null}"#,
        r#"{"flags":[]}"#,
        r#"{"flags":{"sponsor":true,"theme":"bright"}}"#,
        r#"{"flags":{"theme":"bright"},"persona":{"key":"x"}}"#,
        r#"{"flags":{"theme":"bright"},"persona":{"key":"x","name":"X","sample":1,"expires_at":1}}"#,
        r#"{"flags":{"theme":"bright"},"persona":{"key":"x","name":"X","expires_at":-1}}"#,
    ] {
        assert!(Choices::parse(DECLARED, body).is_err(), "{body}");
        assert_eq!(
            Choices::read(DECLARED, body),
            Choices::defaults(DECLARED),
            "{body}"
        );
    }
}

/// Counts calls and answers each with `answer`.
struct Fake {
    calls: Cell<u32>,
    answer: Result<String, FlagsError>,
}

impl Fake {
    fn new(answer: Result<&str, FlagsError>) -> Self {
        Self {
            calls: Cell::new(0),
            answer: answer.map(str::to_owned),
        }
    }

    fn get(
        &self,
        want_token: Option<&'static str>,
    ) -> impl FnOnce(String, Option<String>) -> std::future::Ready<Result<String, FlagsError>> + '_
    {
        move |url, token| {
            self.calls.set(self.calls.get() + 1);
            assert_eq!(url, "https://api.example.jimhillr.com/v1/flags");
            assert_eq!(token.as_deref(), want_token);
            std::future::ready(self.answer.clone())
        }
    }
}

const API: &str = "https://api.example.jimhillr.com/";
const ON: &str = r#"{"flags":{"sponsor":"on"},"persona":null}"#;

#[tokio::test]
async fn reads_once_per_token_and_again_after_forget() {
    let reader = ApiReader::new(DECLARED);
    let fake = Fake::new(Ok(ON));
    for _ in 0..3 {
        let choices = reader
            .load_with(API, Some("t1"), fake.get(Some("t1")))
            .await;
        assert!(choices.is("sponsor", "on"));
    }
    assert_eq!(fake.calls.get(), 1);

    reader
        .load_with(API, Some("t2"), fake.get(Some("t2")))
        .await;
    reader.load_with(API, None, fake.get(None)).await;
    assert_eq!(fake.calls.get(), 3);

    reader.forget();
    reader.load_with(API, None, fake.get(None)).await;
    assert_eq!(fake.calls.get(), 4);
}

#[tokio::test]
async fn a_failed_request_gives_the_defaults_for_the_session() {
    for answer in [
        Err(FlagsError::Status(503)),
        Err(FlagsError::Request("offline".to_owned())),
        Ok("not json"),
    ] {
        let reader = ApiReader::new(DECLARED);
        let fake = Fake::new(answer);
        for _ in 0..2 {
            let choices = reader.load_with(API, Some("t"), fake.get(Some("t"))).await;
            assert_eq!(choices, Choices::defaults(DECLARED));
        }
        assert_eq!(fake.calls.get(), 1);
    }
}

// The zero-flags build: what codegen writes for an app with no
// `authz/flags.toml` (kept in `testdata/` and checked against codegen
// below) is `NoFlags`, which has no request code to call.
mod zero_flags {
    include!("testdata/no_flags.rs");
}

// And for the flags above, an `ApiReader` over the same list.
mod two_flags {
    include!("testdata/two_flags.rs");
}

#[tokio::test]
async fn the_zero_flags_build_makes_no_call() {
    let reader: &NoFlags = &zero_flags::READER;
    assert!(zero_flags::DECLARED.is_empty());
    // An address nothing answers: a call would fail or hang, not pass.
    let choices = reader.load("http://192.0.2.1", Some("t")).await;
    assert_eq!(choices, Choices::defaults(&[]));
    assert_eq!(choices.choice("sponsor"), None);
    reader.forget();
}

#[test]
fn the_generated_files_are_what_codegen_writes() {
    assert_eq!(
        codegen::rust_for(None).ok().as_deref(),
        Some(include_str!("testdata/no_flags.rs"))
    );
    assert_eq!(
        codegen::rust_for(Some(FLAGS)).ok().as_deref(),
        Some(include_str!("testdata/two_flags.rs"))
    );
    let _: &ApiReader = &two_flags::READER;
    assert_eq!(two_flags::DECLARED, DECLARED);
}
