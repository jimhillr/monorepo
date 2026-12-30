// WEB-306: index.html's first paint (see the comment there), the page
// release prerendered into #first-paint (src/prerender.rs). A file, not an
// inline script, so the Content Security Policy needs no script-src
// 'unsafe-inline' (../../../blue_eel_cloudflare/_headers).
(function () {
  // The way back from Practice settings, for a tap on this page's own link
  // before the app has started (src/way_back.rs).
  if (["/", "/letter", "/word", "/capital"].includes(location.pathname)) {
    try { sessionStorage.setItem("blueeel.last_practice", location.pathname); } catch (e) {}
  }

  // Back from signing in, the prerendered home page would say Sign in again
  // until the app has loaded: app.css shows that it is finishing instead.
  // The app asks the same of the address (src/query_history.rs, CameBack).
  var query = new URLSearchParams(location.search);
  if (query.has("state") && (query.has("code") || query.has("error"))) {
    document.documentElement.setAttribute("data-finishing-sign-in", "");
  }

  // Gone from the page, not just hidden, once the app draws (one h1,
  // one Begin), before the browser paints the app's first frame. Once
  // first-answer.js has named who signed in there, it stays over the app's
  // "Signing you in…" (app.css) until the app has taken the answer over.
  var main = document.getElementById("main");
  var root = document.documentElement;
  new MutationObserver(function (_, observer) {
    if (root.hasAttribute("data-signed-in") && main.querySelector(".signing-in")) return;
    observer.disconnect();
    root.removeAttribute("data-signed-in");
    var copy = document.getElementById("first-paint");
    if (copy) copy.remove();
  }).observe(main, { childList: true, subtree: true });
})();
