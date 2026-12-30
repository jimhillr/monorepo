//! The admin's **Usage** page (sparkhill decision 0010): how many people
//! use Blue Eel, as numbers only, and where a signed-in adult's page broke.
//! The Worker answers it at [`USAGE_PATH`] and refuses anyone but the admin.

use dioxus::prelude::*;
use serde::Deserialize;

use crate::experts::feedback::client;

/// The numbers, on the API Worker.
const USAGE_PATH: &str = "/api/usage";
/// The days the page lists; the Worker keeps over two years.
const DAYS: usize = 30;

/// What the Worker answers (`../../../blue_eel_manage_worker/src/usage.rs`).
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
pub struct Usage {
    today: Option<Day>,
    last_30_days: Span,
    days: Vec<Day>,
    /// `None` while signed-in adults aren't counted.
    adults: Option<Adults>,
    crashes: Vec<Crash>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
struct Day {
    date: String,
    visitors: u32,
    visits: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
struct Span {
    visits: u32,
    visitors_at_least: u32,
    visitors_at_most: u32,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
struct Adults {
    last_30_days: u32,
    days: Vec<AdultsDay>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
struct AdultsDay {
    date: String,
    adults: u32,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
struct Crash {
    date: String,
    version: String,
    page: String,
    place: String,
    times: u32,
}

impl Usage {
    /// The adults counted for the 30 days that ended on `date`, or a dash.
    fn adults_on(&self, date: &str) -> String {
        self.adults
            .as_ref()
            .and_then(|a| a.days.iter().find(|d| d.date == date))
            .map_or_else(|| "–".to_owned(), |d| d.adults.to_string())
    }
}

/// How many different visitors there were in 30 days: a range, because one
/// day is never matched to another.
fn range(span: &Span) -> String {
    if span.visitors_at_least == span.visitors_at_most {
        span.visitors_at_least.to_string()
    } else {
        format!("{} to {}", span.visitors_at_least, span.visitors_at_most)
    }
}

/// The page for the signed-in admin.
#[component]
pub fn UsagePage(token: String) -> Element {
    let read = use_resource(use_reactive!(|(token,)| async move {
        client::call::<Usage, ()>(&crate::experts::api_url(USAGE_PATH), &token, None).await
    }));
    rsx! {
        section { class: "manage-card usage",
            h1 { "Usage" }
            p { class: "manage-subtitle",
                "Numbers only. Nothing here says who, and a learner's session is never counted."
            }
            match read() {
                None => rsx! { p { role: "status", "Loading…" } },
                Some(Err(words)) => rsx! { p { role: "alert", "{words}" } },
                Some(Ok(usage)) => rsx! { Numbers { usage } },
            }
        }
    }
}

/// The numbers, once they are read.
#[component]
fn Numbers(usage: Usage) -> Element {
    let span = usage.last_30_days.clone();
    let rows = usage.today.iter().chain(usage.days.iter().take(DAYS));
    rsx! {
        h2 { "Last 30 days" }
        ul {
            li { "Visits: {span.visits}" }
            li { "Visitors: {range(&span)}" }
            li {
                match &usage.adults {
                    Some(adults) => rsx! { "Adults who signed in: {adults.last_30_days}" },
                    None => rsx! { "Adults who signed in: not counted yet" },
                }
            }
        }
        p { class: "manage-subtitle",
            "Visitors are a range because one day is never matched to another. A browser that asks not to be tracked isn't counted. Adults are guardians and educators."
        }
        h2 { "Each day (UTC)" }
        if usage.today.is_none() && usage.days.is_empty() {
            p { "Nobody has been counted yet." }
        } else {
            // Focusable, so a keyboard can scroll it sideways on a small screen.
            div { class: "tracings-scroll", role: "region", "aria-label": "Each day", tabindex: "0",
                table { class: "tracings-table",
                    thead {
                        tr {
                            th { scope: "col", "Day" }
                            th { scope: "col", "Visitors" }
                            th { scope: "col", "Visits" }
                            th { scope: "col", "Adults, 30 days" }
                        }
                    }
                    tbody {
                        for day in rows {
                            tr { key: "{day.date}",
                                th { scope: "row", "{day.date}" }
                                td { "{day.visitors}" }
                                td { "{day.visits}" }
                                td { {usage.adults_on(&day.date)} }
                            }
                        }
                    }
                }
            }
        }
        h2 { "Crashes, last 90 days" }
        p { class: "manage-subtitle",
            "From signed-in adults' pages: the page, the line of code and the version. Never what the error said."
        }
        if usage.crashes.is_empty() {
            p { "None." }
        } else {
            div { class: "tracings-scroll", role: "region", "aria-label": "Crashes", tabindex: "0",
                table { class: "tracings-table",
                    thead {
                        tr {
                            th { scope: "col", "Day" }
                            th { scope: "col", "Page" }
                            th { scope: "col", "Where" }
                            th { scope: "col", "Version" }
                            th { scope: "col", "Times" }
                        }
                    }
                    tbody {
                        for (i , crash) in usage.crashes.iter().enumerate() {
                            tr { key: "{i}",
                                th { scope: "row", "{crash.date}" }
                                td { "{crash.page}" }
                                td { "{crash.place}" }
                                td { "{crash.version}" }
                                td { "{crash.times}" }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ANSWER: &str = r#"{
        "today": {"date":"2026-12-30","visitors":3,"visits":4},
        "last_30_days": {"visits":90,"visitors_at_least":12,"visitors_at_most":70},
        "days": [{"date":"2026-12-29","visitors":12,"visits":15}],
        "adults": {"last_30_days":9,"days":[{"date":"2026-12-29","adults":8}]},
        "crashes": [{"date":"2026-12-29","version":"0.1.0","page":"sharing","place":"src/grants.rs:88","times":2}]
    }"#;

    fn render(answer: &str) -> String {
        let usage: Usage = serde_json::from_str(answer).expect("the Worker's answer");
        let mut dom = VirtualDom::new_with_props(Numbers, NumbersProps { usage });
        dom.rebuild_in_place();
        dioxus_ssr::render(&dom).replace("&#39;", "'")
    }

    #[test]
    fn the_page_asks_the_workers_own_path() {
        let worker = include_str!("../../../blue_eel_manage_worker/src/usage.rs");
        assert!(worker.contains(&format!("USAGE_PATH: &str = \"{USAGE_PATH}\"")));
    }

    #[test]
    fn the_admin_sees_each_number() {
        let html = render(ANSWER);
        for words in [
            "Visits: 90",
            "Visitors: 12 to 70",
            "Adults who signed in: 9",
            ">2026-12-29</th><td>12</td><td>15</td><td>8</td>",
            ">2026-12-30</th><td>3</td><td>4</td><td>–</td>",
            "src/grants.rs:88",
        ] {
            assert!(html.contains(words), "no {words}: {html}");
        }
    }

    #[test]
    fn nothing_counted_yet_says_so() {
        let html = render(
            r#"{"today":null,"last_30_days":{"visits":0,"visitors_at_least":0,"visitors_at_most":0},"days":[],"adults":null,"crashes":[]}"#,
        );
        assert!(html.contains("Visitors: 0"));
        assert!(html.contains("not counted yet"));
        assert!(html.contains("Nobody has been counted yet."));
        assert!(html.contains("None."));
    }
}
