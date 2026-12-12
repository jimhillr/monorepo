//! The icon set in the preview: a row of every icon in each panel, and a
//! sheet (`icons.html`) with each icon named, large, in the jimhillr theme
//! light and dark.

use design_system_icons::{IconName, svg};

/// Every icon in one row, for a panel: shows each theme and mode's strokes.
pub fn row() -> String {
    let icons: String = IconName::ALL.iter().map(|&i| svg(i, None)).collect();
    format!("<p class=\"icons\" role=\"img\" aria-label=\"Every icon in the set\">{icons}</p>\n")
}

/// One block of the sheet: every icon with its name, in one combination.
fn block(scheme: &str, a11y: &str, heading: &str) -> String {
    let cells: String = IconName::ALL
        .iter()
        .map(|&i| {
            format!(
                "<li>{}<code>{}</code></li>",
                svg(i, Some(i.label())),
                i.name()
            )
        })
        .collect();
    format!(
        "<section class=\"panel icon-sheet\" data-theme=\"jimhillr\" data-scheme=\"{scheme}\" data-a11y=\"{a11y}\" aria-label=\"{heading}\">\n<h2>{heading}</h2>\n<ul>{cells}</ul>\n</section>\n"
    )
}

/// The whole `icons.html` page.
pub fn sheet(head: &str) -> String {
    let blocks = [
        block("light", "off", "jimhillr · light"),
        block("dark", "off", "jimhillr · dark"),
        block("light", "on", "jimhillr · light, accessible"),
    ]
    .concat();
    format!(
        "<!doctype html>\n<html lang=\"en-US\" data-theme=\"jimhillr\">\n<head>\n{head}<title>Icons · Design system</title>\n</head>\n<body id=\"top\">\n<header>\n<h1>Icons</h1>\n<p>The jimhillr icon set: {} original icons on one 24-unit grid, a 1.75-unit stroke in the text color, round ends, and one detail in the theme's accent. <a href=\"index.html\">Back to every theme</a>.</p>\n</header>\n<main>\n{blocks}</main>\n</body>\n</html>\n",
        IconName::ALL.len()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sheet_names_every_icon() {
        let s = sheet("");
        for &i in IconName::ALL {
            assert!(
                s.contains(&format!("<code>{}</code>", i.name())),
                "{}",
                i.name()
            );
        }
        assert_eq!(row().matches("<svg").count(), IconName::ALL.len());
    }
}
