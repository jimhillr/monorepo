use super::{DAY, Db, NOW, approved, checks, inbox, numbers, publish};
use crate::log::{Log, MAX_KEPT};
use crate::retry::{self, Outcome, PROBE};
use crate::sql::Sql;

const DOWN: Outcome = Outcome::Refused {
    status: 500,
    retry_after: None,
};

#[test]
fn an_event_goes_once_to_each_subscription_that_wants_it() {
    let mut other = inbox();
    other.key = "pane/feed".into();
    let (db, subs) = (Db::new(), [inbox(), other]);
    let log = Log::open(&db, &subs).unwrap();
    log.publish(&checks(1), NOW).unwrap();
    assert_eq!(log.due(NOW).unwrap(), []);
    publish(&log, [2, 3], NOW);

    let due = log.due(NOW).unwrap();
    let to: Vec<&str> = due.iter().map(|a| a.subscription.as_str()).collect();
    assert_eq!(to, ["genai/inbox", "pane/feed"]);
    assert_eq!(due[0].id, "genai/inbox:2-3");
    assert_eq!(numbers(&due[0].body), [2, 3]);
    log.finish(&due[0], Outcome::Delivered, NOW).unwrap();
    log.finish(&due[1], DOWN, NOW).unwrap();

    // One subscriber being down never holds up or repeats the other.
    let due = log.due(NOW + 3600).unwrap();
    assert_eq!(due.len(), 1);
    assert_eq!(due[0].subscription, "pane/feed");
}

#[test]
fn an_event_published_twice_is_kept_once() {
    let (db, subs) = (Db::new(), [inbox()]);
    let log = Log::open(&db, &subs).unwrap();
    let first = log.publish(&approved(1), NOW).unwrap();
    let again = log.publish(&approved(1), NOW + 5).unwrap();
    assert!(!first.duplicate && again.duplicate);
    assert_eq!(first.seq, again.seq);
    assert_eq!(numbers(&log.due(NOW + 5).unwrap()[0].body), [1]);
}

#[test]
fn a_retry_sends_the_same_events_under_the_same_id() {
    let (db, subs) = (Db::new(), [inbox()]);
    let log = Log::open(&db, &subs).unwrap();
    publish(&log, [1], NOW);
    let first = log.due(NOW).unwrap().remove(0);
    // More arrive while it is failing; they wait their turn.
    publish(&log, [2, 3], NOW);
    log.finish(&first, DOWN, NOW).unwrap();
    assert_eq!(log.due(NOW + 9).unwrap(), []);
    assert_eq!(log.wake_at(NOW + 1).unwrap(), NOW + 1, "the first sweep");
    log.swept(NOW + 1).unwrap();
    assert_eq!(log.wake_at(NOW + 1).unwrap(), NOW + 10);
    let again = log.due(NOW + 10).unwrap().remove(0);
    assert_eq!(again, first);
    log.finish(&again, Outcome::Delivered, NOW + 10).unwrap();
    let rest = log.due(NOW + 10).unwrap().remove(0);
    assert_eq!(numbers(&rest.body), [2, 3]);
}

#[test]
fn a_hub_that_dies_mid_delivery_tries_again() {
    let (db, subs) = (Db::new(), [inbox()]);
    publish(&Log::open(&db, &subs).unwrap(), [1], NOW);
    let first = Log::open(&db, &subs).unwrap().due(NOW).unwrap();
    let log = Log::open(&db, &subs).unwrap();
    assert_eq!(log.due(NOW + 1).unwrap(), [], "it may still be going");
    assert_eq!(log.due(NOW + 60).unwrap(), first);
}

#[test]
fn a_batch_waits_for_company_or_goes_when_full() {
    let mut sub = inbox();
    sub.batch.wait_seconds = 120;
    sub.batch.max_events = 3;
    let (db, subs) = (Db::new(), [sub]);
    let log = Log::open(&db, &subs).unwrap();
    log.swept(NOW).unwrap();
    publish(&log, [1], NOW);
    publish(&log, [2], NOW + 60);
    assert_eq!(log.due(NOW + 119).unwrap(), []);
    assert_eq!(log.wake_at(NOW + 60).unwrap(), NOW + 120);
    let due = log.due(NOW + 120).unwrap().remove(0);
    assert_eq!(numbers(&due.body), [1, 2]);
    log.finish(&due, Outcome::Delivered, NOW + 120).unwrap();

    publish(&log, 3..=6, NOW + 200);
    let due = log.due(NOW + 200).unwrap().remove(0);
    assert_eq!(numbers(&due.body), [3, 4, 5]);
}

#[test]
fn a_day_of_failures_parks_and_alerts_then_catches_up() {
    let (db, subs) = (Db::new(), [inbox()]);
    let log = Log::open(&db, &subs).unwrap();
    publish(&log, [1], NOW);
    let (mut now, mut tries) = (NOW, 0);
    while !log.report(now).unwrap().subscriptions[0].parked {
        now = log.wake_at(now).unwrap().max(now + 1);
        if log.sweep_at(now).unwrap() <= now {
            log.swept(now).unwrap();
        }
        for a in log.due(now).unwrap() {
            log.finish(&a, DOWN, now).unwrap();
            tries += 1;
        }
        assert!(now < NOW + 2 * DAY, "never parked");
    }
    assert!(now >= NOW + DAY);
    assert!((10..=20).contains(&tries), "{tries} tries in a day");
    let report = log.report(now).unwrap();
    assert_eq!(report.alerts[0].key, "operate/event-hub/parked/genai/inbox");
    assert!(report.alerts[0].what.contains("answered 500"));
    let said = serde_json::to_string(&report.alerts).unwrap();
    assert!(log.news(&said).unwrap());
    log.told(&said).unwrap();
    assert!(!log.news(&said).unwrap());

    // Parked, it is asked now and then, and gets everything once it's back.
    publish(&log, [2], now);
    assert_eq!(log.due(now + PROBE - 1).unwrap(), []);
    let probe = log.due(now + PROBE).unwrap().remove(0);
    log.finish(&probe, DOWN, now + PROBE).unwrap();
    assert_eq!(log.due(now + 2 * PROBE - 1).unwrap(), []);
    now += 2 * PROBE;
    let probe = log.due(now).unwrap().remove(0);
    log.finish(&probe, Outcome::Delivered, now).unwrap();
    assert_eq!(numbers(&log.due(now).unwrap()[0].body), [2]);
    assert_eq!(log.report(now).unwrap().alerts, []);
}

#[test]
fn a_410_parks_at_once_and_a_retry_after_is_kept() {
    let gone = Outcome::Refused {
        status: 410,
        retry_after: None,
    };
    assert!(retry::after(gone, 1, NOW, NOW).parked);
    let busy = |s| Outcome::Refused {
        status: 429,
        retry_after: Some(s),
    };
    assert_eq!(retry::after(busy(500), 1, NOW, NOW).at, NOW + 500);
    assert_eq!(retry::after(busy(1), 1, NOW, NOW).at, NOW + 10);
    assert_eq!(retry::after(busy(i64::MAX), 1, NOW, NOW).at, NOW + PROBE);
    assert_eq!(
        retry::after(Outcome::Timeout, 99, NOW, NOW).at,
        NOW + 14_400
    );
}

#[test]
fn a_full_log_refuses() {
    let (db, subs) = (Db::new(), [inbox()]);
    let log = Log::open(&db, &subs).unwrap();
    publish(&log, [1], NOW);
    let nearly = (MAX_KEPT - 1).to_string();
    db.run(
        "UPDATE facts SET value = ? WHERE name = 'head'",
        vec![nearly.as_str().into()],
    )
    .unwrap();
    publish(&log, [2], NOW);
    assert!(log.publish(&approved(3), NOW).is_err());
    // A repeat is still answered.
    assert!(log.publish(&approved(2), NOW).unwrap().duplicate);
}
