use super::*;

const CONFIG: Config = Config {
    product: "blue-eel",
    topics: &["letter", "settings", "other"],
    limiter: "FEEDBACK_LIMITER",
};
const ORIGIN: &str = "https://blue-eel.jimhillr.com";
const BODY: &str = r#"{"product":"blue-eel","build":"abc1234","page":"/letters/a","topic":"letter","rating":5,"note":"Lovely. Call 312 555 1234"}"#;

fn from_page(name: &str) -> Option<String> {
    match name {
        "origin" => Some(ORIGIN.into()),
        "sec-fetch-site" => Some("same-origin".into()),
        "content-type" => Some("application/json".into()),
        _ => None,
    }
}

fn with<'a>(extra: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<String> + 'a {
    move |name| {
        extra
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, v)| (*v).to_owned())
            .or_else(|| from_page(name))
    }
}

fn status(outcome: &Outcome) -> u16 {
    match outcome {
        Outcome::Refuse { status, .. } => *status,
        Outcome::Drop | Outcome::Keep(_) => 202,
    }
}

#[test]
fn feedback_from_the_products_own_page_is_kept_scrubbed() {
    let Outcome::Keep(feedback) = check(&CONFIG, "POST", ORIGIN, from_page, BODY.as_bytes()) else {
        panic!("not kept");
    };
    assert_eq!(feedback.note.as_deref(), Some("Lovely. Call [number]"));
    assert_eq!(feedback.rating, Some(5));
}

#[test]
fn only_same_origin_posts_are_accepted() {
    // FDBK-004: the form posts to its page's own origin, and nothing else
    // can post for it.
    let other = check(
        &CONFIG,
        "POST",
        ORIGIN,
        with(&[("origin", "https://evil.example")]),
        BODY.as_bytes(),
    );
    assert_eq!(status(&other), 403);
    let cross = check(
        &CONFIG,
        "POST",
        ORIGIN,
        with(&[("sec-fetch-site", "cross-site")]),
        BODY.as_bytes(),
    );
    assert_eq!(status(&cross), 403);
    assert_eq!(status(&check(&CONFIG, "GET", ORIGIN, from_page, b"")), 405);
}

#[test]
fn only_a_small_json_body_the_model_accepts_is_kept() {
    let text = check(
        &CONFIG,
        "POST",
        ORIGIN,
        with(&[("content-type", "text/plain")]),
        BODY.as_bytes(),
    );
    assert_eq!(status(&text), 415);
    let big = vec![b' '; MAX_FEEDBACK_BODY + 1];
    assert_eq!(
        status(&check(&CONFIG, "POST", ORIGIN, from_page, &big)),
        413
    );
    assert_eq!(
        status(&check(&CONFIG, "POST", ORIGIN, from_page, &[0xff, 0xfe])),
        400
    );
}

#[test]
fn feedback_with_any_other_field_is_refused_by_the_route() {
    // FDBK-003: an id, cookie or screenshot never reaches the database.
    for extra in [r#""id":"u1""#, r#""cookie":"a=b""#, r#""screenshot":"x""#] {
        let body =
            format!(r#"{{"product":"blue-eel","build":"b","page":"/","topic":"other",{extra}}}"#);
        let outcome = check(&CONFIG, "POST", ORIGIN, from_page, body.as_bytes());
        assert_eq!(status(&outcome), 400, "{body}");
    }
}

#[test]
fn feedback_for_another_product_is_refused() {
    // FDBK-011: one product's route never keeps another's feedback.
    let body = r#"{"product":"bear-down","build":"b","page":"/","topic":"other"}"#;
    let outcome = check(&CONFIG, "POST", ORIGIN, from_page, body.as_bytes());
    assert_eq!(
        outcome,
        Outcome::Refuse {
            status: 400,
            message: "the feedback is for another product".into()
        }
    );
}

#[test]
fn synthetic_traffic_is_checked_but_never_kept() {
    let header = with(&[("x-jimhillr-synthetic", "1")]);
    assert_eq!(
        check(&CONFIG, "POST", ORIGIN, &header, BODY.as_bytes()),
        Outcome::Drop
    );
    let agent = with(&[("user-agent", "Mozilla/5.0 jimhillr-evals/1")]);
    assert_eq!(
        check(&CONFIG, "POST", ORIGIN, agent, BODY.as_bytes()),
        Outcome::Drop
    );
    // A bad synthetic body still gets its 400, so evals can check it.
    assert_eq!(status(&check(&CONFIG, "POST", ORIGIN, &header, b"{}")), 400);
}

#[test]
fn the_row_holds_only_what_the_person_sent() {
    let Outcome::Keep(feedback) = check(&CONFIG, "POST", ORIGIN, from_page, BODY.as_bytes()) else {
        panic!("not kept");
    };
    let row = insert(&feedback, &row_id(&[7; 16]), 1_766_400_000_000);
    let statement = product_db::Statement::insert(&row).unwrap();
    assert_eq!(
        statement.sql(),
        "INSERT INTO feedback (id, build, page, topic, created_at, rating, note) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)"
    );
    product_db::check_statement(&statement).unwrap();
}

#[test]
fn the_row_keeps_what_the_page_showed() {
    let body = r#"{"product":"blue-eel","build":"abc1234","page":"/","topic":"other","note":"It mattered",
        "about":{"item":"2026_12_PHI_DAL","shown":"doesnt_matter","variant":"b"}}"#;
    let Outcome::Keep(feedback) = check(&CONFIG, "POST", ORIGIN, from_page, body.as_bytes()) else {
        panic!("not kept");
    };
    let row = insert(&feedback, &row_id(&[7; 16]), 1_766_400_000_000);
    let statement = product_db::Statement::insert(&row).unwrap();
    assert_eq!(
        statement.sql(),
        "INSERT INTO feedback (id, build, page, topic, created_at, note, about_item, about_shown, variant) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)"
    );
    product_db::check_statement(&statement).unwrap();
}

#[test]
fn the_migration_makes_the_feedback_table() {
    let sql = migration().unwrap();
    assert!(sql.contains("CREATE TABLE IF NOT EXISTS feedback"), "{sql}");
    // FDBK-003: what the person picked and typed, the build and the time.
    let columns: Vec<&str> = FEEDBACK.columns.iter().map(|c| c.name).collect();
    assert_eq!(
        columns,
        [
            "id",
            "build",
            "page",
            "topic",
            "rating",
            "note",
            "about_item",
            "about_shown",
            "variant",
            "created_at"
        ]
    );
    assert_eq!(sql, include_str!("../migrations/0001_feedback.sql"));
}

#[test]
fn a_full_budget_says_try_tomorrow() {
    let (status, words) = write_failed(&product_db::Error::OverBudget { budget: 10_000 });
    assert_eq!(status, 503);
    assert!(words.contains("tomorrow"));
}

#[test]
fn row_ids_are_32_hex_characters() {
    let id = row_id(&[0xab; 16]);
    assert_eq!(id.len(), 32);
    assert!(id.chars().all(|c| c.is_ascii_hexdigit()));
}
