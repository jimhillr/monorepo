//! How Blue Eel is doing, across the top of every page: the runway bar
//! every jimhillr app shows (`design_system` decision 0004), a 4-pixel strip
//! that is green, yellow, red, or gray when nobody knows. Pressing it says
//! what the color means, that Blue Eel is free and stays free, and links
//! **Where the money goes** (`pages/money.rs`).
//!
//! Blue Eel stays analytics-free (SPRK-006): the bar asks only for
//! `/health.json` on Blue Eel's own origin, the same file for everyone, with
//! no cookies, and stores nothing (`e2e/runway.spec.ts`). Until each build
//! ships that file (`deploy/issues/runway-bar-phase-4-ship-health-json.md`)
//! the strip is gray.
//!
//! Its look is the design system's `css/health.css`. The classic look links
//! none of the design system's sheets (`look.rs`), so that one file is
//! copied to `public/assets/runway.css`, and `app.css` sets the tokens it
//! uses to the light values of Blue Eel's theme.

//!
//! **The bar is off** ([`RUNWAY_BAR`]; Jim, 2026-12-23): no strip, no
//! `/health.json` request and the header at its plain height, except for
//! someone the admin turned the `runway_bar` flag on for (the Flags page),
//! who previews it while signed in ([`shows`]).

use crate::Route;
use crate::account::Account;
use crate::components::learner_session::SessionState;
use design_system_dioxus::{RunwayBar, Support, bar_shows};
use dioxus::prelude::*;

/// Blue Eel's flag for the runway bar, off for everyone. It can't go on
/// before sponsorship is live, and Blue Eel may never show it (Jim,
/// 2026-12-23: "we want it there just in case we want to enable it"). It is
/// compiled in, so the prerendered pages and the app agree and the bar never
/// flashes.
pub const RUNWAY_BAR: bool = false;

/// Whether the bar shows to `account` (`None` when signed out).
#[must_use]
pub fn shows(account: Option<&Account>) -> bool {
    bar_shows(RUNWAY_BAR, previews(account))
}

/// Whether the admin turned the `runway_bar` flag on for `account`.
fn previews(account: Option<&Account>) -> bool {
    account.is_some_and(|a| a.runway_bar)
}

/// The bar. The money page opens in the app: loading it afresh would sign
/// an adult out, since a sign-in lives in memory only (decision 0006).
#[component]
pub fn HealthBar() -> Element {
    let nav = navigator();
    let session = use_context::<SessionState>();
    rsx! {
        RunwayBar {
            app_on: RUNWAY_BAR,
            preview: previews((session.account)().as_ref()),
            support: Support::new("Blue Eel"),
            on_money: move |()| {
                nav.push(Route::Money {});
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::account::Role;
    use crate::account::tests::holding;
    use crate::test_device::app_at;

    const COPY: &str = include_str!("../public/assets/runway.css");
    const APP_CSS: &str = include_str!("../public/assets/app.css");

    #[test]
    fn nobody_signed_out_sees_the_strip() {
        for page in ["/", "/letter", "/money"] {
            let html = app_at(page, &[]).html();
            assert!(!html.contains("runway"), "{page} shows the bar: {html}");
        }
    }

    #[test]
    fn only_someone_it_was_turned_on_for_previews_it() {
        let mut account = holding(&[Role::Admin]);
        assert!(!shows(Some(&account)) && !shows(None));
        account.runway_bar = true;
        assert!(shows(Some(&account)));
    }

    #[test]
    fn the_sheet_is_the_design_systems() {
        assert_eq!(
            COPY,
            include_str!("../../../design_system/css/health.css"),
            "copy design_system/css/health.css to public/assets/runway.css"
        );
    }

    /// The light value `design/theme.css` gives `token`.
    fn theme(token: &str) -> &'static str {
        let light = include_str!("../design/theme.css")
            .split_once("[data-theme=\"blueeel\"] {")
            .and_then(|(_, rest)| rest.split_once('}'))
            .map_or("", |(block, _)| block);
        declared(light, token).unwrap_or_else(|| panic!("theme.css has no {token}"))
    }

    /// The value `css` declares for `token`.
    fn declared(css: &'static str, token: &str) -> Option<&'static str> {
        css.lines()
            .filter_map(|line| line.trim().strip_prefix(token)?.strip_prefix(": "))
            .find_map(|value| value.split(';').next())
    }

    #[test]
    fn the_classic_look_sets_every_token_the_strip_uses() {
        let classic = APP_CSS
            .split_once(":root:not([data-blueeel-look]) .ds-runway {")
            .and_then(|(_, rest)| rest.split_once('}'))
            .map_or("", |(block, _)| block);
        let mut used = 0;
        for part in COPY.split("var(").skip(1) {
            let token = part.split([')', ',']).next().unwrap_or_default();
            // Set by the sheet itself, and by app.css for both looks.
            if ["--ds-runway-color", "--ds-target-min"].contains(&token) {
                continue;
            }
            used += 1;
            assert_eq!(declared(classic, token), Some(theme(token)), "{token}");
        }
        assert!(used > 10, "found only {used} tokens in runway.css");
    }
}
