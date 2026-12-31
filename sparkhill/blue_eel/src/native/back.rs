//! Android's Back button. A browser goes back by itself; the app's window
//! has no pages of its own to go back through, so `android/MainActivity.kt`
//! hands the button to the page (`run.js`) and it does here what a
//! browser's does. No other tablet or computer has the button.

use super::grown_up_check::Check;
use super::links::Window;
use dioxus::prelude::*;

/// Waits for the button, for good.
const LISTEN: &str = "window.blueEelOnBack(() => dioxus.send(null)); await new Promise(() => {});";

/// Shows the tablet's home screen, as Back does on a browser's first page.
const LEAVE: &str = "window.BlueEelAndroid?.leave();";

/// Goes back each time the button is pressed. Called once, inside the
/// router.
pub fn use_back() {
    // None where a page is drawn with no window: a prerender, a test.
    let window = try_use_context::<Window>();
    let check = try_use_context::<Check>();
    let navigator = use_navigator();
    use_future(move || {
        let window = window.clone();
        async move {
            let Some(window) = window else { return };
            let mut presses = window.0.eval(LISTEN.to_owned());
            while presses.recv::<()>().await.is_ok() {
                if check.is_some_and(Check::gives_up) {
                    // It only closed the question, as Escape does.
                } else if navigator.can_go_back() {
                    navigator.go_back();
                } else {
                    window.0.eval(LEAVE.to_owned());
                }
            }
        }
    });
}
