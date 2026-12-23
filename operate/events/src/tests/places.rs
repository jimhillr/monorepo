use super::{DAY, Db, NOW, checks, inbox, list, numbers, publish};
use crate::log::{KEEP, Log};
use crate::retry::Outcome;

#[test]
fn a_reader_catches_up_from_its_place() {
    let (db, subs) = (Db::new(), [list()]);
    let log = Log::open(&db, &subs).unwrap();
    publish(&log, 1..=5, NOW);
    assert_eq!(log.due(NOW).unwrap(), [], "never pushed");

    let page = log.read("pane/list", None, 2).unwrap().unwrap();
    assert_eq!(numbers(&page.events), [1, 2]);
    assert!(page.more);
    // Reading alone moves nothing: a reader that dies reads them again.
    assert_eq!(log.read("pane/list", None, 2).unwrap().unwrap(), page);
    let page = log.read("pane/list", Some(page.next), 10).unwrap().unwrap();
    assert_eq!(numbers(&page.events), [3, 4, 5]);
    assert!(!page.more);
    let page = log.read("pane/list", Some(page.next), 10).unwrap().unwrap();
    assert_eq!(page.events, "[]");

    // A place never goes back, or past the end.
    log.read("pane/list", Some(0), 10).unwrap().unwrap();
    assert_eq!(
        log.read("pane/list", None, 10).unwrap().unwrap().events,
        "[]"
    );
    log.read("pane/list", Some(1 << 40), 10).unwrap().unwrap();
    publish(&log, [6], NOW);
    let page = log.read("pane/list", None, 10).unwrap().unwrap();
    assert_eq!(numbers(&page.events), [6]);
    assert_eq!(log.read("pane/other", None, 10).unwrap(), None);
}

#[test]
fn a_pushed_subscriber_can_read_too_and_isnt_sent_those_again() {
    let (db, subs) = (Db::new(), [inbox()]);
    let log = Log::open(&db, &subs).unwrap();
    publish(&log, 1..=3, NOW);
    let attempt = log.due(NOW).unwrap().remove(0);
    log.finish(&attempt, Outcome::Timeout, NOW).unwrap();
    log.read("genai/inbox", Some(3), 10).unwrap().unwrap();
    assert_eq!(log.due(NOW + DAY).unwrap(), []);
    // The late answer to that attempt changes nothing.
    log.finish(&attempt, Outcome::Delivered, NOW + 1).unwrap();
    publish(&log, [4], NOW + 2);
    assert_eq!(numbers(&log.due(NOW + 2).unwrap()[0].body), [4]);
}

#[test]
fn the_log_keeps_a_week_and_says_who_missed_what() {
    let (db, subs) = (Db::new(), [inbox(), list()]);
    let log = Log::open(&db, &subs).unwrap();
    publish(&log, [1], NOW);
    log.publish(&checks(2), NOW).unwrap();
    publish(&log, [3], NOW + DAY);
    log.sweep(NOW + KEEP - 1).unwrap();
    assert_eq!(
        numbers(&log.read("pane/list", None, 9).unwrap().unwrap().events),
        [1, 2, 3]
    );

    log.sweep(NOW + KEEP).unwrap();
    let report = log.report(NOW + KEEP).unwrap();
    let missed: Vec<i64> = report.subscriptions.iter().map(|s| s.missed).collect();
    assert_eq!(missed, [1, 2]);
    assert_eq!(report.alerts[1].key, "operate/event-hub/missed/pane/list");
    let page = log.read("pane/list", None, 9).unwrap().unwrap();
    assert_eq!((numbers(&page.events), page.missed), (vec![3], 2));
    // Told once: moving on clears it.
    let page = log.read("pane/list", Some(page.next), 9).unwrap().unwrap();
    assert_eq!(page.missed, 2);
    assert_eq!(log.read("pane/list", None, 9).unwrap().unwrap().missed, 0);

    // An empty log still counts on from where it was.
    log.sweep(NOW + 9 * DAY).unwrap();
    publish(&log, [4], NOW + 9 * DAY);
    let page = log.read("pane/list", None, 9).unwrap().unwrap();
    assert_eq!((numbers(&page.events), page.next), (vec![4], 4));
}

#[test]
fn places_follow_the_subscription_files() {
    let db = Db::new();
    let one = [inbox()];
    let log = Log::open(&db, &one).unwrap();
    publish(&log, [1], NOW);
    let attempt = log.due(NOW).unwrap().remove(0);
    log.finish(&attempt, Outcome::NoSecret, NOW).unwrap();

    // A new subscription hears from now on; the old one keeps its place.
    let two = [inbox(), list()];
    let log = Log::open(&db, &two).unwrap();
    assert_eq!(
        log.read("pane/list", None, 9).unwrap().unwrap().events,
        "[]"
    );
    assert_eq!(log.due(NOW + 1).unwrap(), [], "still waiting to retry");

    // Changing a file tries again at once.
    let mut fixed = [inbox()];
    fixed[0].batch.max_events = 9;
    let log = Log::open(&db, &fixed).unwrap();
    assert_eq!(numbers(&log.due(NOW + 1).unwrap()[0].body), [1]);
    assert_eq!(log.read("pane/list", None, 9).unwrap(), None);

    // Off is the same as gone, and coming back starts from now.
    let mut off = [inbox()];
    off[0].on = false;
    let log = Log::open(&db, &off).unwrap();
    assert_eq!(log.report(NOW).unwrap().subscriptions, []);
    let log = Log::open(&db, &one).unwrap();
    assert_eq!(log.due(NOW + DAY).unwrap(), []);
}
