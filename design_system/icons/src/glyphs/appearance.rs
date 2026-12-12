//! How the app looks and speaks: light, dark, contrast and language.

pub const SUN: &str = r#"<circle class="ds-icon-accent" cx="12" cy="12" r="4"/><path d="M12 2.75V4.75M12 19.25V21.25M2.75 12H4.75M19.25 12H21.25M5.5 5.5L6.9 6.9M17.1 17.1L18.5 18.5M5.5 18.5L6.9 17.1M17.1 6.9L18.5 5.5"/>"#;
pub const MOON: &str = r#"<path d="M19.5 14.5A8 8 0 1 1 9.5 4.5A6.25 6.25 0 0 0 19.5 14.5Z"/><circle class="ds-icon-accent-fill" cx="17.5" cy="5.5" r="1.1" fill="currentColor" stroke="none"/>"#;
pub const CONTRAST: &str = r#"<circle cx="12" cy="12" r="8.5"/><path d="M12 3.5A8.5 8.5 0 0 1 12 20.5Z" fill="currentColor"/>"#;
pub const LANGUAGE: &str = r#"<circle cx="12" cy="12" r="8.5"/><path d="M3.5 12H20.5"/><path class="ds-icon-accent" d="M12 3.5C14.3 5.8 15.5 8.7 15.5 12S14.3 18.2 12 20.5C9.7 18.2 8.5 15.3 8.5 12S9.7 5.8 12 3.5Z"/>"#;
/// The jimhillr mark: the sun rising over the hill.
pub const JIMHILLR: &str = r#"<path d="M2.5 19C6.5 15 17.5 15 21.5 19"/><path class="ds-icon-accent" d="M7.5 14.6A4.5 4.5 0 0 1 16.5 14.6"/><path d="M12 5V7M6.3 7.8L7.6 9.2M17.7 7.8L16.4 9.2"/>"#;
