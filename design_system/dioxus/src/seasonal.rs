//! The seasonal touch every app may put first inside its header
//! (`design_system` decision 0006): a few snowflakes, petals, suns or
//! leaves that fall as the app opens and come to rest on its lower edge.
//!
//! ```ignore
//! header { class: "ds-masthead",
//!     SeasonalTouch { on: SEASONAL || account.seasonal_touches }
//!     // the app's own header
//! }
//! ```
//!
//! It reads only the date on the person's own device, and asks for, stores
//! and sends nothing.

use design_system_seasons::{Occasion, PIECES, SEASONAL_CLASS};
use dioxus::prelude::*;

/// Today's seasonal touch, or nothing while the app's flag is off (`on`).
///
/// The date is read once the app runs, never while a page is built ahead,
/// so a prerendered page can't show the season it was built in. `occasion`
/// shows a chosen one instead, for tests and previews.
#[component]
pub fn SeasonalTouch(on: bool, occasion: Option<Occasion>) -> Element {
    let mut today = use_signal(|| None::<Occasion>);
    use_effect(move || today.set(now()));
    let Some(occasion) = occasion.or(today()).filter(|_| on) else {
        return rsx! {};
    };
    let shape = occasion.shape();
    rsx! {
        div {
            class: "{SEASONAL_CLASS} {SEASONAL_CLASS}-{occasion.as_str()}",
            aria_hidden: "true",
            for _ in 0..PIECES {
                span {
                    svg { view_box: "0 0 12 12", fill: shape.fill, stroke: shape.stroke,
                        path { d: shape.path }
                    }
                }
            }
        }
    }
}

/// The occasion on the device's own date.
#[cfg(target_arch = "wasm32")]
fn now() -> Option<Occasion> {
    let date = js_sys::Date::new_0();
    Some(Occasion::on(date.get_month() + 1, date.get_date()))
}

/// Nothing outside the browser: no app there asks for it yet.
#[cfg(not(target_arch = "wasm32"))]
fn now() -> Option<Occasion> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use design_system_pretend_device::Screen;

    fn touch(on: bool, occasion: Option<Occasion>) -> Screen {
        Screen::new(SeasonalTouch, SeasonalTouchProps { on, occasion }, &[])
    }

    #[test]
    fn it_draws_what_a_plain_page_gets() {
        for occasion in Occasion::ALL {
            let html = touch(true, Some(occasion)).html();
            let plain = design_system_seasons::seasonal_html(occasion);
            let tags = |s: &str| s.matches("<path").count();
            assert_eq!(tags(&html), tags(&plain));
            for part in [
                format!("class=\"ds-seasonal ds-seasonal-{}\"", occasion.as_str()),
                format!("d=\"{}\"", occasion.shape().path),
                "aria-hidden=\"true\"".to_owned(),
            ] {
                assert!(html.contains(&part) && plain.contains(&part), "{part}");
            }
        }
    }

    #[test]
    fn it_draws_nothing_while_off_and_runs_no_script() {
        let screen = touch(false, Some(Occasion::Winter));
        assert!(!screen.html().contains("ds-seasonal"));
        assert!(touch(true, Some(Occasion::Winter)).scripts().is_empty());
    }

    #[test]
    fn a_page_built_ahead_shows_no_season() {
        assert!(!touch(true, None).html().contains("ds-seasonal"));
    }
}
