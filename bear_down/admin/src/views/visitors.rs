//! The **Visitors** page: today so far, the last 30 days, and both numbers
//! a day as a chart and as a table.

use dioxus::prelude::*;

use crate::account::Token;
use crate::traffic::{self, DayCount, Span, Traffic};

/// The chart's height in its own units, 100 for the top of the scale.
const TOP: f64 = 100.0;

/// Asks the live service once, when the page opens.
#[component]
pub fn Visitors(token: Token) -> Element {
    let traffic = use_resource(use_reactive!(
        |token| async move { traffic::read(&token).await }
    ));
    let now = crate::session::now();
    rsx! { Counts { traffic: traffic.read().clone(), now } }
}

/// The counts at `now`, in seconds since 1970. `traffic` is `None` while
/// they are being asked for and `Some(None)` when no answer made sense.
#[component]
pub fn Counts(traffic: Option<Option<Traffic>>, now: u64) -> Element {
    rsx! {
        section { class: "admin-card admin-visitors", aria_labelledby: "visitors",
            h1 { id: "visitors", "Visitors" }
            match traffic {
                None => rsx! {
                    p { class: "admin-quiet", role: "status", "Counting…" }
                },
                Some(None) => rsx! {
                    p { role: "alert", "The live service didn't say. Reload the page to try again." }
                },
                Some(Some(traffic)) => rsx! {
                    Numbers { today: traffic.today.clone().unwrap_or_default(), month: traffic.last_30_days.clone() }
                    Days { days: traffic.chart(now) }
                    p { class: "admin-quiet",
                        "Days start and end at midnight UTC. People who ask not to be counted aren't, so the real numbers are higher."
                    }
                },
            }
        }
    }
}

#[component]
fn Numbers(today: DayCount, month: Span) -> Element {
    rsx! {
        dl { class: "admin-numbers",
            Number { name: "Visitors today so far", number: grouped(today.visitors) }
            Number { name: "Visits today so far", number: grouped(today.visits) }
            Number { name: "Visitors in the last 30 days", number: range(&month) }
            Number { name: "Visits in the last 30 days", number: grouped(month.visits) }
        }
        if month.visitors_at_least != month.visitors_at_most {
            p { class: "admin-quiet",
                "Visitors over 30 days is a range because we never follow anyone from one day to the next. The low end is the busiest day alone. The high end is if nobody came on two days."
            }
        }
    }
}

#[component]
fn Number(name: String, number: String) -> Element {
    rsx! {
        div {
            dt { "{name}" }
            dd { "{number}" }
        }
    }
}

/// The days as a chart, one of them in words above it, and as a table.
#[component]
fn Days(days: Vec<DayCount>) -> Element {
    let mut picked = use_signal(|| None::<usize>);
    let (Some(first), Some(last)) = (days.first(), days.last()) else {
        return rsx! {
            p { class: "admin-quiet", "The chart starts once a whole day has been counted." }
        };
    };
    let shown = picked().filter(|&at| at < days.len());
    let day = shown.and_then(|at| days.get(at)).unwrap_or(last);
    let most = days.iter().map(|d| d.visits.max(d.visitors)).max();
    let scale = scale(most.unwrap_or(0));
    let label = format!(
        "Visitors and visits a day from {} to {}. The table below has every number.",
        first.date, last.date
    );
    rsx! {
        h2 { "Each day" }
        ul { class: "admin-legend", aria_hidden: "true",
            li { class: "admin-visits", span { "Visits" } }
            li { class: "admin-people", span { "Visitors" } }
        }
        p { class: "admin-day",
            strong { "{day.date}" }
            ": {people(day.visitors)}, {visits(day.visits)}"
        }
        div { class: "admin-chart",
            div { class: "admin-scale", aria_hidden: "true",
                span { {grouped(scale)} }
                span { {grouped(scale / 2)} }
                span { "0" }
            }
            svg {
                role: "img",
                "aria-label": "{label}",
                view_box: "0 0 {days.len()} 100",
                "preserveAspectRatio": "none",
                onpointerleave: move |_| picked.set(None),
                for y in ["0", "50", "100"] {
                    line { class: "admin-grid", x1: "0", x2: "{days.len()}", y1: y, y2: y }
                }
                if let Some(at) = shown {
                    line { class: "admin-picked", x1: middle(at), x2: middle(at), y1: "0", y2: "100" }
                }
                Line { class: "admin-visits", counts: days.iter().map(|d| d.visits).collect::<Vec<_>>(), scale }
                Line { class: "admin-people", counts: days.iter().map(|d| d.visitors).collect::<Vec<_>>(), scale }
                for at in 0..days.len() {
                    rect {
                        key: "{at}",
                        class: "admin-hit",
                        x: "{at}",
                        y: "0",
                        width: "1",
                        height: "100",
                        onpointerenter: move |_| picked.set(Some(at)),
                        onclick: move |_| picked.set(Some(at)),
                    }
                }
            }
            div { class: "admin-ends", aria_hidden: "true",
                span { "{first.date}" }
                if days.len() > 1 {
                    span { "{last.date}" }
                }
            }
        }
        details { class: "admin-table",
            summary { "Every day in a table" }
            table {
                thead {
                    tr {
                        th { scope: "col", "Day" }
                        th { scope: "col", "Visitors" }
                        th { scope: "col", "Visits" }
                    }
                }
                tbody {
                    for d in days.iter().rev() {
                        tr { key: "{d.date}",
                            th { scope: "row", "{d.date}" }
                            td { {grouped(d.visitors)} }
                            td { {grouped(d.visits)} }
                        }
                    }
                }
            }
        }
    }
}

/// One line of the chart with a dot on its last day. The dot is a line of no
/// length with round ends, which stays round however the chart is stretched.
#[component]
fn Line(class: String, counts: Vec<u32>, scale: u32) -> Element {
    let points: Vec<String> = (counts.iter().enumerate())
        .map(|(at, &count)| format!("{} {:.2}", middle(at), height(count, scale)))
        .collect();
    let end = points.last().cloned().unwrap_or_default();
    rsx! {
        path { class: "admin-line {class}", d: "M {points.join(\" L \")}" }
        path { class: "admin-dot {class}", d: "M {end} h 0" }
    }
}

/// The middle of the day at `at`.
fn middle(at: usize) -> String {
    format!("{at}.5")
}

/// How far down from the top of the scale `count` is.
fn height(count: u32, scale: u32) -> f64 {
    TOP - TOP * f64::from(count) / f64::from(scale.max(1))
}

/// The top of the chart: the first of 2, 4, 10, 20, 40, 100 and so on that
/// holds `most`, so half of it is a round number too.
fn scale(most: u32) -> u32 {
    let mut ten = 1_u32;
    loop {
        for step in [2, 4, 10] {
            let top = ten.saturating_mul(step);
            if top >= most {
                return top;
            }
        }
        ten = ten.saturating_mul(10);
    }
}

/// The two ends of how many different people came in the month.
fn range(month: &Span) -> String {
    if month.visitors_at_least == month.visitors_at_most {
        return grouped(month.visitors_at_most);
    }
    format!(
        "{} to {}",
        grouped(month.visitors_at_least),
        grouped(month.visitors_at_most)
    )
}

fn people(count: u32) -> String {
    let word = if count == 1 { "visitor" } else { "visitors" };
    format!("{} {word}", grouped(count))
}

fn visits(count: u32) -> String {
    let word = if count == 1 { "visit" } else { "visits" };
    format!("{} {word}", grouped(count))
}

/// 1234567 as "1,234,567".
fn grouped(number: u32) -> String {
    let digits = number.to_string();
    let mut out = String::new();
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

#[cfg(test)]
mod tests;
