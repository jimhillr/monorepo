
// Keeps the fan's team on the static pages (decision 0021, part 1): a page
// opened as /standings?team=DET points its links at the Lions again. The
// team is only ever in the address: nothing is stored or sent, and with
// script off the links stay the plain ones. The menu follows the same rules
// as `Place::href` (core/src/nav.rs; a test in chrome.rs keeps TEAMS and
// the addresses in step). Links in the page's own text keep what they point
// at and only gain the team.
(function () {
  var TEAMS = "ARI ATL BAL BUF CAR CHI CIN CLE DAL DEN DET GB HOU IND JAX KC LV LAC LA MIA MIN NE NO NYG NYJ PHI PIT SF SEA TB TEN WAS";
  var asked = /[?&]team=([a-z]+)(&|$)/i.exec(window.location.search);
  var team = asked && asked[1].toUpperCase();
  if (!team || TEAMS.split(" ").indexOf(team) < 0) return;
  function keep(link) {
    var parts = link.getAttribute("href").split("#");
    var path = parts[0].split("?")[0];
    var hash = parts[1] ? "#" + parts[1] : "";
    // A file, such as /rooting.json, or another site.
    if (path.indexOf("//") === 0 || path.indexOf(".") >= 0) return;
    // The picks: a page of the team's own, or the front page for the Bears.
    if (path === "/" || path.indexOf("/teams/") === 0) {
      link.setAttribute("href", team === "CHI" ? "/?team=CHI" : "/teams/" + team);
      return;
    }
    if (link.closest(".site-nav")) {
      if (path.indexOf("/stats") === 0) {
        link.setAttribute("href", "/stats/" + team);
        return;
      }
      if (path === "/injuries") hash = "#" + team.toLowerCase();
    }
    link.setAttribute("href", path + "?team=" + team + hash);
  }
  document.addEventListener("DOMContentLoaded", function () {
    // The pill links the picks of the team a stats page is about, which may
    // not be the fan's.
    var links = document.querySelectorAll('a[href^="/"]:not(.team-pill)');
    for (var i = 0; i < links.length; i++) keep(links[i]);
  });
})();
