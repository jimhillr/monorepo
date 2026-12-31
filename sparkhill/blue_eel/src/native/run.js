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

// What had focus before the grown-up check opened (`grown_up_check.rs`), so
// closing it gives focus back.
let had;
window.blueEelFocus = {
  keep: () => { had = document.activeElement; },
  giveBack: () => { if (had?.isConnected) had.focus(); had = undefined; },
};

// Android's Back button (`back.rs`). `../../android/MainActivity.kt` presses
// it, and leaves the app itself when this doesn't answer true.
let back;
window.blueEelBack = () => { back?.(); return Boolean(back); };
window.blueEelOnBack = (to) => { back = to; };

// The links pressed before the app above asked for them.
const waiting = [];
let press = (link) => waiting.push(link);

/**
 * Hands each link pressed in the window, from the first, to `to` as
 * `[address, whether the website opens it in a new tab]` (`links.rs`).
 */
window.blueEelLinks = (to) => {
  press = to;
  waiting.splice(0).forEach(to);
};

// The app above has had its chance to answer the press by the time it gets
// here. A link within the page and a download stay the window's own.
for (const kind of ['click', 'auxclick']) {
  // Dioxus would hand every link, a page of the app's included, to the
  // system's browser as it is written.
  window.addEventListener(kind, () => { window.interpreter.intercept_link_redirects = false; }, true);
  window.addEventListener(kind, (event) => {
    const link = event.target instanceof Element && event.target.closest('a[href]');
    if (!link || event.defaultPrevented || event.button === 2) return;
    const href = link.getAttribute('href');
    if (link.hasAttribute('download') || href.startsWith('#')) return;
    event.preventDefault();
    press([href, link.target === '_blank']);
  });
}
