// Shows a newer injury report than the one this page was built with, when
// the live Worker has one (GET /api/injuries, live/src/injuries.rs): it
// reads nflverse every morning in season, and the site is only built when it
// deploys (docs/injuries-json.md, "Every morning"). A file of the site's
// own, so the CSP's script-src 'self' allows it. The page reads without it.
(function () {
  var script = document.currentScript;
  var built = (script && script.getAttribute("data-built-at")) || "";
  function show(fresh) {
    // Both times are RFC 3339 UTC to the second, so they sort as text.
    if (!fresh || !(fresh.built_at > built)) return;
    var main = document.querySelector("main");
    // Never takes the page from under someone using it with a keyboard.
    if (!main || main.contains(document.activeElement)) return;
    var open = [].map.call(main.querySelectorAll("details[open] span[id]"), function (team) {
      return team.id;
    });
    var asked = decodeURIComponent(window.location.hash.slice(1));
    var had = asked && document.getElementById(asked);
    main.innerHTML = fresh.body;
    document.title = fresh.title + " · Bear Down";
    open.forEach(function (id) {
      var team = document.getElementById(id);
      var game = team && team.closest("details");
      if (game) game.open = true;
    });
    // A game the built page didn't have: /pages.js opens it.
    if (asked && !had) window.dispatchEvent(new Event("hashchange"));
  }
  if (!window.fetch) return;
  window
    .fetch("/api/injuries")
    .then(function (answer) {
      return answer.status === 200 ? answer.json() : null;
    })
    .then(show)
    .catch(function () {
      // No answer: the page stays as it was built.
    });
})();
