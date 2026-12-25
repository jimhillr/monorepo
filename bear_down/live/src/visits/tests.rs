//! The counting, and what is kept of it.

use super::*;

/// 2026-12-25T18:00:00Z.
const NOW: u64 = 1_798_221_600;
const SITE: &str = "https://bear-down.jimhillr.com";
const STARTS: Opened = Opened { starts: true };
const GOES_ON: Opened = Opened { starts: false };

fn today() -> Today {
    Today::new(NOW, [7; 32])
}

fn client(n: u32) -> Client {
    Client::of(Some(&std::net::Ipv4Addr::from(0x0a00_0000 + n).to_string()))
}

fn posted(extra: &[(&str, &str)], body: &str) -> Outcome {
    let headers = [("origin", SITE), ("content-type", "application/json")];
    check(
        "POST",
        SITE,
        |name| {
            let mut all = extra.iter().chain(&headers);
            all.find(|(n, _)| *n == name).map(|(_, v)| (*v).to_owned())
        },
        body.as_bytes(),
    )
}

#[test]
fn a_page_says_only_whether_a_visit_starts() {
    assert_eq!(posted(&[], r#"{"starts":true}"#), Outcome::Count(STARTS));
    assert_eq!(posted(&[], r#"{"starts":false}"#), Outcome::Count(GOES_ON));
    for body in ["", "{}", r#"{"starts":1}"#, r#"{"starts":true,"id":1}"#] {
        assert!(
            matches!(posted(&[], body), Outcome::Refuse(400, _)),
            "{body}"
        );
    }
    let elsewhere = [("origin", "https://evil.example")];
    assert!(matches!(
        posted(&elsewhere, r#"{"starts":true}"#),
        Outcome::Refuse(..)
    ));
}

#[test]
fn opted_out_browsers_tests_and_crawlers_are_not_counted() {
    for header in [
        ("dnt", "1"),
        ("sec-gpc", "1"),
        ("x-jimhillr-synthetic", "1"),
        ("user-agent", "Mozilla/5.0 jimhillr-evals"),
        ("user-agent", "Mozilla/5.0 (compatible; Googlebot/2.1)"),
        ("user-agent", "Mozilla/5.0 HeadlessChrome/140.0"),
    ] {
        assert_eq!(
            posted(&[header], r#"{"starts":true}"#),
            Outcome::Drop,
            "{header:?}"
        );
    }
}

#[test]
fn one_fan_is_one_visitor_however_many_pages_they_open() {
    let mut day = today();
    assert!(day.count(STARTS, &client(1), "Safari"));
    for _ in 0..9 {
        day.count(GOES_ON, &client(1), "Safari");
    }
    day.count(STARTS, &client(1), "Safari");
    let kept = day.close();
    assert_eq!((kept.visitors, kept.visits), (1, 2));
}

#[test]
fn two_browsers_at_one_address_are_two_visitors() {
    let mut day = today();
    day.count(STARTS, &client(1), "Safari");
    day.count(STARTS, &client(1), "Firefox");
    assert_eq!(day.close().visitors, 2);
}

#[test]
fn a_tab_left_open_overnight_is_a_visit_when_it_reloads() {
    let mut day = today();
    day.count(GOES_ON, &client(1), "Safari");
    assert_eq!(day.close().visits, 1);
}

#[test]
fn visitors_are_counted_within_a_few_percent() {
    for people in [10, 100, 1_000, 6_000, 40_000] {
        let mut day = today();
        for n in 0..people {
            day.count(STARTS, &client(n), "Safari");
        }
        let kept = day.close();
        assert_eq!(kept.visits, people);
        let off = kept.visitors.abs_diff(people);
        assert!(
            off * 100 <= people * 6,
            "{people} counted as {}",
            kept.visitors
        );
    }
}

#[test]
fn nothing_stored_names_a_visitor_and_the_day_ends_with_two_numbers() {
    let mut day = today();
    let who = Client::of(Some("203.0.113.9"));
    day.count(STARTS, &who, "Safari/1");
    let stored = serde_json::to_string(&day).unwrap();
    assert!(!stored.contains("203.0") && !stored.contains("Safari"));
    let back: Today = serde_json::from_str(&stored).unwrap();
    assert_eq!(back, day);

    let kept = serde_json::to_value(day.close()).unwrap();
    let day_number = NOW / time::DAY;
    assert_eq!(
        kept,
        serde_json::json!({ "day": day_number, "visitors": 1, "visits": 1 })
    );

    // Another day's salt puts the same fan somewhere else.
    let mut next = Today::new(NOW + time::DAY, [8; 32]);
    next.count(STARTS, &who, "Safari/1");
    assert_ne!(next.sketch, day.sketch);
}

#[test]
fn a_script_stops_counting_at_the_days_cap() {
    let mut day = today();
    day.loads = LOADS_PER_DAY - 1;
    assert!(day.count(STARTS, &client(1), ""));
    assert!(!day.count(STARTS, &client(2), ""));
    assert_eq!(day.close().visits, 1);
}

#[test]
fn a_month_is_a_range_over_the_last_30_finished_days() {
    let today_number = NOW / time::DAY;
    let day = |ago, visitors, visits| Past {
        day: today_number - ago,
        visitors,
        visits,
    };
    let past = [day(31, 900, 900), day(30, 5, 9), day(2, 40, 60)];
    let mut open = today();
    open.count(STARTS, &client(1), "");
    let read = traffic(Some(&open), &past, NOW);
    assert_eq!(
        read.last_30_days,
        Span {
            visits: 69,
            visitors_at_least: 40,
            visitors_at_most: 45,
        }
    );
    let first = read.today.unwrap();
    assert_eq!((first.date.as_str(), first.visits), ("2026-12-25", 1));
    assert_eq!(read.days.len(), 3);
    assert_eq!(read.days[0].date, "2026-12-23");

    // A day that is over but not closed yet is a finished day.
    let later = traffic(Some(&open), &past, NOW + time::DAY);
    assert_eq!(later.today, None);
    assert_eq!(later.days[0].date, "2026-12-25");
    assert_eq!(traffic(None, &[], NOW).last_30_days, Span::default());
}

#[test]
fn old_days_are_dropped() {
    let mut past = Vec::new();
    for day in 0..=KEEP_DAYS as u64 {
        keep(
            &mut past,
            Past {
                day,
                visitors: 1,
                visits: 1,
            },
        );
    }
    assert_eq!(past.len(), KEEP_DAYS);
    assert_eq!(past[0].day, 1);
}
