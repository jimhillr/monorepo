//! Things a person does: add, remove, search, edit and the like.

pub const CHECK: &str = r#"<path d="M4.5 12.5L9.5 17.5L19.5 7"/>"#;
pub const PLUS: &str = r#"<path d="M12 5V19M5 12H19"/>"#;
pub const MINUS: &str = r#"<path d="M5 12H19"/>"#;
pub const SEARCH: &str =
    r#"<circle cx="10.5" cy="10.5" r="6"/><path class="ds-icon-accent" d="M15 15L20 20"/>"#;
pub const SETTINGS: &str = r#"<path d="M4 7H12.5M17.5 7H20M4 17H6.5M11.5 17H20"/><circle class="ds-icon-accent" cx="15" cy="7" r="2.5"/><circle class="ds-icon-accent" cx="9" cy="17" r="2.5"/>"#;
pub const EDIT: &str =
    r#"<path d="M15 5L19 9L9 19L4 20L5 15Z"/><path class="ds-icon-accent" d="M13 7L17 11"/>"#;
pub const TRASH: &str = r#"<path d="M4.5 7H19.5M9.5 7V5A1 1 0 0 1 10.5 4H13.5A1 1 0 0 1 14.5 5V7"/><path d="M6.5 7L7.4 18.2A2 2 0 0 0 9.4 20H14.6A2 2 0 0 0 16.6 18.2L17.5 7"/><path d="M10 11V16M14 11V16"/>"#;
pub const REFRESH: &str = r#"<path d="M19.5 12A7.5 7.5 0 1 1 12 4.5"/><path class="ds-icon-accent" d="M9.5 2L12 4.5L9.5 7"/>"#;
pub const DOWNLOAD: &str =
    r#"<path class="ds-icon-accent" d="M12 4V15M7 10.5L12 15.5L17 10.5"/><path d="M5 20H19"/>"#;
pub const SIGN_IN: &str = r#"<path d="M14 4H17.5A2.5 2.5 0 0 1 20 6.5V17.5A2.5 2.5 0 0 1 17.5 20H14"/><path class="ds-icon-accent" d="M4 12H14.5M10.5 8L14.5 12L10.5 16"/>"#;
pub const SIGN_OUT: &str = r#"<path d="M10 4H6.5A2.5 2.5 0 0 0 4 6.5V17.5A2.5 2.5 0 0 0 6.5 20H10"/><path class="ds-icon-accent" d="M9 12H20M16 8L20 12L16 16"/>"#;
/// A favorite not chosen yet. No accent detail: chosen, it often sits on the
/// accent color itself.
pub const STAR: &str = r#"<path d="M12 3.5L14.4 9.2L20.55 9.7L15.9 13.75L17.3 19.8L12 16.6L6.7 19.8L8.1 13.75L3.45 9.7L9.6 9.2Z"/>"#;
/// The same star chosen: filled in the text color.
pub const STAR_FILLED: &str = r#"<path d="M12 3.5L14.4 9.2L20.55 9.7L15.9 13.75L17.3 19.8L12 16.6L6.7 19.8L8.1 13.75L3.45 9.7L9.6 9.2Z" fill="currentColor"/>"#;
