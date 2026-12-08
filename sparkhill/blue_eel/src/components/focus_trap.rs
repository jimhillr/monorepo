//! Keeps Tab inside an open drawer (the practice menu, the settings panel),
//! as a modal dialog does, so focus never slips to the page behind it where
//! Escape would no longer close the drawer.

use dioxus::document::eval;
use dioxus::prelude::*;

/// What can take focus with Tab.
const FOCUSABLE: &str = "a[href], button:not([disabled]), input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex=\"-1\"])";

/// JavaScript that moves focus to the next (or, `backwards`, the previous)
/// focusable element inside the element whose `data-trap` is `trap`,
/// wrapping round at either end.
pub fn tab_js(trap: &str, backwards: bool) -> String {
    let trap = serde_json::to_string(&format!("[data-trap=\"{trap}\"]")).unwrap_or_default();
    let focusable = serde_json::to_string(FOCUSABLE).unwrap_or_default();
    format!(
        "(function() {{ const c = document.querySelector({trap}); if (!c) return; \
         const f = Array.from(c.querySelectorAll({focusable})); if (!f.length) return; \
         let i = f.indexOf(document.activeElement); \
         i = {backwards} ? (i <= 0 ? f.length - 1 : i - 1) : (i < 0 || i === f.length - 1 ? 0 : i + 1); \
         f[i].focus(); }})();"
    )
}

/// Handles a key in the drawer `trap`: Escape calls `close`, and Tab and
/// Shift+Tab move focus round inside it.
pub fn on_key(e: &KeyboardEvent, trap: &str, close: impl FnOnce()) {
    match e.key() {
        Key::Escape => close(),
        Key::Tab => {
            e.prevent_default();
            eval(&tab_js(trap, e.modifiers().shift()));
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tab_wraps_round_inside_the_drawer() {
        let forward = tab_js("menu", false);
        assert!(forward.contains("document.querySelector(\"[data-trap=\\\"menu\\\"]\")"));
        assert!(forward.contains("false ? (i <= 0"));
        assert!(tab_js("settings", true).contains("true ? (i <= 0 ? f.length - 1"));
    }
}
