// Shows newer content than this page was built with, when the live Worker
// has some: the injuries page's reports (GET /api/injuries,
// live/src/injuries.rs), the standings (GET /api/standings,
// live/src/standings.rs) and the stats and matchups pages (GET
// /api/stats/CHI and the like, live/src/pages.rs). The site is only built
// when it deploys; the Worker reads nflverse every morning in season and
// after each final. The script's data-from names the address and
// data-built-at the page's own time. A file of the site's own, so the CSP's
// script-src 'self' allows it. The page reads without it.
//
// The answer has the week bar (BEAR-025) last, since the Worker takes only a
// body that starts with its heading; here it goes on top. A page for a week
// still to come keeps its own bar, and its note on what these are.
(function () {
  var script = document.currentScript;
  var from = script && script.getAttribute("data-from");
  var built = (script && script.getAttribute("data-built-at")) || "";
  function show(fresh) {
    // Both times are RFC 3339 UTC to the second, so they sort as text.
    if (!fresh || !(fresh.built_at > built)) return;
    var main = document.querySelector("main");
    // Never takes the page from under someone using it with a keyboard.
    if (!main || main.contains(document.activeElement)) return;
    var open = [].map.call(main.querySelectorAll("details[open][id], details[open] span[id]"), function (team) {
      return team.id;
    });
    var asked = decodeURIComponent(window.location.hash.slice(1));
    var had = asked && document.getElementById(asked);
    var next = document.createElement("div");
    next.innerHTML = fresh.body;
    var note = main.querySelector(".week-note");
    var bar = next.querySelector(".week-bar");
    // The address of the week that was being played stays about that week
    // once the next one has begun.
    var own = /\/(\d{4}-\d{2})$/.exec(window.location.pathname);
    if (own && !note && bar && !bar.querySelector('[selected][data-week="' + own[1] + '"]')) return;
    if (bar) bar.remove();
    if (note || !bar) bar = main.querySelector(".week-bar");
    main.innerHTML = "";
    [bar, note].concat([].slice.call(next.childNodes)).forEach(function (part) {
      if (part) main.appendChild(part);
    });
    document.title = fresh.title + " · Bear Down";
    open.forEach(function (id) {
      var team = document.getElementById(id);
      var game = team && team.closest("details");
      if (game) game.open = true;
    });
    // A game the built page didn't have: /pages.js opens it.
    if (asked && !had) window.dispatchEvent(new Event("hashchange"));
    // The new content's own "not updated since" note: /stale.js.
    window.dispatchEvent(new Event("newer"));
  }
  if (!window.fetch || !from) return;
  window
    .fetch(from)
    .then(function (answer) {
      return answer.status === 200 ? answer.json() : null;
    })
    .then(show)
    .catch(function () {
      // No answer: the page stays as it was built.
    });
})();
