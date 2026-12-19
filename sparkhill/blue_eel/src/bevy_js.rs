//! The `practice-screen` mode's `bevy` choice (`modes.rs`): the practice
//! screen drawn by the Bevy build of `../blue_eel_bevy`, for the domain
//! experts to compare with the canvas (step 3 of
//! `../issues/bevy-practice-screen-experiment.md`).
//!
//! The practice page drives its screen only through `window.eelCanvas`
//! (`canvas_js.rs`), so [`BEVY_JS`] puts the Bevy build behind the same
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

/// JavaScript that defines `window.eelBevy` once per page load; its
/// `use(on)` turns the Bevy screen on or off for the practice that starts
/// next. Run after `CANVAS_JS`, whose `window.eelCanvas` is the fallback.
pub const BEVY_JS: &str = r#"
window.eelBevy = window.eelBevy || (function() {
  const DIR = '__BEVY_DIR__';
  const START_WITHIN_MS = __START_WITHIN_MS__;
  // A recording with no strokes, for a Done pressed before Bevy started.
  const EMPTY = JSON.stringify({boundary: {top: -10, capLine: 0, meanLine: 50, baseLine: 100, beardLine: 150, bottom: 160}, path: []});
  let state = 'off';           // 'off', 'loading', 'ready' or 'failed'
  let on = false;              // whether the mode asks for Bevy
  let canvasImpl = null;       // canvas_js.rs's eelCanvas, the fallback
  let held = [];               // calls made while Bevy loads
  let game = null;             // the build's exports (blue_eel_bevy/src/web.rs)
  let canvasId = 'eel-canvas';
  let pageCanvas = null;       // the page's canvas, while Bevy's stands in
  let onDone = null;           // init's callback: a demonstration finished
  let lastTechnique = '';

  // Bevy's canvas. The build finds it by this attribute
  // (blue_eel_bevy/src/lib.rs, EMBEDDED_CANVAS) and fills its box.
  const surface = document.createElement('canvas');
  surface.setAttribute('data-eel-bevy', '');

  // Bevy's canvas takes the page canvas's place, id, class and label, so
  // the layout, the tests and screen readers find it as before.
  function place() {
    const el = document.getElementById(canvasId);
    if (!el || el === surface) return;
    pageCanvas = el;
    surface.className = el.className;
    surface.setAttribute('aria-label', el.getAttribute('aria-label') || 'Writing area');
    surface.style.touchAction = 'none';
    surface.style.backgroundColor = '#F9F7F0';
    el.removeAttribute('id');
    el.replaceWith(surface);
    surface.id = canvasId;
  }

  // The page's canvas back in its place.
  function unplace() {
    if (pageCanvas && surface.isConnected) {
      surface.removeAttribute('id');
      surface.replaceWith(pageCanvas);
      pageCanvas.id = canvasId;
    }
    pageCanvas = null;
  }

  const bevyImpl = {
    init(id, done) { canvasId = id; onDone = done; place(); return true; },
    clear() { game.eel_clear(); },
    showMarks() { game.eel_show_marks(); },
    technique() { return lastTechnique; },
    startRecording() { game.eel_start_recording(); },
    setLive(live, units) { game.eel_set_live(!!live); },
    offLetterPoints() { return 0; },
    wrongWayPoints() { return 0; },
    liveTimesMs() { return []; },
    // Every stroke drawn so far, once Bevy has taken in the last of the
    // pointer's moves; the page awaits it as it does the canvas's.
    stopRecording() {
      return new Promise(resolve => {
        const answer = () => { clearTimeout(timer); resolve(game.eel_recording()); };
        const timer = setTimeout(() => { window.removeEventListener('eel-bevy-recorded', answer); resolve(game.eel_recording()); }, 1000);
        window.addEventListener('eel-bevy-recorded', answer, {once: true});
        game.eel_flush();
      });
    },
    demonstrationPath() { return JSON.parse(game.eel_demonstration_path()); },
    drawLetter(json, technique) { lastTechnique = technique; game.eel_draw_letter(json, technique); },
  };

  // Stands in while Bevy loads: holds each call for whichever screen
  // answers.
  const waiting = {};
  for (const name of Object.keys(bevyImpl)) {
    waiting[name] = (...args) => {
      held.push([name, args]);
      if (name === 'init') { canvasId = args[0]; onDone = args[1]; }
      if (name === 'drawLetter') lastTechnique = args[1];
      if (name === 'stopRecording') return EMPTY;
      if (name === 'demonstrationPath') return [];
      if (name === 'technique') return lastTechnique;
      return true;
    };
  }

  function replay(impl) {
    const calls = held;
    held = [];
    for (const [name, args] of calls) impl[name](...args);
  }

  function ready() {
    if (state !== 'loading') return;
    state = 'ready';
    if (on) {
      window.eelCanvas = bevyImpl;
      replay(bevyImpl);
    }
  }

  function fail(why) {
    if (state === 'failed') return;
    console.warn('Blue Eel: the Bevy practice screen is off, so the canvas draws instead:', why);
    state = 'failed';
    unplace();
    if (window.eelCanvas === waiting || window.eelCanvas === bevyImpl) window.eelCanvas = canvasImpl;
    if (on && canvasImpl) replay(canvasImpl);
    held = [];
  }

  function webgl2() {
    try { return !!document.createElement('canvas').getContext('webgl2'); } catch (e) { return false; }
  }

  async function load() {
    if (!webgl2()) return fail('this device has no WebGL2');
    try {
      game = await import(DIR + 'game.js');
      window.addEventListener('eel-bevy-ready', ready, {once: true});
      window.addEventListener('eel-bevy-demonstrated', () => {
        if (window.eelCanvas === bevyImpl && onDone) onDone();
      });
      try {
        await game.default();
      } catch (e) {
        // Bevy's event loop takes over by throwing this on purpose.
        if (!String((e && e.message) || e).includes('Using exceptions for control flow')) throw e;
      }
      setTimeout(() => { if (state === 'loading') fail('it did not start in time'); }, START_WITHIN_MS);
    } catch (e) {
      fail(e);
    }
  }

  return {
    // Bevy for the practice that starts next, or the canvas.
    use(want) {
      on = !!want;
      const current = window.eelCanvas;
      if (current && current !== waiting && current !== bevyImpl) canvasImpl = current;
      if (!on || state === 'failed') {
        unplace();
        if (current === waiting || current === bevyImpl) window.eelCanvas = canvasImpl;
        held = [];
        return;
      }
      if (state === 'ready') {
        window.eelCanvas = bevyImpl;
        place();
        return;
      }
      window.eelCanvas = waiting;
      place();
      if (state === 'off') {
        state = 'loading';
        load();
      }
    },
    // 'off', 'loading', 'ready' or 'failed', for the Playwright tests.
    state() { return state; },
  };
})();
"#;

/// JavaScript that puts the practice screen `choice` (as saved for the
/// `practice-screen` mode) in place for the practice that starts next.
/// The Bevy loader is defined only once a learner is on `bevy`, so
/// everyone else's page carries none of it.
pub fn use_js(choice: &str) -> String {
    if bevy_on(choice) {
        let js = BEVY_JS
            .replace("__BEVY_DIR__", BEVY_DIR)
            .replace("__START_WITHIN_MS__", &START_WITHIN_MS.to_string());
        format!("{js}\nwindow.eelBevy.use(true);")
    } else {
        "window.eelBevy && window.eelBevy.use(false);".to_string()
    }
}

/// Whether `choice` turns the Bevy screen on.
pub fn bevy_on(choice: &str) -> bool {
    crate::modes::chosen(&crate::modes::PRACTICE_SCREEN, choice) == "bevy"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_bevy_choice_loads_bevy() {
        assert!(bevy_on("bevy") && bevy_on(" Bevy "));
        for other in ["", "canvas", "<script>", "unity"] {
            assert!(!bevy_on(other), "{other}");
            assert!(!use_js(other).contains("import("), "{other}");
        }
        let js = use_js("bevy");
        assert!(js.ends_with("window.eelBevy.use(true);"));
        assert!(js.contains("import(DIR + 'game.js')"));
        assert!(!js.contains("__"), "every placeholder is filled in");
    }

    #[test]
    fn the_bevy_build_comes_only_from_blue_eel_s_own_site() {
        let js = use_js("bevy");
        assert!(js.contains("const DIR = '/bevy/';"));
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
