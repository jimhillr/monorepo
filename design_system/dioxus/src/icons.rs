//! The jimhillr icon set as a Dioxus component
//! ([rules](../../docs/icons.md)).
//!
//! ```ignore
//! use design_system_dioxus::{Icon, IconName};
//!
//! rsx! {
//!     // Beside words that say what it means: decorative.
//!     button { Icon { name: IconName::Edit } "Edit" }
//!     // The only content of a button: give it a name.
//!     button { Icon { name: IconName::Close, label: "Close the menu" } }
//! }
//! ```

use dioxus::prelude::*;

pub use design_system_icons::IconName;

/// One icon, drawn inline so it takes the color and size of the text
/// around it (`--ds-icon-size` and `--ds-icon-stroke` restyle it). Without
/// a `label` it is hidden from assistive technology; with one it is an image
/// with that accessible name. Name it by what it does there ("Close the
/// menu"), not by what it shows ("cross").
#[component]
pub fn Icon(name: IconName, #[props(default, into)] label: Option<String>) -> Element {
    let a = A11y::for_label(label.as_deref());
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            class: "ds-icon ds-icon-{name.name()}",
            view_box: "0 0 24 24",
            width: "24",
            height: "24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: design_system_icons::STROKE,
            stroke_linecap: "round",
            stroke_linejoin: "round",
            role: a.role,
            "aria-label": a.label,
            "aria-hidden": a.hidden,
            "focusable": a.focusable,
            dangerous_inner_html: name.body(),
        }
    }
}

/// The accessibility attributes for an icon with or without a label.
#[derive(Debug, PartialEq, Eq)]
struct A11y {
    role: Option<&'static str>,
    label: Option<String>,
    hidden: Option<&'static str>,
    focusable: Option<&'static str>,
}

impl A11y {
    fn for_label(label: Option<&str>) -> Self {
        match label.map(str::trim).filter(|l| !l.is_empty()) {
            Some(l) => A11y {
                role: Some("img"),
                label: Some(l.to_string()),
                hidden: None,
                focusable: None,
            },
            None => A11y {
                role: None,
                label: None,
                hidden: Some("true"),
                focusable: Some("false"),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn without_a_label_it_is_hidden() {
        for label in [None, Some(""), Some("  ")] {
            let a = A11y::for_label(label);
            assert_eq!(a.hidden, Some("true"));
            assert_eq!(a.role, None);
            assert_eq!(a.label, None);
        }
    }

    #[test]
    fn with_a_label_it_is_a_named_image() {
        let a = A11y::for_label(Some("Close the menu"));
        assert_eq!(a.role, Some("img"));
        assert_eq!(a.label.as_deref(), Some("Close the menu"));
        assert_eq!(a.hidden, None);
    }
}

#[cfg(test)]
mod render_tests {
    use super::*;

    fn html(app: fn() -> Element) -> String {
        let mut dom = VirtualDom::new(app);
        dom.rebuild_in_place();
        dioxus_ssr::render(&dom)
    }

    #[test]
    fn it_renders_the_same_svg_as_the_icons_crate() {
        let s = html(|| rsx! { Icon { name: IconName::Menu } });
        assert!(s.starts_with("<svg"), "{s}");
        assert!(s.contains(r#"class="ds-icon ds-icon-menu""#), "{s}");
        assert!(s.contains(r#"aria-hidden="true""#), "{s}");
        assert!(!s.contains("role="), "{s}");
        assert!(s.contains(IconName::Menu.body()), "{s}");
    }

    #[test]
    fn a_label_names_it() {
        let s = html(|| rsx! { Icon { name: IconName::Close, label: "Close the menu" } });
        assert!(s.contains(r#"role="img""#), "{s}");
        assert!(s.contains(r#"aria-label="Close the menu""#), "{s}");
        assert!(!s.contains("aria-hidden"), "{s}");
    }
}
