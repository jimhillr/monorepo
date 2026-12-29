// Runs Blue Eel's calls in the native app's window. The window's page loads
// this file (index.html beside it) with the web app's own `device.js` and
// `canvas.js`, all from the app itself; `src/device/native.rs` hands each
// call over as `[file, name, args]` steps.
import { run as device } from './device.js';
import { run as canvas } from './canvas.js';

const files = { device, canvas };

// How long an answered call's channel is kept. Dioxus forgets a call once
// the page's garbage collector takes its channel, even when the answer is
// still waiting for Rust to read it; the answer would then be lost, and a
// recorded tracing would read as an empty one.
const KEEP_MS = 10_000;

/**
 * Runs each step in order, awaiting each, and answers with the last one's
 * value. `channel` is the call's own, from Dioxus.
 */
window.blueEelRun = async (channel, steps) => {
  try {
    let last = null;
    for (const [file, name, args] of steps) {
      last = await files[file](name, args);
    }
    return last ?? null;
  } finally {
    setTimeout(() => channel, KEEP_MS);
  }
};
