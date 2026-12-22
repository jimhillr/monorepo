//! The practice canvas's JavaScript, in `canvas.js` (`window.eelCanvas`),
//! which `device.rs` loads as a module instead of running it with `eval`
//! (SPK-T15). Matches the behavior of blue.eel.education's EelCanvas
//! component.

/// `canvas.js`, which the tests read.
#[cfg(test)]
pub const CANVAS_JS: &str = include_str!("canvas.js");

/// The call that puts a fresh `window.eelCanvas` in place, as each
/// practice page mount does.
pub const INSTALL: &str = r#"[["canvas.install"]]"#;
