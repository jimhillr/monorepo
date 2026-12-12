//! Moving around: menus, arrows and chevrons.

pub const MENU: &str = r#"<path d="M4 7H20M4 12H20M4 17H13"/>"#;
pub const MORE: &str = r#"<circle cx="12" cy="5.5" r="1.4" fill="currentColor" stroke="none"/><circle cx="12" cy="12" r="1.4" fill="currentColor" stroke="none"/><circle cx="12" cy="18.5" r="1.4" fill="currentColor" stroke="none"/>"#;
pub const CLOSE: &str = r#"<path d="M6.5 6.5L17.5 17.5M17.5 6.5L6.5 17.5"/>"#;
pub const ARROW_LEFT: &str = r#"<path d="M19.5 12H5M10.5 6L4.5 12L10.5 18"/>"#;
pub const ARROW_RIGHT: &str = r#"<path d="M4.5 12H19M13.5 6L19.5 12L13.5 18"/>"#;
pub const CHEVRON_LEFT: &str = r#"<path d="M14.5 5.5L8 12L14.5 18.5"/>"#;
pub const CHEVRON_RIGHT: &str = r#"<path d="M9.5 5.5L16 12L9.5 18.5"/>"#;
pub const CHEVRON_UP: &str = r#"<path d="M5.5 14.5L12 8L18.5 14.5"/>"#;
pub const CHEVRON_DOWN: &str = r#"<path d="M5.5 9.5L12 16L18.5 9.5"/>"#;
pub const HOME: &str = r#"<path d="M3.5 11L12 4.5L20.5 11"/><path d="M6 9.5V18A2 2 0 0 0 8 20H16A2 2 0 0 0 18 18V9.5"/><path class="ds-icon-accent" d="M10 20V16A2 2 0 0 1 14 16V20"/>"#;
pub const EXTERNAL_LINK: &str = r#"<path d="M13.5 4H20V10.5M20 4L11.5 12.5"/><path d="M17.5 14V17.5A2.5 2.5 0 0 1 15 20H6.5A2.5 2.5 0 0 1 4 17.5V9A2.5 2.5 0 0 1 6.5 6.5H10"/>"#;
