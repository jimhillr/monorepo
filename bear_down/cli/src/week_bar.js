// The week bar on the static pages (BEAR-025, static_weeks.rs). Its arrows
// are links and work without this; the picker needs it. An older link's
// /standings?week=2026-15 opens that week's own page. Runs after
// fan_team.js, which puts the fan's team into the bar's addresses.
(function () {
  function start() {
    var picker = document.querySelector("select.week-picker");
    if (!picker) return;
    // The injuries page stays on the team's game from week to week.
    if (window.location.hash) {
      picker.parentNode.querySelectorAll("a.week-step").forEach(function (link) {
        link.setAttribute("href", link.getAttribute("href").split("#")[0] + window.location.hash);
      });
    }
    var asked = /[?&]week=(\d{4})-(\d{1,2})(&|$)/.exec(window.location.search);
    var week = asked && asked[1] + "-" + ("0" + asked[2]).slice(-2);
    var there = week && picker.querySelector('option[data-week="' + week + '"]');
    if (there) {
      window.location.replace(there.value + window.location.hash);
      return;
    }
    picker.disabled = false;
  }
  // The page's own week again, after Back to a page the browser kept.
  window.addEventListener("pageshow", function (event) {
    var picker = event.persisted && document.querySelector("select.week-picker");
    var own = picker && picker.querySelector("option[selected]");
    if (own) picker.value = own.value;
  });
  document.addEventListener("change", function (event) {
    if (event.target.matches("select.week-picker")) {
      window.location.assign(event.target.value + window.location.hash);
    }
  });
  document.addEventListener("DOMContentLoaded", start);
  // /newer.js put a newer bar on the page.
  window.addEventListener("newer", start);
})();
