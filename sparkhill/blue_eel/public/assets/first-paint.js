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

  // Gone from the page, not just hidden, once the app draws (one h1,
  // one Begin), before the browser paints the app's first frame.
  var main = document.getElementById("main");
  new MutationObserver(function (_, observer) {
    observer.disconnect();
    var copy = document.getElementById("first-paint");
    if (copy) copy.remove();
  }).observe(main, { childList: true });
})();
