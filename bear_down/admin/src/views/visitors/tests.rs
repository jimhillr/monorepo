use super::*;

/// Noon UTC on Jan 3, 2027.
const NOW: u64 = 1_798_977_600;

fn render(traffic: Option<Option<Traffic>>) -> String {
    let props = CountsProps { traffic, now: NOW };
    let mut dom = VirtualDom::new_with_props(Counts, props);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom).replace("&#39;", "'")
}

fn count(date: &str, visitors: u32, visits: u32) -> DayCount {
    DayCount {
        date: date.into(),
        visitors,
        visits,
    }
}

fn traffic() -> Traffic {
    Traffic {
        today: Some(count("2027-01-03", 12, 1_345)),
        last_30_days: Span {
            visits: 3_210,
            visitors_at_least: 70,
            visitors_at_most: 110,
        },
        days: vec![count("2027-01-02", 70, 90), count("2026-12-31", 40, 1)],
    }
}

#[test]
fn today_and_the_month_are_shown_and_the_range_says_why() {
    let html = render(Some(Some(traffic())));
    for words in ["1,345", "3,210", "70 to 110", "we never follow anyone"] {
        assert!(html.contains(words), "{words}");
    }
    let mut sure = traffic();
    sure.last_30_days.visitors_at_least = 110;
    let html = render(Some(Some(sure)));
    assert!(!html.contains("110 to") && !html.contains("we never follow anyone"));
}

#[test]
fn every_day_is_in_the_table_and_the_last_one_in_words() {
    let html = render(Some(Some(traffic())));
    for day in ["Dec 31, 2026", "Jan 1, 2027", "Jan 2, 2027"] {
        let row = format!("<th scope=\"row\">{day}</th>");
        assert!(html.contains(&row), "{day}");
    }
    assert!(html.contains("70 visitors, 90 visits"));
    assert_eq!(html.matches("admin-hit").count(), 3);
}

#[test]
fn no_answer_is_not_nobody() {
    let html = render(Some(None));
    assert!(html.contains("didn't say") && !html.contains("today so far"));
    assert!(render(None).contains("Counting…"));
}

#[test]
fn before_the_first_whole_day_there_is_no_chart() {
    let html = render(Some(Some(Traffic::default())));
    assert!(html.contains("starts once a whole day") && !html.contains("<svg"));
    assert!(html.contains("<dd>0</dd>"));
}

#[test]
fn the_scale_is_round_and_holds_the_biggest_day() {
    for (most, top) in [(0, 2), (2, 2), (3, 4), (5, 10), (11, 20), (1_001, 2_000)] {
        assert_eq!(scale(most), top, "{most}");
    }
    assert_eq!(scale(u32::MAX), u32::MAX);
}

#[test]
fn counts_read_as_plain_words() {
    assert_eq!(people(1), "1 visitor");
    assert_eq!(visits(2), "2 visits");
    assert_eq!(grouped(1_234_567), "1,234,567");
}
