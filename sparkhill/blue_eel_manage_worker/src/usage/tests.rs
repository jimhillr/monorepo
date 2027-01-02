//! What is counted, what is refused, and that none of it is about anyone.

use telemetry_visits::count::{Past, Today, traffic};

use super::crash::{ERRORS, KEEP_DAYS, KINDS_PER_DAY, REPORTS_PER_DAY, drop_old, is_page, keep};
use super::*;
use crate::access::tests::{NOW, run};
use crate::feedback::tests::Sqlite;

const SITE: &str = "https://blue-eel.jimhillr.com";

fn posted(post: Post, extra: &[(&str, &str)], body: &str) -> Outcome {
    let own = [("origin", SITE), ("content-type", "application/json")];
    check(
        post,
        "POST",
        SITE,
        |name| {
            let mut all = extra.iter().chain(&own);
            all.find(|(n, _)| *n == name).map(|(_, v)| (*v).to_owned())
        },
        body.as_bytes(),
    )
}

fn report(page: &str, place: &str, version: &str) -> String {
    serde_json::json!({ "page": page, "place": place, "version": version }).to_string()
}

fn crash(place: &str) -> Crash {
    Crash::read(&report("letter", place, "0.1.0")).expect("a report")
}

#[test]
fn a_page_says_only_whether_a_visit_starts() {
    assert_eq!(post(VISIT_PATH), Some(Post::Visit));
    assert_eq!(post("/api/visits"), None);
    for (body, starts) in [(r#"{"starts":true}"#, true), (r#"{"starts":false}"#, false)] {
        assert_eq!(
            posted(Post::Visit, &[], body),
            Outcome::Visit(Opened { starts })
        );
    }
    for body in ["", "{}", r#"{"starts":true,"learner":"l1"}"#] {
        assert!(matches!(
            posted(Post::Visit, &[], body),
            Outcome::Refuse(400, _)
        ));
    }
    let elsewhere = [("origin", "https://evil.example")];
    assert!(matches!(
        posted(Post::Visit, &elsewhere, r#"{"starts":true}"#),
        Outcome::Refuse(403, _)
    ));
}

#[test]
fn browsers_that_say_no_tests_and_crawlers_are_dropped() {
    let crash = report("letter", "src/state.rs:12", "0.1.0");
    for header in [
        ("dnt", "1"),
        ("sec-gpc", "1"),
        ("user-agent", "Mozilla/5.0 jimhillr-evals"),
        ("user-agent", "Mozilla/5.0 (compatible; Googlebot/2.1)"),
    ] {
        for (post, body) in [
            (Post::Visit, r#"{"starts":true}"#),
            (Post::Crash, crash.as_str()),
        ] {
            assert_eq!(posted(post, &[header], body), Outcome::Drop, "{header:?}");
        }
    }
}

#[test]
fn a_crash_report_has_no_room_for_words() {
    for place in [
        "src/state.rs:12",
        "dioxus-core-0.7.10/src/scope_arena.rs:88",
        "js:TypeError",
    ] {
        let body = report("agent-access", place, "0.1.0");
        assert!(
            matches!(posted(Post::Crash, &[], &body), Outcome::Crash(_)),
            "{place}"
        );
    }
    let long = format!("{}.rs:1", "a".repeat(200));
    for (page, place, version) in [
        // A name, a link's code, or an error's own words.
        ("Ava", "src/state.rs:12", "0.1.0"),
        ("/join#K7QF-92MP", "src/state.rs:12", "0.1.0"),
        ("letter", "Ava can't write b", "0.1.0"),
        ("letter", "src/state.rs:12 for Ava", "0.1.0"),
        ("letter", "src/state.rs:Ava", "0.1.0"),
        ("letter", "js:Ava", "0.1.0"),
        ("letter", long.as_str(), "0.1.0"),
        ("letter", "src/state.rs:12", "Ava"),
        ("letter", "src/state.rs:12", "0.1.0.Ava"),
    ] {
        let body = report(page, place, version);
        assert!(
            matches!(posted(Post::Crash, &[], &body), Outcome::Refuse(400, _)),
            "{body}"
        );
    }
    for extra in ["message", "user", "url"] {
        let mut body: serde_json::Value =
            serde_json::from_str(&report("letter", "js:Error", "0.1.0")).unwrap();
        body[extra] = "Ava".into();
        assert_eq!(Crash::read(&body.to_string()), None, "{extra}");
    }
    for page in ["home", "other", "letter", "support"] {
        assert!(is_page(page), "{page}");
    }
    for no_page in ["", "index", "404", "ava", "letter/ava"] {
        assert!(!is_page(no_page), "{no_page}");
    }
    assert!(ERRORS.iter().all(|e| e.ends_with("Error")));
}

#[test]
fn crashes_are_kept_as_counts_for_90_days() {
    let mut kept = Vec::new();
    assert!(keep(&mut kept, crash("src/a.rs:1"), 100));
    assert!(keep(&mut kept, crash("src/a.rs:1"), 100));
    assert!(keep(&mut kept, crash("src/a.rs:1"), 101));
    let times: Vec<_> = kept.iter().map(|k| (k.day, k.times)).collect();
    assert_eq!(times, [(100, 2), (101, 1)]);
    assert!(!drop_old(&mut kept, 99 + KEEP_DAYS));
    assert!(drop_old(&mut kept, 100 + KEEP_DAYS));
    assert_eq!(kept.len(), 1);
}

#[test]
fn a_script_cant_fill_the_crashes() {
    let mut kept = Vec::new();
    for line in 0..100 {
        keep(&mut kept, crash(&format!("src/a.rs:{line}")), 1);
    }
    assert_eq!(kept.len(), KINDS_PER_DAY);
    let mut stored = 0;
    for _ in 0..REPORTS_PER_DAY * 2 {
        stored += u32::from(keep(&mut kept, crash("src/a.rs:0"), 1));
    }
    assert_eq!(kept.iter().map(|k| k.times).sum::<u32>(), REPORTS_PER_DAY);
    assert!(stored < REPORTS_PER_DAY);
}

/// Each adult once, on real rows, whatever they did in the 30 days.
#[test]
fn adults_are_counted_by_the_day_they_were_last_seen() {
    let db = Sqlite::with_personas();
    let midnight = NOW / DAY * DAY;
    let first_day = midnight - 29 * DAY;
    for (sub, seen, sample) in [
        ("today", NOW, 0),
        ("the first day", first_day, 0),
        ("the day before it", first_day - 1, 0),
        ("sample|x", NOW, 1),
    ] {
        db.write_sql(&format!(
            "INSERT INTO blue_eel_adult_seen (sub, email, seen_at, sample)
             VALUES ('{sub}', 'pat@example.com', {seen}, {sample})"
        ));
    }
    let real = crate::persona::Scoped::new(&db, false);
    assert_eq!(run(adults(&real, NOW)).unwrap(), 2);
}

/// Seen late one evening and early the next morning is two days.
#[test]
fn an_adult_is_seen_again_each_day() {
    let db = Sqlite::with_personas();
    let real = crate::persona::Scoped::new(&db, false);
    let midnight = NOW / DAY * DAY;
    let seen = || db.query_i64("SELECT seen_at FROM blue_eel_adult_seen");
    for (at, kept) in [
        (midnight - 60, midnight - 60),
        (midnight - 30, midnight - 60),
        (midnight + 60, midnight + 60),
    ] {
        run(crate::retention::signed_in(
            &real,
            "auth0|pat",
            Some("pat@example.com"),
            at,
        ))
        .unwrap();
        assert_eq!(seen(), i64::try_from(kept).unwrap());
    }
}

#[test]
fn a_day_has_one_total() {
    let mut totals = Vec::new();
    for (day, adults) in [(1, 5), (1, 6), (2, 7)] {
        keep_total(&mut totals, Total { day, adults });
    }
    let kept: Vec<_> = totals.iter().map(|t| (t.day, t.adults)).collect();
    assert_eq!(kept, [(1, 6), (2, 7)]);
    assert!(totals_at(DAY * 9 + 7 * 60));
    assert!(!totals_at(DAY * 9 + 3_600 + 7 * 60));
}

#[test]
fn the_admin_reads_numbers_dates_and_lines_of_code() {
    let day = NOW / DAY;
    let mut open = Today::new(NOW, [7; 32]);
    open.count(
        Opened { starts: true },
        &pay_gate::client::Client::of(Some("203.0.113.9")),
        "Safari/1",
    );
    let mut past = Vec::new();
    telemetry_visits::count::keep(&mut past, Today::new(NOW - DAY, [7; 32]).close());
    let past: Vec<Past> = past;
    let mut crashes = Vec::new();
    keep(&mut crashes, crash("src/a.rs:1"), day);
    let counted = Counted {
        traffic: traffic(Some(&open), &past, NOW),
        totals: vec![Total {
            day: day - 1,
            adults: 3,
        }],
        crashes,
    };
    // The object answers JSON; the Worker reads it back.
    let counted: Counted = serde_json::from_str(&serde_json::to_string(&counted).unwrap()).unwrap();
    let read = answer(&counted, Some(4));
    assert_eq!(read["today"]["visitors"], 1);
    assert_eq!(read["today"]["date"], date(NOW));
    assert_eq!(read["days"].as_array().unwrap().len(), 1);
    assert_eq!(read["adults"]["last_30_days"], 4);
    assert_eq!(read["adults"]["days"][0]["adults"], 3);
    assert_eq!(read["crashes"][0]["times"], 1);
    assert_eq!(read["crashes"][0]["place"], "src/a.rs:1");
    assert!(answer(&counted, None)["adults"].is_null());
    let text = read.to_string();
    assert!(!text.contains("203.0") && !text.contains("Safari") && !text.contains("salt"));
}

/// Adults are counted only once the learner notice says so: the date Blue
/// Eel keeps of a sign-in was promised for one use.
#[test]
fn adults_wait_for_the_notice() {
    let wrangler = include_str!("../../wrangler.toml");
    let on = wrangler.contains(&format!("\n{ADULTS_SWITCH} = \"on\"\n"));
    let off = wrangler.contains(&format!("\n{ADULTS_SWITCH} = \"off\"\n"));
    assert!(on != off, "wrangler.toml sets {ADULTS_SWITCH} once");
    let notice = include_str!("../../../docs/privacy/learner-notice.toml");
    assert!(
        off || notice.contains("count how many adults used Blue Eel"),
        "the notice doesn't say adults are counted"
    );
}

#[test]
fn wrangler_binds_the_object_and_the_limiter() {
    let wrangler = include_str!("../../wrangler.toml");
    let limiter = wrangler
        .split("[[ratelimits]]")
        .find(|b| b.contains(&format!("name = \"{LIMITER}\"")))
        .expect("the limiter");
    assert!(limiter.contains(&format!("limit = {PER_IP}\n")));
    assert!(wrangler.contains("class_name = \"Usage\""));
    assert!(wrangler.contains("new_sqlite_classes = [\"Usage\"]"));
}
