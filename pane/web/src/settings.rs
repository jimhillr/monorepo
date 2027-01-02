//! Settings made by hand that are due another look: one line on Today and
//! the whole list on the Human issues page (standards decision 0045, point
//! 7). The snapshot gives each its day, and the browser's clock says which
//! have come.

use dioxus::prelude::*;
use pane_model::settings::{self, Setting};

use crate::address::Link;
use crate::route::Route;

/// "1 setting made by hand to check", "12 settings made by hand to check".
fn count_label(due: usize) -> String {
    let settings = if due == 1 { "setting" } else { "settings" };
    format!("{due} {settings} made by hand to check")
}

/// How many are due, for Today's count of what waits: all of them together
/// are one thing to do.
pub fn waiting(all: &[Setting]) -> usize {
    usize::from(!settings::due(all, &crate::today()).is_empty())
}

/// Today's one line for all of them, so a long list never buries the human
/// tasks; nothing when none are due.
#[component]
pub fn DueLine(all: Vec<Setting>) -> Element {
    let due = settings::due(&all, &crate::today()).len();
    if due == 0 {
        return rsx! {};
    }
    rsx! {
        li { "data-testid": "settings-due",
            Link { class: "row-title", to: Route::HumanIssues {}, {count_label(due)} }
            div { class: "meta",
                span { "Repo-wide" }
                span { "A minute each, a few at a time" }
            }
        }
    }
}

/// Every setting that is due, as rows that open, with how to answer.
#[component]
pub fn DueList(all: Vec<Setting>) -> Element {
    let due = settings::due(&all, &crate::today());
    if due.is_empty() {
        return rsx! {};
    }
    rsx! {
        section { class: "group", "data-testid": "settings-checks",
            h3 {
                "Settings to check "
                span { class: "muted count", "{due.len()}" }
            }
            p { class: "muted",
                "Made by hand in a vendor's dashboard, where no agent can look. Open one, compare the page with what it must be, then reply in the project chat with its name and \"ok\", or what is wrong. Never paste a secret."
            }
            ul { class: "rows",
                for s in due {
                    DueRow { key: "{s.id}", setting: s.clone() }
                }
            }
        }
    }
}

#[component]
fn DueRow(setting: Setting) -> Element {
    let last = setting.last_label();
    let badge = if setting.is_wrong() {
        "badge health-red"
    } else {
        "badge"
    };
    rsx! {
        li {
            details { class: "human-issue",
                summary {
                    span { class: "row-title", "{setting.id}" }
                    " "
                    span { class: badge, "{last}" }
                }
                p { class: "row-text", "Must be: {setting.expect}" }
                div { class: "meta",
                    span { "{setting.vendor}: {setting.place}" }
                    span { "Every {setting.every_days} days" }
                }
                p { class: "muted why", "Why it matters: {setting.why}" }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_setting_reads_as_one() {
        assert_eq!(count_label(1), "1 setting made by hand to check");
        assert_eq!(count_label(12), "12 settings made by hand to check");
    }
}
