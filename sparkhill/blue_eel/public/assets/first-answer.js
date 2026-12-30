// Who just signed in, asked for before the app has downloaded (PERF-304,
// SPRK-013). The app is half a megabyte, 4 seconds on a weak phone; this file
// is small and runs as the page opens. On the load that comes back from
// Auth0 it swaps the code for a token (PKCE), asks our API who that is, and
// names them in the page the deploy built. The app takes both answers over
// from window.blueEelFirst (src/device.js), so nothing is asked twice.
//
// It sends nothing unless this tab started a sign-in, asks for nothing about
// a learner, and keeps neither token anywhere but in memory until the app
// takes it. A device with a learner's session running shows nothing of an
// adult's here: the app decides who may see what (src/learner_session.rs,
// whose tests also check that the names below are the app's own).
(function () {
  if (window.blueEelFirst) return;
  var TOKEN = 'https://account.jimhillr.com/oauth/token';
  var CLIENT = 'n9xLJ1kQfqMVt7KJknTYv0FfMRf67qfE';
  // Our API is the site's own host with api. before it, read from the page's
  // head just above this script. 404.html has no such link, and no sign-in
  // comes back there.
  var site = document.querySelector('link[rel="canonical"]');
  var API = site && 'https://api.' + new URL(site.href).host;
  var ME = API + '/api/me';
  var SESSION = 'blueeel.learner_session';
  var PENDING = 'blueeel.guardian_sign_in';
  var SIGNED_IN = 'blueeel.signed_in';
  var ROLE = 'blueeel.role';

  function kept(area, key) {
    try { return window[area].getItem(key); } catch (e) { return null; }
  }

  // The same, once: it is removed.
  function take(key) {
    var value = kept('sessionStorage', key);
    try { sessionStorage.removeItem(key); } catch (e) {}
    return value;
  }

  // Both bodies are of a kind a browser sends at once. As JSON, or with the
  // token in a header, it would first ask the server for permission, which is
  // another trip.
  function post(url, body) {
    return fetch(url, { method: 'POST', body: body, credentials: 'omit', referrerPolicy: 'no-referrer', priority: 'high' });
  }

  // Swaps the code for tokens. When it didn't finish, `ended` says how, as
  // `auth_sdk` reads it (`wire::sign_in::Ended`); Rust picks the words.
  async function swap(out, code, verifier) {
    var response;
    try {
      response = await post(TOKEN, new URLSearchParams({ grant_type: 'authorization_code', client_id: CLIENT, code_verifier: verifier, code: code, redirect_uri: location.origin + '/' }));
    } catch (e) {
      out.ended = { threw: true };
      return;
    }
    var body = null;
    try { body = await response.json(); } catch (e) {}
    if (response.ok && body && typeof body.access_token === 'string') {
      out.token = body.access_token;
      out.id_token = typeof body.id_token === 'string' ? body.id_token : null;
      return;
    }
    var text = function (value, otherwise) { return typeof value === 'string' ? value : otherwise; };
    out.ended = { code: text(body && body.error, 'http_' + response.status), description: text(body && body.error_description, '') };
  }

  // Whom the header's chip names, as src/actor.rs picks: the role last picked
  // on this device if the account holds it, or else its first.
  function chip(account) {
    var email = (account.email || '').trim();
    var holds = function (role) { return account.roles.includes(role); };
    var open = [];
    if (holds('admin')) open.push(['Admin', email]);
    else if (holds('expert')) open.push(['Expert', email]);
    if (holds('guardian')) open.push(['Guardian', 'Grown-up']);
    if (holds('educator')) open.push(['Educator', email]);
    if (!open.length) open.push(['Signed in', email]);
    var picked = kept('localStorage', ROLE);
    var actor = open.find(function (a) { return a[0] === picked; }) || open[0];
    return { role: actor[0], name: actor[1] || actor[0] };
  }

  // Names them in the built page, while the app has drawn nothing. A persona
  // may open as a learner, and a deleted account opens nothing: both are
  // left to the app.
  function paint(answer) {
    var copy = document.querySelector('#first-paint .shell');
    if (!copy || answer.status !== 200 || document.getElementById('main').hasChildNodes()) return;
    var account = JSON.parse(answer.body);
    if (!account.sub || account.persona) return;
    var who = chip(account);
    copy.querySelector('.actor-role').textContent = who.role;
    copy.querySelector('.actor-name').textContent = who.name;
    copy.querySelector('.actor-circle').textContent = Array.from(who.name)[0].toUpperCase();
    var words = document.createElement('p');
    words.className = 'signing-in';
    words.setAttribute('role', 'status');
    words.textContent = "You're signed in. Opening your page…";
    copy.querySelector('.app-main').replaceChildren(words);
    document.documentElement.setAttribute('data-signed-in', '');
    performance.mark('first-answer');
  }

  function parsed() {
    return new Promise(function (done) {
      if (document.readyState !== 'loading') done();
      else document.addEventListener('DOMContentLoaded', done);
    });
  }

  // Never rejects, as the app's own call: status -1 when it failed.
  async function ask(token) {
    var answer;
    try {
      var response = await post(ME, token);
      answer = { status: response.status, body: await response.text() };
    } catch (e) {
      return { status: -1, body: '' };
    }
    parsed().then(function () { return paint(answer); }).catch(function () {});
    return answer;
  }

  // What the app takes over: `boot`, a `Boot` less what Rust adds
  // (src/kept.rs), with the address it leaves; and `me`, the question asked
  // with its token.
  var first = (window.blueEelFirst = { boot: null, me: null });

  async function boot() {
    var out = { token: null, id_token: null, ended: null, back: null, reloaded: false, address: null };
    var pending = null;
    try { pending = JSON.parse(take(PENDING) || 'null'); } catch (e) {}
    var was = take(SIGNED_IN) === '1';
    var params = new URLSearchParams(location.search);
    var state = params.get('state');
    var code = params.get('code');
    var error = params.get('error');
    if (state && (pending || code || error)) {
      out.back = pending && typeof pending.back === 'string' ? pending.back : null;
      var description = params.get('error_description') || '';
      ['code', 'state', 'error', 'error_description'].forEach(function (k) { params.delete(k); });
      var rest = params.toString();
      out.address = location.pathname + (rest ? '?' + rest : '') + location.hash;
      // Reloaded before the app took the code out of the address: it is
      // spent, and the reload signed them out.
      if (!pending && was) out.reloaded = true;
      else if (!pending || state !== pending.state) out.ended = { elsewhere: true };
      else if (error) out.ended = { code: error, description: description };
      else if (code) {
        var adult = API && !kept('localStorage', SESSION);
        if (adult) {
          var link = document.createElement('link');
          link.rel = 'preconnect';
          link.href = API;
          link.crossOrigin = 'anonymous';
          document.head.append(link);
        }
        await swap(out, code, pending.verifier);
        if (out.token && adult) first.me = { url: ME, token: out.token, answer: ask(out.token) };
      }
    }
    if (out.token) { try { sessionStorage.setItem(SIGNED_IN, '1'); } catch (e) {} }
    else out.reloaded = was && !pending;
    return out;
  }
  first.boot = boot();
})();
