//! The consent banner in the preview (design_system decision 0001, point
//! 5): the markup `design_system_dioxus`'s `ConsentProvider` shows on a
//! first visit, with its choices open, in each panel, so every theme,
//! scheme and mode shows it. Static, so it does nothing when clicked.

/// The banner as an app with measurement and experiments shows it, with
/// **Choose** open.
pub fn sample() -> String {
    let choice = |label: &str, summary: &str, reason: &str| {
        format!(
            "<div class=\"ds-consent-choice\"><label><input type=\"checkbox\"> {label}: {summary}</label><details><summary>What it keeps and sends</summary><ul><li>{reason}</li></ul></details></div>"
        )
    };
    format!(
        "<section class=\"ds-consent\" aria-label=\"Sample consent banner\"><p class=\"ds-consent-lede\"><strong>This app works the same whatever you choose.</strong> If you agree, it will also:</p><ul class=\"ds-consent-purposes\"><li><strong>Measurement</strong>: count how the site is used.</li><li><strong>Experiments</strong>: try one version of a page against another.</li></ul><fieldset class=\"ds-consent-form\"><legend>Allow</legend>{}{}<button type=\"button\" class=\"ds-consent-button\">Save choices</button></fieldset><div class=\"ds-consent-actions\"><button type=\"button\" class=\"ds-consent-button\">Accept</button><button type=\"button\" class=\"ds-consent-button\">Reject</button><button type=\"button\" class=\"ds-consent-button\" aria-expanded=\"true\">Choose</button></div><p class=\"ds-consent-more\"><a href=\"#top\">Privacy</a> says what each one keeps and sends. Change your mind any time under Privacy choices.</p></section>\n",
        choice(
            "Measurement",
            "count how the site is used",
            "A mark that you opened a page this visit, so it is reported once."
        ),
        choice(
            "Experiments",
            "try one version of a page against another",
            "A random id that keeps you on the same version of the page."
        ),
    )
}

#[cfg(test)]
mod tests {
    use super::sample;

    /// The sample uses only classes the base sheet styles, so it shows what
    /// apps get.
    #[test]
    fn every_class_is_in_the_base_sheet() {
        let base = include_str!("../../dist/base.css");
        let html = sample();
        for class in html
            .split("class=\"")
            .skip(1)
            .filter_map(|rest| rest.split('"').next())
        {
            assert!(
                base.contains(&format!(".{class}")),
                "{class} is not in base.css"
            );
        }
    }

    /// Accept, Reject and Choose look the same, and nothing is ticked.
    #[test]
    fn three_equal_buttons_and_nothing_ticked() {
        let html = sample();
        let actions = &html[html.find("ds-consent-actions").unwrap_or(0)..];
        assert_eq!(actions.matches("class=\"ds-consent-button\"").count(), 3);
        assert!(!html.contains("checked"));
    }
}
