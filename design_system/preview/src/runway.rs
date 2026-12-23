//! The runway bar in the preview (design_system decision 0004): a strip of
//! each colour in every panel, and a sheet (`runway.html`) with every state
//! open under an app header, in light, dark and accessible mode. Static:
//! the strips are the no-JavaScript `<details>`, so they open and close.

use design_system_health::{BarLinks, Cause, Showing, bar_html};

/// The sheet's app: a sponsor link, so both links show.
const LINKS: BarLinks<'static> = BarLinks {
    app: "Bear Down",
    money: "#top",
    sponsor: Some("#top"),
};

/// The states the sheet shows, each with why the bar is in it.
const STATES: [(Showing, &str); 8] = [
    (
        Showing::Critical(Some(Cause::Money)),
        "Red for money: every app today",
    ),
    (
        Showing::Critical(Some(Cause::Capacity)),
        "Red for capacity: a free limit is nearly used up",
    ),
    (Showing::Paused, "Red: the daily limit is hit"),
    (
        Showing::Watch(Some(Cause::Capacity)),
        "Yellow for capacity: extras slow down",
    ),
    (
        Showing::Watch(Some(Cause::Money)),
        "Yellow for money: under three months left",
    ),
    (Showing::Watch(None), "Yellow, set by hand"),
    (
        Showing::Good { sponsored: true },
        "Green: sponsors cover the costs",
    ),
    (Showing::Unknown, "Neutral: no data"),
];

/// One closed strip per colour under a small header, for a panel.
pub fn row() -> String {
    let strips: String = [
        Showing::Good { sponsored: true },
        Showing::Watch(None),
        Showing::Critical(None),
        Showing::Unknown,
    ]
    .iter()
    .map(|&s| format!("<div class=\"runway-strip\">{}</div>", bar_html(&LINKS, s)))
    .collect();
    format!("<div class=\"runway-row\">{strips}</div>\n")
}

/// One state: the header of an app with the bar open.
fn cell(state: Showing, why: &str) -> String {
    let bar = bar_html(&LINKS, state).replacen("<details ", "<details open ", 1);
    format!(
        "<li><p class=\"runway-why\">{why}</p><div class=\"runway-app\"><div class=\"runway-header\">{bar}<p class=\"runway-title\">Bear Down</p></div></div></li>"
    )
}

/// Every state in one combination.
fn block(scheme: &str, a11y: &str, heading: &str) -> String {
    let cells: String = STATES.iter().map(|&(s, why)| cell(s, why)).collect();
    format!(
        "<section class=\"panel runway-sheet\" data-theme=\"jimhillr\" data-scheme=\"{scheme}\" data-a11y=\"{a11y}\" aria-label=\"{heading}\">\n<h2>{heading}</h2>\n<ul>{cells}</ul>\n</section>\n"
    )
}

/// The whole `runway.html` page.
pub fn sheet(head: &str) -> String {
    let blocks = [
        block("light", "off", "Light"),
        block("dark", "off", "Dark"),
        block("light", "on", "Accessible light"),
        block("dark", "on", "Accessible dark"),
    ]
    .concat();
    format!(
        "<!doctype html>\n<html lang=\"en-US\" data-theme=\"jimhillr\">\n<head>\n{head}<title>Runway bar · Design system</title>\n</head>\n<body id=\"top\">\n<header>\n<h1>Runway bar</h1>\n<p>The strip across the top of every app's header, open in each state. Press a strip to close or open it. <a href=\"index.html\">Back to every theme</a>.</p>\n</header>\n<main>\n{blocks}</main>\n</body>\n</html>\n"
    )
}

#[cfg(test)]
mod tests {
    use super::{STATES, row, sheet};
    use design_system_health::Showing;

    #[test]
    fn the_sheet_shows_every_state_in_every_mode() {
        let html = sheet("");
        for state in Showing::ALL {
            // Green without sponsors differs only in one clause.
            if state != (Showing::Good { sponsored: false }) {
                assert!(STATES.iter().any(|(s, _)| *s == state), "{state:?}");
            }
        }
        assert_eq!(html.matches("<details open ").count(), STATES.len() * 4);
        assert!(!html.contains("<script"));
        assert_eq!(row().matches("class=\"ds-runway\"").count(), 4);
    }

    /// Only classes the base sheet styles, so it shows what apps get.
    #[test]
    fn every_bar_class_is_in_the_base_sheet() {
        let base = include_str!("../../dist/base.css");
        for class in sheet("")
            .split("class=\"")
            .filter_map(|rest| rest.split('"').next())
            .filter(|c| c.starts_with("ds-"))
        {
            assert!(base.contains(&format!(".{class}")), "{class}");
        }
    }
}
