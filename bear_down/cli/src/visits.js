
// Tells Bear Down's own server that a static page opened, by the app's rules
// (decision 0023, web/src/visits.rs): one yes or no a load, whether it starts
// a visit, and nothing kept in the browser. Nothing is sent under Do Not
// Track, Global Privacy Control or a saved no to measurement. Tests in
// chrome.rs keep the constants in step with the app's; what leaves the
// browser is web/tests/visits.spec.ts.
(function () {
  var key = "jimhillr.consent.v1";
  var CONSENT_HASH = "a03850e26af552b1";
  var DAY_MS = 24 * 60 * 60 * 1000;
  var YES_DAYS = 365;
  var REFUSAL_DAYS = 183;
  var AWAY_MS = 30 * 60 * 1000;

  // A saved answer that leaves measurement out. No answer, or one that no
  // longer holds, is not a no.
  function refused() {
    var saved;
    try {
      saved = JSON.parse(window.localStorage.getItem(key));
    } catch (e) {
      return false;
    }
    if (!saved || saved.hash !== CONSENT_HASH) return false;
    var granted = saved.granted || [];
    var age = Date.now() - saved.at;
    var holds = age >= 0 && age < (granted.length ? YES_DAYS : REFUSAL_DAYS) * DAY_MS;
    return holds && granted.indexOf("measurement") < 0;
  }

  function signalsNo() {
    return navigator.doNotTrack === "1" || window.doNotTrack === "1" || navigator.globalPrivacyControl === true;
  }

  // The old pages.dev address and previews have no server behind /api/.
  var served = !/(^|\.)pages\.dev$/.test(window.location.hostname);

  function send(starts) {
    if (!served || !window.fetch || signalsNo() || refused()) return;
    fetch("/api/visit", {
      method: "POST",
      mode: "cors",
      credentials: "omit",
      redirect: "error",
      keepalive: true,
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ starts: starts }),
    }).catch(function () {});
  }

  // From outside the site or from nowhere, and not a reload or the back button.
  function startsVisit() {
    var origin = window.location.origin;
    var from = document.referrer;
    if (from === origin || from.indexOf(origin + "/") === 0) return false;
    var entry = window.performance && performance.getEntriesByType && performance.getEntriesByType("navigation")[0];
    var kind = entry && entry.type;
    return kind !== "reload" && kind !== "back_forward";
  }

  send(startsVisit());
  var hiddenAt = null;
  document.addEventListener("visibilitychange", function () {
    if (document.hidden) {
      hiddenAt = Date.now();
      return;
    }
    if (hiddenAt !== null && Date.now() - hiddenAt >= AWAY_MS) send(true);
    hiddenAt = null;
  });
})();
