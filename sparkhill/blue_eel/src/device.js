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

/** Every key in `localStorage`. */
function localKeys() {
  const keys = [];
  for (let i = 0; i < localStorage.length; i++) keys.push(localStorage.key(i) || '');
  return keys;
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
  // Storage: `area` is 'local' or 'session'. Every call keeps quiet when
  // storage is blocked (private windows).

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

  /** The saved settings (`settings.rs`) as JSON, with a running session's own sequence and technique over the device's. */
  'settings.load'(learnerKey, sequenceKey, techniqueKey, runningKey) {
    let student = '', sequence = '', technique = '', session = null;
    try {
      student = localStorage.getItem(learnerKey) || '';
      sequence = localStorage.getItem(sequenceKey) || '';
      technique = localStorage.getItem(techniqueKey) || '';
      const running = JSON.parse(localStorage.getItem(runningKey) || 'null');
      if (running && typeof running.learner === 'string' && running.ends_at * 1000 > Date.now()) {
        session = running.learner;
        if (typeof running.sequence === 'string') sequence = running.sequence;
        if (typeof running.technique === 'string') technique = running.technique;
      }
    } catch (e) {}
    return JSON.stringify({ student, sequence, technique, session });
  },

  /** Keeps `sequence` and `technique` with the session under `runningKey`, so they go when it does; the device's own stay as they are. */
  'settings.saveForSession'(runningKey, sequence, technique) {
    try {
      const running = JSON.parse(localStorage.getItem(runningKey) || 'null');
      if (running) localStorage.setItem(runningKey, JSON.stringify({ ...running, sequence, technique }));
    } catch (e) {}
    return 'ok';
  },

  /** Puts the place under `key` back on the technique chosen in Settings (`place.rs`). */
  'place.resetRound'(key) {
    try {
      const p = JSON.parse(localStorage.getItem(key) || 'null');
      if (p) { p.round = null; p.finished = false; localStorage.setItem(key, JSON.stringify(p)); }
    } catch (e) {}
    return 'ok';
  },

  /** Every guest name with practice on this device, sorted, as JSON (`carry_over.rs`). */
  'carry.names'(sessionPrefix) {
    try {
      const names = new Set();
      for (const key of localKeys()) {
        let name = '';
        if (key.startsWith('blueeel.place.')) {
          name = key.slice('blueeel.place.'.length);
        } else if (key.startsWith('blueeel.progress.')) {
          const rest = key.slice('blueeel.progress.'.length);
          const dot = rest.indexOf('.');
          if (dot < 0) continue;
          name = rest.slice(dot + 1).split('#')[0];
        }
        if (name && !name.startsWith(sessionPrefix)) names.add(name);
      }
      return JSON.stringify([...names].sort());
    } catch (e) { return '[]'; }
  },

  /** Copies `from`'s practice to `to`, never over a key `to` has; returns how many (`carry_over.rs`). */
  'carry.copy'(from, to) {
    let copied = 0;
    try {
      const target = (key) => {
        if (key === 'blueeel.place.' + from) return 'blueeel.place.' + to;
        for (const prefix of ['blueeel.progress.', 'blueeel.mode.']) {
          if (!key.startsWith(prefix)) continue;
          const rest = key.slice(prefix.length);
          const dot = rest.indexOf('.');
          if (dot < 0) continue;
          const what = rest.slice(0, dot);
          const who = rest.slice(dot + 1);
          if (who === from) return prefix + what + '.' + to;
          if (prefix === 'blueeel.progress.' && who.startsWith(from + '#')) return prefix + what + '.' + to + who.slice(from.length);
        }
        return null;
      };
      const pairs = [];
      for (const key of localKeys()) {
        const next = target(key);
        if (next) pairs.push([key, next]);
      }
      for (const [key, next] of pairs) {
        if (localStorage.getItem(next) !== null) continue;
        localStorage.setItem(next, localStorage.getItem(key));
        copied++;
      }
    } catch (e) {}
    return String(copied);
  },

  /** Removes every key of `learner`'s, and the saved name when it is theirs; returns how many (`forget.rs`). */
  'forget.learner'(learner, currentKey) {
    let removed = 0;
    try {
      const mine = (key) => {
        if (['blueeel.place.', 'blueeel.share.', 'blueeel.session_choices.'].some((prefix) => key === prefix + learner)) return true;
        for (const prefix of ['blueeel.progress.', 'blueeel.mode.']) {
          if (!key.startsWith(prefix)) continue;
          const rest = key.slice(prefix.length);
          const dot = rest.indexOf('.');
          if (dot < 0) continue;
          const who = rest.slice(dot + 1);
          if (who === learner || (prefix === 'blueeel.progress.' && who.startsWith(learner + '#'))) return true;
        }
        return false;
      };
      const keys = localKeys().filter(mine);
      if (localStorage.getItem(currentKey) === learner) keys.push(currentKey);
      for (const key of keys) { localStorage.removeItem(key); removed++; }
    } catch (e) {}
    return String(removed);
  },

  /** The names of the learners this device keeps anything for, the current one first, as JSON (`setup.rs`). */
  'setup.knownLearners'(currentKey) {
    try {
      const names = [localStorage.getItem(currentKey) || ''];
      for (const key of localKeys()) {
        const m = key.match(/^blueeel\.(?:progress|mode)\.[^.]+\.([^#]+)/) || key.match(/^blueeel\.place\.(.+)$/);
        if (m) names.push(m[1]);
      }
      return JSON.stringify(names);
    } catch (e) { return '[]'; }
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

  // The API Worker and Auth0 (`learner_session.rs`).

  /** Calls `url` with `method`, the bearer `token` (if any) and the JSON `body` (if any). Returns `{status, body}`. */
  'api.call'(url, method, token, body) {
    const headers = { 'content-type': 'application/json' };
    if (token !== null) headers.authorization = 'Bearer ' + token;
    return send(url, { method, headers, body });
  },

  /**
   * Reads the stored session and, on the page load that comes back from
   * Auth0, swaps the code for a token (PKCE) and takes the code out of the
   * address. Returns a `Boot` as JSON. Sends nothing unless this tab
   * started a sign-in. When it didn't finish, `ended` says how, as
   * `auth_sdk` reads it (`wire::sign_in::Ended`); Rust picks the words.
   */
  async 'session.boot'(keys, debug, tokenUrl, client) {
    const out = { stored: null, token: null, id_token: null, ended: null, dev: false, back: null, reloaded: false };
    try { out.stored = JSON.parse(localStorage.getItem(keys.store) || 'null'); } catch (e) {}
    if (debug) { try { out.dev = localStorage.getItem(keys.dev) === 'on'; } catch (e) {} }
    let pending = null;
    let was = false;
    try { pending = JSON.parse(sessionStorage.getItem(keys.pending) || 'null'); sessionStorage.removeItem(keys.pending); } catch (e) {}
    try { was = sessionStorage.getItem(keys.signedIn) === '1'; sessionStorage.removeItem(keys.signedIn); } catch (e) {}
    const params = new URLSearchParams(location.search);
    const state = params.get('state');
    const code = params.get('code');
    const error = params.get('error');
    if (state && (pending || code || error)) {
      const description = params.get('error_description') || '';
      out.back = pending && typeof pending.back === 'string' ? pending.back : null;
      for (const k of ['code', 'state', 'error', 'error_description']) params.delete(k);
      const rest = params.toString();
      history.replaceState(null, '', location.pathname + (rest ? '?' + rest : '') + location.hash);
      if (!pending || state !== pending.state) out.ended = { elsewhere: true };
      else if (error) out.ended = { code: error, description };
      else if (code) {
        let response = null;
        try {
          response = await fetch(tokenUrl, {
            method: 'POST',
            headers: { 'content-type': 'application/json' },
            body: JSON.stringify({ grant_type: 'authorization_code', client_id: client, code_verifier: pending.verifier, code, redirect_uri: location.origin + '/' }),
            credentials: 'omit',
            referrerPolicy: 'no-referrer',
          });
        } catch (e) { out.ended = { threw: true }; }
        if (response) {
          let body = null;
          try { body = await response.json(); } catch (e) {}
          if (response.ok && body && typeof body.access_token === 'string') {
            out.token = body.access_token;
            out.id_token = typeof body.id_token === 'string' ? body.id_token : null;
          } else {
            const text = (value, otherwise) => (typeof value === 'string' ? value : otherwise);
            out.ended = { code: text(body && body.error, 'http_' + response.status), description: text(body && body.error_description, '') };
          }
        }
      }
    }
    if (out.token) { try { sessionStorage.setItem(keys.signedIn, '1'); } catch (e) {} }
    else out.reloaded = was && !pending;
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
   * Forgets the session and signs out at Auth0, which sends the browser
   * back to this site's start. The browser may keep the page it leaves in
   * memory, the adult's token and screens included, and bring it back with
   * the Back button: that page is hidden as it leaves and reloads, signed
   * out, if it ever comes back.
   */
  'session.signOut'(keys, logoutBase) {
    try {
      localStorage.removeItem(keys.store);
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
