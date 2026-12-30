// Blue Eel's own JavaScript for what Rust can't do itself: the device's
// storage, the address bar, sign-in, calls to the API Worker, downloads
// and focus. `src/device.rs` loads this file as a module
// (`#[wasm_bindgen(module = ...)]`), so it is served from Blue Eel's own
// origin and the Content Security Policy needs no 'unsafe-eval' (SPK-T15):
// the app never runs JavaScript built from a string. Rust names a call
// and passes its arguments as JSON; each call returns a string (or
// nothing), as the old scripts did.
//
// The practice canvas is `canvas.js`, the Bevy screen `bevy.js`.

/** `area`'s storage: `localStorage` or `sessionStorage`. */
function store(area) {
  return area === 'session' ? sessionStorage : localStorage;
}

/** `{status, body}` as JSON for a `fetch`, or status -1 when it failed. */
async function send(url, init) {
  try {
    const response = await fetch(url, { ...init, credentials: 'omit', referrerPolicy: 'no-referrer' });
    return JSON.stringify({ status: response.status, body: await response.text() });
  } catch (e) {
    return JSON.stringify({ status: -1, body: '' });
  }
}

/** `window.blueEelFirst`, running `first-answer.js` now if it hasn't arrived. Without it no sign-in can finish. */
async function firstAnswer() {
  if (!window.blueEelFirst) {
    await new Promise((done) => {
      const script = document.createElement('script');
      script.src = '/assets/first-answer.js';
      script.onload = done;
      script.onerror = done;
      document.head.append(script);
    });
  }
  const cameBack = new URLSearchParams(location.search).has('state');
  return window.blueEelFirst || { boot: { ended: cameBack ? { threw: true } : null } };
}

/** Saves `blob` as the download `name`, through a short-lived object URL. */
function download(blob, name) {
  const url = URL.createObjectURL(blob);
  const a = document.createElement('a');
  a.href = url;
  a.download = name;
  document.body.appendChild(a);
  a.click();
  a.remove();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
}

/** 32 random bytes, base64url. */
function randomWord() {
  const bytes = new Uint8Array(32);
  crypto.getRandomValues(bytes);
  return base64url(bytes);
}

function base64url(bytes) {
  return btoa(String.fromCharCode(...bytes)).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
}

const calls = {
  // Storage: `area` is 'local' or 'session'. Only reading and writing: the
  // rules about what localStorage keeps are in Rust (`kept.rs`), which the
  // native app shares. Every call keeps quiet when storage is blocked
  // (private windows).

  /** The value under `key`, or "". */
  'store.get'(area, key) {
    try { return store(area).getItem(key) || ''; } catch (e) { return ''; }
  },

  /** Sets each `[key, value]`, or removes the key when value is null. */
  'store.write'(area, pairs) {
    try {
      for (const [key, value] of pairs) {
        if (value === null) store(area).removeItem(key);
        else store(area).setItem(key, value);
      }
    } catch (e) {}
    return 'ok';
  },

  /** The value under `key`, once: it is removed. "" when there is none. */
  'store.take'(area, key) {
    try {
      const value = store(area).getItem(key) || '';
      store(area).removeItem(key);
      return value;
    } catch (e) { return ''; }
  },

  /** Every key, as a JSON array. */
  'store.keys'(area) {
    try { return JSON.stringify(Object.keys(store(area))); } catch (e) { return '[]'; }
  },

  // The address.

  /** The address's fragment, `#` and all. */
  'address.fragment'() {
    return window.location.hash || '';
  },

  /** Waits for the fragment to change, and returns the new one. */
  async 'address.nextFragment'() {
    await new Promise((done) => window.addEventListener('hashchange', done, { once: true }));
    return window.location.hash || '';
  },

  /** Takes the fragment off the address. */
  'address.clearFragment'() {
    try { history.replaceState(history.state, '', window.location.pathname + window.location.search); } catch (e) {}
    return 'ok';
  },

  /** The site's origin, such as `https://blue-eel.jimhillr.com`. */
  'address.origin'() {
    return window.location.origin;
  },

  /** The address's query, `?` and all. */
  'address.search'() {
    return window.location.search;
  },

  /** The code a /join page was opened with, kept for the sign-in (`guardian_mode/invitation.rs`). */
  'invitation.take'(fragment, key) {
    let code = '';
    if (location.hash.startsWith(fragment)) {
      code = location.hash.slice(fragment.length);
      try { sessionStorage.setItem(key, code); } catch (e) {}
      history.replaceState(history.state, '', location.pathname);
    } else {
      try { code = sessionStorage.getItem(key) || ''; } catch (e) {}
    }
    return code;
  },

  // The page.

  /** Sets the page's title. */
  'page.title'(title) {
    document.title = title;
    return 'ok';
  },

  /** Opens the browser's print dialog for the part of the page app.css shows for `part` (`:root[data-print]`), and nothing else on it. */
  'page.print'(part) {
    const root = document.documentElement;
    root.setAttribute('data-print', part);
    window.addEventListener('afterprint', () => root.removeAttribute('data-print'), { once: true });
    window.print();
    return 'ok';
  },

  /** Sets the page's description. */
  'page.description'(description) {
    document.querySelector('meta[name="description"]')?.setAttribute('content', description);
    return 'ok';
  },

  /** Turns the design system look on (linking `sheets` once, in order) or off (`look.rs`). */
  'look.apply'(on, sheets, theme) {
    const root = document.documentElement;
    const added = document.querySelectorAll('[data-blueeel-look]');
    if (on) {
      if (added.length === 0) {
        for (const href of sheets) {
          const link = document.createElement('link');
          link.rel = 'stylesheet';
          link.href = href;
          link.setAttribute('data-blueeel-look', '');
          document.head.appendChild(link);
        }
      }
      root.setAttribute('data-theme', theme);
      root.setAttribute('data-blueeel-look', 'design-system');
    } else {
      for (const el of added) if (el !== root) el.remove();
      root.removeAttribute('data-theme');
      root.removeAttribute('data-blueeel-look');
    }
    if (window.eelCanvas && window.eelCanvas.restyle) window.eelCanvas.restyle();
    return 'ok';
  },

  /** Moves focus to the next (or previous) focusable element inside `container`, wrapping round (`components/focus_trap.rs`). */
  'focus.tab'(container, focusable, backwards) {
    const c = document.querySelector(container);
    if (!c) return 'ok';
    const f = Array.from(c.querySelectorAll(focusable));
    if (!f.length) return 'ok';
    let i = f.indexOf(document.activeElement);
    i = backwards ? (i <= 0 ? f.length - 1 : i - 1) : (i < 0 || i === f.length - 1 ? 0 : i + 1);
    f[i].focus();
    return 'ok';
  },

  /** Saves `text` as the download `name`; `stamped` puts the time before the extension. */
  'file.saveText'(name, text, type, stamped) {
    try {
      let file = name;
      if (stamped) {
        const dot = name.lastIndexOf('.');
        file = dot < 0 ? name + '-' + Date.now() : name.slice(0, dot) + '-' + Date.now() + name.slice(dot);
      }
      download(new Blob([text], { type }), file);
      return 'saved';
    } catch (e) { return ''; }
  },

  /** Saves base64 `data` as the download `name`. */
  'file.saveBase64'(name, data, type) {
    try {
      const bytes = Uint8Array.from(atob(data), (c) => c.charCodeAt(0));
      download(new Blob([bytes], { type }), name);
      return 'saved';
    } catch (e) { return ''; }
  },

  /** Copies `text` to the clipboard: 'yes', or 'no' when the browser won't. */
  async 'clipboard.copy'(text) {
    try { await navigator.clipboard.writeText(text); return 'yes'; } catch (e) { return 'no'; }
  },

  // The clock.

  /** The time, in seconds, as a string. */
  'clock.now'() {
    return String(Math.floor(Date.now() / 1000));
  },

  /** Waits `millis` (or until the tab wakes, whichever is later) and returns the time in seconds. */
  async 'clock.wait'(millis) {
    await new Promise((r) => setTimeout(r, millis));
    return String(Math.floor(Date.now() / 1000));
  },

  // Speed marks for e2e/speed.spec.ts (SPRK-013, PERF-301).

  /** Marks the tap on ✓. */
  'speed.checkTapped'() {
    performance.mark('eel-check-tapped');
    return 'ok';
  },

  /** Marks the answer once it is on screen and measures `eel-check` from the tap. */
  'speed.checkAnswered'() {
    requestAnimationFrame(() => setTimeout(() => {
      performance.mark('eel-check-answered');
      performance.measure('eel-check', 'eel-check-tapped', 'eel-check-answered');
    }));
    return 'ok';
  },

  // Blue Eel's own use (`usage.rs`, sparkhill decision 0010).

  /** Once the page has loaded and is idle: how the browser got here, 'navigate', 'reload', 'back_forward', or 'sign_in' when it came back from Auth0. */
  async 'usage.opened'() {
    if (document.readyState !== 'complete') await new Promise((done) => addEventListener('load', done, { once: true }));
    // On the load that comes back from a sign-in, first-answer.js may still be asking who signed in: that goes first, for at most 10 seconds.
    const first = window.blueEelFirst;
    if (first) {
      const answered = Promise.resolve(first.boot).then(() => first.me?.answer).catch(() => {});
      await Promise.race([answered, new Promise((done) => setTimeout(done, 10000))]);
    }
    await new Promise((done) => (window.requestIdleCallback ? requestIdleCallback(done, { timeout: 5000 }) : setTimeout(done, 1000)));
    const entry = performance.getEntriesByType('navigation')[0];
    if (!entry) return '';
    return entry.type === 'navigate' && new URL(entry.name).searchParams.has('state') ? 'sign_in' : entry.type;
  },

  /** Waits until someone comes back to the page after `away` milliseconds with it hidden. */
  'usage.back'(away) {
    return new Promise((done) => {
      let hidden = document.hidden ? Date.now() : null;
      const seen = () => {
        if (document.hidden) hidden = Date.now();
        else if (hidden !== null && Date.now() - hidden >= away) {
          document.removeEventListener('visibilitychange', seen);
          done('back');
        } else hidden = null;
      };
      document.addEventListener('visibilitychange', seen);
    });
  },

  /** Waits for a script to fail, and returns the kind of error, such as 'TypeError', never its message. */
  'usage.error'() {
    const kinds = ['EvalError', 'RangeError', 'ReferenceError', 'RuntimeError', 'SyntaxError', 'TypeError', 'URIError'];
    return new Promise((done) => {
      const failed = (error) => done(error && kinds.includes(error.name) ? error.name : 'Error');
      addEventListener('error', (event) => { if (event.error) failed(event.error); });
      addEventListener('unhandledrejection', (event) => failed(event.reason));
    });
  },

  /** Posts `body` to `path` on this site, with no cookie and no address of the page, unless the browser asks not to be measured or somebody pressed Don't count this browser on Privacy (`kept` is where that is kept). Nobody waits for it. */
  'usage.send'(kept, path, body) {
    let no = '';
    try { no = store('local').getItem(kept) || ''; } catch (e) {}
    if (no || navigator.doNotTrack === '1' || window.doNotTrack === '1' || navigator.globalPrivacyControl === true) return 'no';
    send(path, { method: 'POST', headers: { 'content-type': 'application/json' }, body, keepalive: true });
    return 'ok';
  },

  // The API Worker and Auth0 (`learner_session.rs`).

  /**
   * Calls `url` with `method`, the bearer `token` (if any) and the JSON `body` (if any). Returns `{status, body}`.
   * What `first-answer.js` already asked with this token is taken over, once; if it never got there, it is asked again.
   */
  async 'api.call'(url, method, token, body) {
    const asked = window.blueEelFirst?.me;
    if (asked && method === 'GET' && asked.url === url && asked.token === token) {
      window.blueEelFirst.me = null;
      const answer = await asked.answer;
      if (answer.status !== -1) return JSON.stringify(answer);
    }
    const headers = { 'content-type': 'application/json' };
    if (token !== null) headers.authorization = 'Bearer ' + token;
    return send(url, { method, headers, body });
  },

  /**
   * What `public/assets/first-answer.js` found as the page opened, once: a
   * `Boot` as JSON, less the stored session, which Rust adds (`kept.rs`).
   * The sign-in's code leaves the address here, not there, because the app
   * reads it as it starts (`query_history.rs`).
   */
  async 'session.boot'() {
    const first = await firstAnswer();
    const boot = first.boot;
    first.boot = null;
    const { address, ...out } = (await boot) || {};
    if (address) history.replaceState(null, '', address);
    return JSON.stringify(out);
  },

  /**
   * Sends the browser to Auth0 to sign an adult in, with a fresh PKCE
   * verifier, state and nonce kept in `sessionStorage`, and the page to
   * come back to.
   */
  async 'session.signIn'(pendingKey, base, back) {
    const verifier = randomWord();
    const state = randomWord();
    const nonce = randomWord();
    const digest = new Uint8Array(await crypto.subtle.digest('SHA-256', new TextEncoder().encode(verifier)));
    const challenge = base64url(digest);
    try { sessionStorage.setItem(pendingKey, JSON.stringify({ state, verifier, back })); } catch (e) { return 'no-storage'; }
    const start = base + '&redirect_uri=' + encodeURIComponent(location.origin + '/');
    location.assign(start + '&state=' + state + '&nonce=' + nonce + '&code_challenge=' + challenge);
    return 'ok';
  },

  /**
   * Signs out at Auth0, once Rust has forgotten the session (`kept.rs`). It sends the browser
   * back to this site's start. The browser may keep the page it leaves in
   * memory, the adult's token and screens included, and bring it back with
   * the Back button: that page is hidden as it leaves and reloads, signed
   * out, if it ever comes back.
   */
  'session.signOut'(keys, logoutBase) {
    try {
      sessionStorage.removeItem(keys.pending);
      sessionStorage.removeItem(keys.signedIn);
    } catch (e) {}
    addEventListener('pagehide', () => { document.documentElement.hidden = true; });
    addEventListener('pageshow', (event) => { if (event.persisted) location.reload(); });
    location.assign(logoutBase + encodeURIComponent(location.origin));
    return 'ok';
  },
};

/** Runs the call `name` with `args`; Rust awaits what it returns. */
export function run(name, args) {
  const call = calls[name];
  if (!call) throw new Error('Blue Eel has no device call ' + name);
  return call(...args);
}
