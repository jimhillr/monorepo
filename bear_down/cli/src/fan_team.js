// Keeps the fan's team on the static pages (decision 0021, part 1): a page
// opened as /standings?team=DET points its links, and its week bar's, at the
// Lions again. The team is only ever in the address: nothing is stored or
// sent, and with script off the links stay the plain ones. The menu follows
// the same rules as `Place::href_in` (core/src/nav.rs; a test in chrome.rs
// keeps TEAMS and the addresses in step), and keeps the picked week the page
// wrote into it. Links in the page's own text keep what they point at and
// only gain the team.
(function () {
  var TEAMS = "ARI ATL BAL BUF CAR CHI CIN CLE DAL DEN DET GB HOU IND JAX KC LV LAC LA MIA MIN NE NO NYG NYJ PHI PIT SF SEA TB TEN WAS";
  var asked = /[?&]team=([a-z]+)(&|$)/i.exec(window.location.search);
  var team = asked && asked[1].toUpperCase();
  if (TEAMS.split(" ").indexOf(team) < 0) return;
  function keep(href, inMenu) {
    var parts = href.split("#");
    var path = parts[0].split("?")[0];
    var hash = parts[1] ? "#" + parts[1] : "";
    var week = /[?&]week=([^&]+)/.exec(parts[0]);
    var query = week ? ["week=" + week[1]] : [];
    // A file, such as /rooting.json, or another site.
    if (path.indexOf("//") === 0 || path.indexOf(".") >= 0) return href;
    if (path === "/" || path.indexOf("/teams/") === 0) {
      // The picks: a page of the team's own, or the front page for the Bears.
      path = team === "CHI" ? "/" : "/teams/" + team;
      if (team === "CHI") query.unshift("team=CHI");
    } else if (inMenu && path.indexOf("/stats") === 0) {
      var own = /\/\d{4}-\d{2}$/.exec(path);
      path = "/stats/" + team + (own ? own[0] : "");
    } else if (inMenu && path.indexOf("/matchups") === 0) {
      path = "/matchups/" + team;
    } else {
      if (inMenu && path.indexOf("/injuries") === 0) hash = "#" + team.toLowerCase();
      query.unshift("team=" + team);
    }
    return path + (query.length ? "?" + query.join("&") : "") + hash;
  }
  function keepAll() {
    // The pill links the picks of the team a stats page is about, which may
    // not be the fan's.
    document.querySelectorAll('a[href^="/"]:not(.team-pill)').forEach(function (link) {
      link.setAttribute("href", keep(link.getAttribute("href"), !!link.closest(".site-nav")));
    });
    document.querySelectorAll("select.week-picker option").forEach(function (option) {
      option.value = keep(option.value, false);
    });
  }
  document.addEventListener("DOMContentLoaded", keepAll);
  // /newer.js put newer content on the page.
  window.addEventListener("newer", keepAll);
})();
