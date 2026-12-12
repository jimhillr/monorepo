//! What state something is in: information, warnings, success and waiting.

pub const INFO: &str = r#"<circle cx="12" cy="12" r="8.5"/><path d="M12 11V16.5"/><circle class="ds-icon-accent-fill" cx="12" cy="7.75" r="1.15" fill="currentColor" stroke="none"/>"#;
pub const HELP: &str = r#"<circle cx="12" cy="12" r="8.5"/><path d="M9.5 9.75A2.5 2.5 0 0 1 14.5 10C14.5 11.75 12 12.25 12 14"/><circle class="ds-icon-accent-fill" cx="12" cy="17" r="1.15" fill="currentColor" stroke="none"/>"#;
pub const WARNING: &str = r#"<path d="M10.3 4.6A2 2 0 0 1 13.7 4.6L20.9 17A2 2 0 0 1 19.2 20H4.8A2 2 0 0 1 3.1 17Z"/><path d="M12 9.5V13.5"/><circle class="ds-icon-accent-fill" cx="12" cy="16.6" r="1.15" fill="currentColor" stroke="none"/>"#;
pub const SUCCESS: &str = r#"<circle cx="12" cy="12" r="8.5"/><path class="ds-icon-accent" d="M8 12.25L10.75 15L16 9.5"/>"#;
pub const ERROR: &str =
    r#"<circle cx="12" cy="12" r="8.5"/><path class="ds-icon-accent" d="M9 9L15 15M15 9L9 15"/>"#;
pub const SPINNER: &str = r#"<circle cx="12" cy="12" r="8.5" opacity="0.25"/><path class="ds-icon-accent ds-icon-spin" d="M12 3.5A8.5 8.5 0 0 1 20.5 12"/>"#;
pub const LOCK: &str = r#"<rect x="5" y="10.5" width="14" height="9.5" rx="2.5"/><path d="M8.5 10.5V8A3.5 3.5 0 0 1 15.5 8V10.5"/><circle class="ds-icon-accent-fill" cx="12" cy="15.25" r="1.3" fill="currentColor" stroke="none"/>"#;
pub const EYE: &str = r#"<path d="M2.5 12C4.5 8 8 5.5 12 5.5S19.5 8 21.5 12C19.5 16 16 18.5 12 18.5S4.5 16 2.5 12Z"/><circle class="ds-icon-accent" cx="12" cy="12" r="3"/>"#;
