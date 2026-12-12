// WEB-306: index.html's first paint (see the comment there). Each route is a
// copy of index.html: keep the part for this page (the practice pages share
// one), and only the header elsewhere. A file, not an inline script, so the
// Content Security Policy needs no script-src 'unsafe-inline'
// (../../../blue_eel_cloudflare/_headers).
(function () {
  var path = location.pathname.replace(/\.html$/, "").replace(/\/index$/, "/");
  var keep = path === "/" ? "first-paint-home" : /^\/(letter|word|capital)$/.test(path) ? "first-paint-practice" : "";
  ["first-paint-home", "first-paint-practice"].forEach(function (id) {
    if (id !== keep) document.getElementById(id).remove();
  });
  // Gone from the page, not just hidden, once the app draws (one h1,
  // one Begin), before the browser paints the app's first frame.
  var main = document.getElementById("main");
  new MutationObserver(function (_, observer) {
    observer.disconnect();
    var copy = document.getElementById("first-paint");
    if (copy) copy.remove();
  }).observe(main, { childList: true });
})();
