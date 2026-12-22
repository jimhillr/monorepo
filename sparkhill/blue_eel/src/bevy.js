// The `practice-screen` mode's `bevy` choice (`src/bevy_js.rs`): puts the
// Bevy build of `../blue_eel_bevy` behind the same `window.eelCanvas` calls
// the page makes of the canvas (`canvas.js`), the canvas standing in if
// Bevy can't start. `src/device.rs` loads this file as a module
// (`#[wasm_bindgen(module = ...)]`), served from Blue Eel's own origin, so
// the Content Security Policy needs no 'unsafe-eval' (SPK-T15). Nothing
// here loads Bevy until a learner on this mode presses Start.

/**
 * `window.eelBevy`: its `use(on)` turns the Bevy screen on or off for the
 * practice that starts next. `DIR` is where the build is served, on Blue
 * Eel's own origin; `START_WITHIN_MS` how long Bevy may take to draw its
 * first frame once its files have loaded.
 */
function makeBevy(DIR, START_WITHIN_MS) {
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
}

/** Runs the call `name` with `args`; Rust awaits what it returns. */
export function run(name, args) {
  if (name !== 'bevy.use') throw new Error('Blue Eel has no Bevy call ' + name);
  const [on, dir, startWithinMs] = args;
  if (on) {
    window.eelBevy = window.eelBevy || makeBevy(dir, startWithinMs);
    window.eelBevy.use(true);
  } else if (window.eelBevy) {
    window.eelBevy.use(false);
  }
  return 'ok';
}
