// PostHog session replay for the cookbook's production site (decision 0001,
// standards/docs/plans/2026-11-deploy-feedback.md, Phase 4).
//
// The app adds this file only after the visitor agrees to session replay, and
// never on a page load that holds or is about to hold a sign-in token
// (src/replay.rs). It is served from 'self' so the CSP needs no
// 'unsafe-inline'. It checks the visitor's answer again, and loads PostHog
// only on the production host, never on previews or localhost, never for our
// own synthetic traffic (the jimhillr-evals user agent, or a browser driven
// by automation) and never when the visitor asks not to be tracked. When the
// visitor takes the answer back, here or in another tab, it stops PostHog and
// removes what it kept.
//
// The project token (phc_) is PostHog's public, ingest-only key: it ships in
// every page by design, so it is config here, not a secret. Personal keys
// (phx_) are secrets and never go in this file (.gitleaks.toml flags them).
(function () {
  "use strict";

  // The project token, from PostHog > Settings > Project > General.
  var PROJECT = "phc_CraDKPCKB7kBc3WiwDhDCfj3S5nD8vha3xtDBVQzS8Ak";
  // US Cloud. For EU, use https://eu.i.posthog.com and
  // https://eu-assets.i.posthog.com, here and in _headers and src/main.rs.
  var API_HOST = "https://us.i.posthog.com";
  var ASSETS_HOST = "https://us-assets.i.posthog.com";
  var PRODUCTION_HOST = "cookbook.jimhillr.com";
  // Where the design system's consent banner keeps the visitor's answer, and
  // the event the app sends when it changes (src/replay.rs).
  var ANSWER_NAME = "jimhillr.consent.v1";
  var ANSWERED_EVENT = "cookbook:consent";

  // Whether the saved answer agrees to replay. The app has already checked
  // that it is current; anything unreadable is a no.
  function agreed() {
    try {
      var answer = JSON.parse(window.localStorage.getItem(ANSWER_NAME));
      return answer.granted.indexOf("replay") >= 0;
    } catch (e) {
      return false;
    }
  }

  if (!agreed()) return;

  if (window.location.hostname !== PRODUCTION_HOST) return;
  if (/jimhillr-evals/i.test(navigator.userAgent) || navigator.webdriver) return;
  if (
    navigator.doNotTrack === "1" ||
    window.doNotTrack === "1" ||
    navigator.globalPrivacyControl === true
  ) {
    return;
  }

  // No third-party script beside a token (standards decision 0044, item 4).
  // The app keeps this file off those page loads; this is a second guard, for
  // an address that still shows it.
  var query = new URLSearchParams(window.location.search);
  if (query.has("code") || query.has("state") || query.has("error")) return;
  if (/^\/curators(\/|$)/.test(window.location.pathname)) return;

  // A second guard: drops the Auth0 sign-in code and state from captured URLs,
  // should one ever reach a page that PostHog runs on.
  function redactUrl(value) {
    if (typeof value !== "string" || value.indexOf("?") < 0) return value;
    try {
      var url = new URL(value);
      url.searchParams.delete("code");
      url.searchParams.delete("state");
      return url.toString();
    } catch (e) {
      return value;
    }
  }

  var options = {
    api_host: API_HOST,
    person_profiles: "identified_only",
    persistence: "localStorage",
    capture_pageview: "history_change",
    capture_pageleave: true,
    capture_dead_clicks: true,
    capture_exceptions: true,
    respect_dnt: true,
    disable_surveys: true,
    enable_recording_console_log: true,
    capture_performance: { network_timing: true, web_vitals: false },
    session_recording: {
      maskAllInputs: true,
      // Replay also leaves out any element with the ph-no-capture class,
      // which design_system puts on the signed-in account menu so a
      // reader's name or email is never recorded.
      maskTextSelector: "[data-ph-mask]",
      recordHeaders: false,
      recordBody: false,
    },
    before_send: function (event) {
      if (event && event.properties) {
        event.properties.$current_url = redactUrl(event.properties.$current_url);
        event.properties.$referrer = redactUrl(event.properties.$referrer);
      }
      return event;
    },
  };

  // Stops for the rest of this page load: no recording, no events, nothing
  // kept. PostHog's own opt-out would keep a key of its own to remember it.
  var stopped = false;
  function stop() {
    if (stopped) return;
    stopped = true;
    var posthog = window.posthog;
    if (posthog && posthog.__loaded) {
      posthog.stopSessionRecording();
      posthog.set_config({
        autocapture: false,
        capture_pageview: false,
        capture_pageleave: false,
        capture_dead_clicks: false,
        capture_exceptions: false,
        capture_performance: false,
        disable_session_recording: true,
        disable_persistence: true,
        before_send: function () {
          return null;
        },
      });
    }
    [window.localStorage, window.sessionStorage].forEach(function (storage) {
      Object.keys(storage).forEach(function (key) {
        if (key.indexOf("ph_" + PROJECT) === 0) storage.removeItem(key);
      });
    });
  }
  function stopUnlessAgreed() {
    if (!agreed()) stop();
  }
  window.addEventListener(ANSWERED_EVENT, stopUnlessAgreed);
  // Another tab changed the answer, or cleared the site's data.
  window.addEventListener("storage", stopUnlessAgreed);

  var script = document.createElement("script");
  script.src = ASSETS_HOST + "/static/array.js";
  script.async = true;
  script.crossOrigin = "anonymous";
  script.onload = function () {
    if (stopped) return;
    if (window.posthog && typeof window.posthog.init === "function") {
      window.posthog.init(PROJECT, options);
    }
  };
  document.head.appendChild(script);
})();
