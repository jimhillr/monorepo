//! The `practice-screen` mode's `bevy` choice (`modes.rs`): the practice
//! screen drawn by the Bevy build of `../blue_eel_bevy`, for the domain
//! experts to compare with the canvas (step 3 of
//! `../issues/bevy-practice-screen-experiment.md`).
//!
//! The practice page drives its screen only through `window.eelCanvas`
//! (`canvas_js.rs`), so `bevy.js` puts the Bevy build behind the same
//! calls and the page needs no other change. It fetches `/bevy/game.js` and
//! its wasm from Blue Eel's own site, and only once a learner on this mode
//! presses Start: the build is megabytes, far past the first visit's
//! budget (SPRK-013). Its canvas takes the page canvas's place. Until the
//! build has drawn its first frame the page's calls wait; if the device has
//! no WebGL2, the files don't load or Bevy doesn't start within
//! [`START_WITHIN_MS`], the page's own canvas comes back and gets them
//! instead. Nothing leaves the device (SPRK-006): the page judges the
//! recording itself, as with the canvas.

/// Where the Bevy build is served, on Blue Eel's own origin
/// (`../blue_eel_cloudflare/mise.toml` copies it there).
pub const BEVY_DIR: &str = "/bevy/";

/// How long Bevy may take to draw its first frame once its files have
/// loaded, before the canvas stands in.
pub const START_WITHIN_MS: u32 = 10_000;

/// `bevy.js`, which defines `window.eelBevy` once a learner is on `bevy`;
/// its `use(on)` turns the Bevy screen on or off for the practice that
/// starts next, with `canvas.js`' `window.eelCanvas` as the fallback.
#[cfg(test)]
const BEVY_JS: &str = include_str!("bevy.js");

/// The call that puts the practice screen `choice` (as saved for the
/// `practice-screen` mode) in place for the practice that starts next.
/// The Bevy loader is made only once a learner is on `bevy`, so
/// everyone else's page loads none of the build.
pub fn use_js(choice: &str) -> String {
    crate::device::call("bevy.use", (bevy_on(choice), BEVY_DIR, START_WITHIN_MS))
}

/// Whether `choice` turns the Bevy screen on. Never in the native app, which
/// leaves the Bevy build out (sparkhill decision 0009).
pub fn bevy_on(choice: &str) -> bool {
    !cfg!(feature = "native")
        && crate::modes::chosen(&crate::modes::PRACTICE_SCREEN, choice) == "bevy"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(not(feature = "native"))]
    #[test]
    fn only_the_bevy_choice_loads_bevy() {
        assert!(bevy_on("bevy") && bevy_on(" Bevy "));
        for other in ["", "canvas", "<script>", "unity"] {
            assert!(!bevy_on(other), "{other}");
            assert_eq!(use_js(other), r#"[["bevy.use",false,"/bevy/",10000]]"#);
        }
        assert_eq!(use_js("bevy"), r#"[["bevy.use",true,"/bevy/",10000]]"#);
        assert!(BEVY_JS.contains("import(DIR + 'game.js')"));
        // The loader is made only for a learner on `bevy`.
        assert!(BEVY_JS.contains("if (on) {\n    window.eelBevy = window.eelBevy || makeBevy("));
    }

    #[test]
    fn the_bevy_build_comes_only_from_blue_eel_s_own_site() {
        let js = BEVY_JS;
        assert!(use_js("bevy").contains(r#""/bevy/""#));
        for elsewhere in [
            "http:",
            "https:",
            "//cdn",
            "fetch(",
            "XMLHttpRequest",
            "sendBeacon",
        ] {
            assert!(!js.contains(elsewhere), "{elsewhere}");
        }
    }

    #[test]
    fn it_answers_every_call_the_page_makes_of_the_canvas() {
        // The calls in components/practice.rs, patterns.rs, technique.rs
        // and the Playwright tests.
        for call in [
            "init(",
            "clear(",
            "showMarks(",
            "startRecording(",
            "setLive(",
            "stopRecording(",
            "drawLetter(",
            "demonstrationPath(",
            "technique(",
            "offLetterPoints(",
            "wrongWayPoints(",
            "liveTimesMs(",
        ] {
            assert!(BEVY_JS.contains(call), "{call}");
        }
        // And the exports it calls are blue_eel_bevy/src/web.rs's.
        for export in [
            "eel_clear",
            "eel_show_marks",
            "eel_start_recording",
            "eel_set_live",
            "eel_flush",
            "eel_recording",
            "eel_demonstration_path",
            "eel_draw_letter",
        ] {
            assert!(BEVY_JS.contains(&format!("game.{export}(")), "{export}");
        }
    }
}
