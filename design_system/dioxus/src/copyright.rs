//! The copyright line, such as "© 2026 Jim Hill", in the standard footer and
//! anywhere else an app wants it (the COPY rules in
//! `standards/docs/copyright.md`).
//!
//! The year is read as the line is drawn, from the person's own device, so
//! it is right in the new year without a release.

use design_system_copyright::{COPYRIGHT_CLASS, notice};
use dioxus::prelude::*;

/// The copyright line with today's year. [`SiteFooter`](crate::SiteFooter)
/// already has it; an app without that footer puts this in its own.
#[component]
pub fn Copyright() -> Element {
    rsx! {
        span { class: COPYRIGHT_CLASS, {notice(this_year())} }
    }
}

/// The year on the person's device, in their own time zone.
#[cfg(target_arch = "wasm32")]
fn this_year() -> i64 {
    i64::from(js_sys::Date::new_0().get_full_year())
}

/// The year on this computer, for desktop, mobile and a page built ahead.
#[cfg(not(target_arch = "wasm32"))]
fn this_year() -> i64 {
    design_system_copyright::this_year()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{FooterLink, SiteFooter};

    #[component]
    fn App() -> Element {
        rsx! {
            SiteFooter { app: "Otter", links: vec![FooterLink::about()] }
        }
    }

    #[test]
    fn the_standard_footer_ends_with_this_years_copyright() {
        let mut dom = VirtualDom::new(App);
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        let line = notice(design_system_copyright::this_year());
        assert!(
            html.contains(&format!(">{line}</span></p></footer>")),
            "{html}"
        );
        assert!(html.contains("Otter by jimhillr"), "{html}");
    }
}
