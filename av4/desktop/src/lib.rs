//! AV4's desktop app: the main window, its menus and the database files
//! behind them.
//!
//! The window is drawn with Dioxus ([`ui`]). Everything it shows and does
//! is worked out in plain Rust first ([`layout`], [`menus`], [`window`],
//! [`app`], [`files`]), so the rules are tested without a screen. The
//! order sums and the database itself are `av4_core`'s.

pub mod app;
pub mod clock;
pub mod disk;
pub mod files;
pub mod keys;
pub mod layout;
pub mod menus;
pub mod recent;
pub mod settings;
pub mod start_up;
pub mod ui;
pub mod upgrade;
pub mod window;

/// The version the title bar shows. The Rust program is AV4 version 6
/// (Jim, 2026-12-24); the number is the workspace's own, so there is one
/// place to change it. The original used its version only to show it (the
/// title bar, About, its error log), so nothing else follows this number.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The release of the original this program matches
/// (issues/match-the-5-12-8-release.md).
pub const MATCHES: &str = "5.12.8";
