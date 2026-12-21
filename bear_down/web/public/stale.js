// Shows each static-page note marked data-stale-after (an RFC 3339 time)
// once the fan's clock passes it: "not updated since" on /standings
// (decision 0018, rule 1). A file of the site's own, so the CSP's
// script-src 'self' allows it. The page reads without it: a page built
// after the time shows the note from the start.
(function () {
  function show() {
    var now = Date.now();
    var notes = document.querySelectorAll("[data-stale-after]");
    for (var i = 0; i < notes.length; i++) {
      var after = Date.parse(notes[i].getAttribute("data-stale-after"));
      if (!isNaN(after) && now >= after) notes[i].hidden = false;
    }
  }
  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", show);
  } else {
    show();
  }
})();
