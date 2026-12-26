// Shows each static-page note marked data-stale-after (an RFC 3339 time)
// once the fan's clock passes it: "not updated since" on /standings
// (decision 0018, rule 1). A file of the site's own, so the CSP's
// script-src 'self' allows it. The page reads without it: a page built
// after the time shows the note from the start. /newer.js says "newer" when
// it has put newer content, with its own note, on the page.
(function () {
  function show() {
    var now = Date.now();
    var notes = document.querySelectorAll("[data-stale-after]");
    for (var i = 0; i < notes.length; i++) {
      var after = Date.parse(notes[i].getAttribute("data-stale-after"));
      if (!isNaN(after) && now >= after) notes[i].hidden = false;
    }
  }
  window.addEventListener("newer", show);
  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", show);
  } else {
    show();
  }
})();
