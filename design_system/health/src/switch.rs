//! Who sees the runway bar (`design_system` decision 0004, amendment of
//! 2026-12-23): a flag for every app together and one in each app, both
//! compiled in, and a preview for chosen people.

/// The flag for every app together. It stays off until sponsorship is live:
/// a test here fails when it is on while `sponsor/docs/project.toml` isn't
/// in the `live` phase, which only Jim moves it to.
pub const BAR_ON: bool = false;

/// Whether to show the bar: to everyone when [`BAR_ON`] and the app's own
/// flag are both on, and to someone the app's admin turned it on for
/// (`preview`) at any time. An app that never shows it keeps `app_on`
/// false.
#[must_use]
pub const fn bar_shows(app_on: bool, preview: bool) -> bool {
    preview || (BAR_ON && app_on)
}

#[cfg(test)]
mod tests {
    use super::{BAR_ON, bar_shows};

    #[test]
    fn the_bar_waits_for_sponsorship_to_be_live() {
        let sponsor = include_str!("../../../sponsor/docs/project.toml");
        let live = ["live", "promoted"]
            .iter()
            .any(|phase| sponsor.contains(&format!("\nphase = \"{phase}\"")));
        assert!(
            !BAR_ON || live,
            "BAR_ON needs the sponsor project's phase to be live"
        );
    }

    #[test]
    fn everyone_needs_both_flags_and_a_preview_needs_neither() {
        assert_eq!(bar_shows(true, false), BAR_ON);
        assert!(!bar_shows(false, false));
        assert!(bar_shows(false, true));
    }
}
