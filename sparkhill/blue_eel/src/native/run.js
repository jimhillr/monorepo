// Runs Blue Eel's calls in the native app's window. The window's page loads
// this file (index.html beside it) with the web app's own `device.js` and
// `canvas.js`, all from the app itself; `src/device/native.rs` hands each
// call over as `[file, name, args]` steps.
import { run as device, stamp } from './device.js';
import { run as canvas } from './canvas.js';

const files = { device, canvas };

// What a tablet's web view can't do as a browser does: save a file. On
// Android `../../android/MainActivity.kt` asks where, and answers
// `blueEelSaved` once it is written or the person changed their mind. On an
// iPad the app does, through what it gave `blueEelOnSave` (`ipad_files.rs`).
let saved;
window.blueEelSaved = (done) => { saved?.(done ? 'saved' : ''); saved = undefined; };
let saveOnIpad;
window.blueEelOnSave = (to) => { saveOnIpad = to; };
const save = (name, data, type) => (saveOnIpad
  ? saveOnIpad([name, data]).then((done) => (done ? 'saved' : ''))
  : saveOnAndroid(name, data, type));
const saveOnAndroid = (name, data, type) => new Promise((answer) => {
  // A second one gives up on the first, as its screen is gone.
  saved?.('');
  saved = answer;
  window.BlueEelAndroid.save(name, type.split(';')[0], data);
});
const onTablet = {
  'file.saveBase64': save,
  'file.saveText': async (name, text, type, stamped) =>
    save(stamped ? stamp(name) : name, await base64(new Blob([text])), type),
};

/** What is in `blob`, as base64. */
const base64 = (blob) => new Promise((done, failed) => {
  const reader = new FileReader();
  reader.onload = () => done(reader.result.split(',')[1] ?? '');
  reader.onerror = () => failed(reader.error);
  reader.readAsDataURL(blob);
});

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
      const here = (window.BlueEelAndroid || saveOnIpad) && onTablet[name];
      last = await (here ? here(...args) : files[file](name, args));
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

// What Android opened the app with: the browser, back from a sign-in
// (`app_link.rs`). MainActivity.kt keeps it until it is asked for, and says
// here when there is more.
let returned;
window.blueEelReturned = () => {
  const address = returned && window.BlueEelAndroid.returned();
  if (address) returned([address, false]);
};

/** Hands `[address, whether it came before this]` to `to`, each time. */
window.blueEelOnReturn = (to) => {
  returned = to;
  const address = window.BlueEelAndroid.returned();
  if (address) to([address, true]);
};

// More of one file than any page of Blue Eel's takes, so a page still sees
// that a file is too big.
const MOST = 2_000_000;

const chooses = (event) => event.target instanceof HTMLInputElement && event.target.type === 'file';

/** Tells Dioxus what `field` was given, as it does once its own chooser has answered. */
const given = (field, files) => {
  const element = field.closest('[data-dioxus-id]')?.getAttribute('data-dioxus-id');
  if (!field.isConnected || !element) return;
  const values = files.map((file) => ({ key: field.name, file }));
  window.interpreter.sendSerializedEvent({
    name: 'change', element: Number(element), bubbles: true, data: { value: '', valid: true, values },
  });
};

/**
 * Has the iPad's own screen choose files (`ipad_files.rs`). `choose` gets
 * `[the kinds the field takes, whether more than one]` and answers with
 * `{ path, size }` for each, for Dioxus to read it there.
 */
window.blueEelOnChoose = (choose) => {
  window.addEventListener('click', async (event) => {
    if (!chooses(event)) return;
    // Neither the web view nor Dioxus opens its own.
    event.preventDefault();
    event.stopPropagation();
    const field = event.target;
    const kinds = field.accept.split(',').map((kind) => kind.trim()).filter((kind) => kind.includes('/'));
    const files = await choose([kinds, field.multiple]);
    if (files.length) given(field, files.map((file) => ({ ...file, last_modified: Date.now(), content_type: null })));
  }, true);
};

/**
 * Has Android's web view choose files, where Dioxus can't
 * (`chosen_files.rs`). `keep` gets `[name, base64]` for each and answers
 * where each one is now, for Dioxus to read it there.
 */
window.blueEelOnChosen = (keep) => {
  // Dioxus never hears of the press, so it doesn't stop it.
  window.addEventListener('click', (event) => { if (chooses(event)) event.stopPropagation(); }, true);
  window.addEventListener('input', (event) => { if (chooses(event)) event.stopPropagation(); }, true);
  window.addEventListener('change', async (event) => {
    if (!chooses(event)) return;
    event.stopPropagation();
    const field = event.target;
    const files = [...field.files];
    // So the same file, mended, can be chosen again.
    field.value = '';
    const places = await keep(await Promise.all(
      files.map(async (file) => [file.name, await base64(file.slice(0, MOST))]),
    ));
    // Android may not know when a file was last changed, and says 1601. Dioxus
    // drops an event with a time before 1970.
    given(field, places.map((path, i) => (
      { path, size: files[i].size, last_modified: Math.max(0, files[i].lastModified), content_type: files[i].type }
    )));
  }, true);
};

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
