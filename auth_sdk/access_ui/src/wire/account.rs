//! The words of **Delete my account** and **Keep my account** (decision
//! 0008), in plain words so they are tested without a browser. What goes
//! over the wire is [`auth_sdk_account::wire`].

pub use auth_sdk_account::wire::{AccountState, Action, Ask, PATH, Refused, UNDO_DAYS};

use super::day;

/// The one button.
pub const DELETE: &str = "Delete my account";

/// The button that undoes it.
pub const KEEP: &str = "Keep my account";

/// The button that doesn't wait.
pub const ERASE_NOW: &str = "Erase now instead";

/// What deleting does, on the confirm screen. One account signs in to
/// every app, so it goes from every app.
#[must_use]
pub fn what_goes(app: &str) -> String {
    format!(
        "Your account and everything you made with it go from {app} and from every other app \
         you sign in to with it."
    )
}

/// When, on the confirm screen.
#[must_use]
pub fn when() -> String {
    format!(
        "It is all hidden at once. For {UNDO_DAYS} days you can sign in and keep your account; \
         after that everything is erased for good."
    )
}

/// What erasing now changes.
pub const NO_UNDO: &str = "Or erase everything now. You can't undo that.";

/// After a delete, and when a deleted account signs in.
#[must_use]
pub fn deleted_text(erase_at_ms: u64) -> String {
    format!(
        "Your account is deleted. Everything is erased for good on {}. Until then you can sign \
         in and keep it.",
        day(erase_at_ms / 1000)
    )
}

/// Once there is no way back.
pub const ERASING: &str = "Your account is being erased for good. This takes a few hours, and \
                           you can't sign in any more.";

/// Why the last sign-in isn't enough.
pub const STALE: &str = "To be sure it's you, sign in again first. Then press the button again.";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auth_009_the_words_say_what_goes_and_when() {
        assert!(what_goes("Cookbook").contains("Cookbook and from every other app"));
        assert!(when().contains("For 90 days"));
        let text = deleted_text(1_797_033_600_000);
        assert!(text.contains("on Dec 12, 2026"), "{text}");
    }
}
