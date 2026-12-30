//! What someone back from signing in sees until Blue Eel knows who they
//! are: the sign-in comes back to `/`, whose signed-out page would look as
//! if signing in did nothing. Before the app has loaded, `first-paint.js`
//! and `app.css` say the same in the prerendered page's place.

use dioxus::prelude::*;

/// The words, also in `public/assets/app.css` (a test below reads them there).
pub const WORDS: &str = "Signing you in…";

#[component]
pub fn SignInFinishing() -> Element {
    rsx! {
        p { class: "signing-in", role: "status", {WORDS} }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_page_before_the_app_says_the_same() {
        let css = include_str!("../../public/assets/app.css");
        assert!(css.contains(&format!("content: \"{WORDS}\"")));
    }
}
