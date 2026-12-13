//! The jimhillr icon set (`design_system/docs/icons.md`) in Blue Eel, in
//! place of the Unicode symbols ☰, ⋮ and ✓ that drew differently on every
//! device. Blue Eel doesn't use `design_system_dioxus` yet (design system
//! phase 5), so it takes the dependency-free `design_system_icons` crate's
//! markup. Each icon here sits beside a name the control already carries
//! (`aria-label`), so it is decorative and hidden from screen readers.

use design_system_icons::{IconName, svg};
use dioxus::prelude::*;

/// One icon, sized with the text around it (`.ds-icon` in `index.html`)
/// and drawn in its color.
#[component]
pub fn Icon(name: IconName) -> Element {
    rsx! {
        span { class: "eel-icon", dangerous_inner_html: svg(name, None) }
    }
}
