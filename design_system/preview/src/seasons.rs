//! The seasonal touches in the preview (design_system decision 0006): a
//! sheet (`seasons.html`) with every season and special day falling into an
//! app header, in a few themes, light and dark. Reload it to see them fall
//! again.

use design_system_seasons::{Occasion, seasonal_html};

/// What the sheet calls each one, with its dates.
const fn dates(occasion: Occasion) -> &'static str {
    match occasion {
        Occasion::Winter => "Winter: December to February",
        Occasion::Spring => "Spring: March to May",
        Occasion::Summer => "Summer: June to August",
        Occasion::Autumn => "Autumn: September to November",
        Occasion::NewYear => "New Year: December 31 and January 1",
        Occasion::ValentinesDay => "Valentine's Day: February 14",
        Occasion::IndependenceDay => "Independence Day: July 4",
        Occasion::Halloween => "Halloween: October 31",
    }
}

/// Every occasion in one theme and scheme.
fn block(theme: &str, scheme: &str, heading: &str) -> String {
    let cells: String = Occasion::ALL
        .iter()
        .map(|&o| {
            format!(
                "<li><p class=\"runway-why\">{}</p><div class=\"runway-header\">{}<p class=\"runway-title\">App name</p></div></li>",
                dates(o),
                seasonal_html(o)
            )
        })
        .collect();
    format!(
        "<section class=\"panel season-sheet\" data-theme=\"{theme}\" data-scheme=\"{scheme}\" data-a11y=\"off\" aria-label=\"{heading}\">\n<h2>{heading}</h2>\n<ul>{cells}</ul>\n</section>\n"
    )
}

/// The whole `seasons.html` page.
pub fn sheet(head: &str) -> String {
    let blocks = [
        block("jimhillr", "light", "jimhillr, light"),
        block("jimhillr", "dark", "jimhillr, dark"),
        block("earthy", "light", "Earthy, light"),
        block("stadium", "dark", "Stadium, dark"),
    ]
    .concat();
    format!(
        "<!doctype html>\n<html lang=\"en-US\" data-theme=\"jimhillr\">\n<head>\n{head}<title>Seasons · Design system</title>\n</head>\n<body id=\"top\">\n<header>\n<h1>Seasons</h1>\n<p>What an app's header does in each season and on a few special days. The pieces fall for under five seconds, then rest. Reload the page to see them fall again. <a href=\"index.html\">Back to every theme</a>.</p>\n</header>\n<main>\n{blocks}</main>\n</body>\n</html>\n"
    )
}

#[cfg(test)]
mod tests {
    use super::sheet;
    use design_system_seasons::Occasion;

    #[test]
    fn the_sheet_shows_every_occasion_in_every_block() {
        let html = sheet("");
        for occasion in Occasion::ALL {
            let mark = format!("ds-seasonal-{}\"", occasion.as_str());
            assert_eq!(html.matches(&mark).count(), 4, "{occasion:?}");
        }
        assert!(!html.contains("<script"));
        assert!(include_str!("../../dist/base.css").contains(".ds-seasonal {"));
    }
}
