// The first live score, before the app has downloaded (BEAR-015, PERF-304).
// The app is about half a megabyte, 4 seconds on a weak phone; this file is
// a few kilobytes and asks as soon as it runs. It asks our own API once,
// POST /v1/live/first (live/src/first.rs), and writes the scores into the
// page the deploy built. The app takes over the answer from
// window.bearDownFirst (web/src/early.rs), so nothing is asked twice.
//
// Nothing comes first: no telemetry, no app, no other request, and no visitor
// check (cost decision 0007). A browser with no pass for the network it is on
// gets this one answer without, and the app runs the check once it is up. Only
// an address that has had its few such answers (live/src/clients.rs) is
// refused, and then the check starts here while a game is on.
// The path, keys and limits match web/src/live.rs, which a test checks.
(function () {
  var PATH = "/v1/live/first";
  var CHECK = "https://challenges.cloudflare.com/turnstile/v0/api.js?render=explicit";
  var SITEKEY = "0x4AAAAAAGuA2jodMc4VC_w8";
  var PASSES = "bear_down.pass";
  var KEPT = "bear_down.scores";
  var MOST_PASSES = 3;
  var MARGIN_SECONDS = 60;
  var ANSWER_MS = 10000;
  var CHECK_MS = 30000;
  var DELAYED_SECONDS = 30;
  var GAME_MS = 4 * 3600 * 1000;

  // The site and our API, from the page's own head, just above this script.
  var site = document.querySelector('link[rel="canonical"]');
  var api = document.querySelector('link[rel="preconnect"][crossorigin]');
  if (!site || !api || !window.fetch) return;
  if (window.location.origin !== new URL(site.href).origin) return;
  // The app asks for nothing on a page no one sees, or offline.
  if (document.hidden || !navigator.onLine) return;

  function read(storage, key) {
    try {
      return JSON.parse(window[storage].getItem(key) || "null");
    } catch (e) {
      return null;
    }
  }

  // The passes this browser keeps that are still good, one for each network
  // it was on (an older page kept one alone).
  function passes() {
    var now = Date.now() / 1000;
    return [].concat(read("localStorage", PASSES) || []).filter(function (p) {
      return p && typeof p.pass === "string" && now + MARGIN_SECONDS < p.expires_at;
    });
  }

  function keep(pass) {
    var others = passes().filter(function (p) {
      return p.pass !== pass.pass;
    });
    try {
      var all = [pass].concat(others).slice(0, MOST_PASSES);
      window.localStorage.setItem(PASSES, JSON.stringify(all));
    } catch (e) {
      // No storage: the app has the pass from the answer.
    }
  }

  function parsed() {
    return new Promise(function (resolve) {
      if (document.readyState !== "loading") resolve();
      else document.addEventListener("DOMContentLoaded", resolve);
    });
  }

  function ago(seconds) {
    if (seconds < 5) return "just now";
    return seconds + " seconds ago";
  }

  // Writes the scores into the built page's cards, as the app will. Scores
  // the app would call Delayed are left to it.
  function paint(cards, scores) {
    var page = document.getElementById("prerender");
    if (!page || !cards) return;
    var age = Math.max(0, Math.floor((Date.now() - Date.parse(scores.fetched_at)) / 1000));
    var on = {};
    scores.games.forEach(function (g) {
      if (g.state === "in_progress" || g.state === "halftime") on[g.id] = true;
    });
    var anyOn = Object.keys(on).length > 0;
    if (anyOn && !(age <= DELAYED_SECONDS)) return;
    var shown = 0;
    [].forEach.call(page.querySelectorAll("[data-kickoff]"), function (card) {
      var id = card.getAttribute("data-game");
      var teams = card.querySelector(".teams");
      if (!cards[id] || !teams) return;
      shown += 1;
      var time = card.querySelector(".week-time");
      if (time) {
        // A row of the schedule: "Q3 4:12", then "Lions 17, Vikings 14".
        var parts = cards[id].split(" \u00b7 ");
        time.textContent = parts[1];
        teams.textContent = parts[0];
        return;
      }
      var pill = teams.querySelector(".live");
      if (pill) pill.remove();
      var score = document.createElement("span");
      score.className = "ds-num live-score" + (on[id] ? " on" : "");
      score.textContent = cards[id];
      teams.insertAdjacentElement("afterend", score);
    });
    if (!shown) return;
    // Above the cards or the schedule's first day, where the app has it. A
    // team that is out has one card and no such line.
    var before = page.querySelector(".games > :first-child, .week-day");
    if (anyOn && before && !page.querySelector(".settled-line")) {
      var line = document.createElement("p");
      line.className = "live-status";
      line.setAttribute("role", "status");
      var source = scores.source === "balldontlie" ? "BALLDONTLIE" : scores.source;
      line.textContent = "Live scores updated " + ago(age) + ", from " + source + ".";
      before.insertAdjacentElement("beforebegin", line);
    }
    if (window.performance && performance.mark) performance.mark("first-score");
  }

  // This tab read the scores moments ago, so a reload shows those and asks
  // nothing: the app asks when it is due (web/src/kept.rs).
  var last = read("sessionStorage", KEPT);
  var wait = last ? last.ask_at_ms - Date.now() : 0;
  if (last && last.cards && wait > 0 && wait <= 15000) {
    parsed().then(function () {
      paint(last.cards, last.feed);
    });
    return;
  }

  // What the app takes over: what is being waited for, and the answer.
  var first = (window.bearDownFirst = { waits: "scores", answer: null });

  // Sends as text/plain, so the browser doesn't ask the API for permission
  // first, which would be another trip.
  function ask(body) {
    first.waits = "scores";
    var stop = window.AbortController && new AbortController();
    var timer = setTimeout(function () {
      if (stop) stop.abort();
    }, ANSWER_MS);
    return window
      .fetch(new URL(PATH, api.href), {
        method: "POST",
        mode: "cors",
        credentials: "omit",
        cache: "no-store",
        priority: "high",
        signal: stop ? stop.signal : undefined,
        body: JSON.stringify(body),
      })
      .then(function (answer) {
        return answer.text().then(function (text) {
          clearTimeout(timer);
          return { status: answer.status, text: text };
        });
      })
      .catch(function () {
        clearTimeout(timer);
        return { status: 0, code: "scores" };
      });
  }

  // Whether a game on the page is being played, by the clock.
  function gameOn() {
    var now = Date.now();
    return [].some.call(document.querySelectorAll("[data-kickoff]"), function (game) {
      var since = now - Number(game.getAttribute("data-kickoff"));
      return since >= 0 && since < GAME_MS;
    });
  }

  // Runs Cloudflare Turnstile for a token, as web/src/sitepass.rs does.
  function check() {
    return new Promise(function (resolve, reject) {
      first.waits = "check script";
      setTimeout(function () {
        reject(first.waits + " timeout");
      }, CHECK_MS);
      var script = document.createElement("script");
      script.src = CHECK;
      script.async = true;
      script.onerror = function () {
        reject("check script");
      };
      script.onload = function () {
        first.waits = "check";
        if (!window.turnstile) return reject("check script");
        var holder = document.createElement("div");
        holder.className = "pass-check";
        // As .pass-check in src/style.css, which may not be here yet.
        holder.style.cssText =
          "bottom:0;height:1px;left:0;overflow:hidden;pointer-events:none;position:fixed;width:1px";
        document.body.appendChild(holder);
        var widget;
        function done(settle) {
          return function (value) {
            settle(value);
            // After Turnstile's own callback has returned.
            setTimeout(function () {
              window.turnstile.remove(widget);
              holder.remove();
            }, 0);
          };
        }
        function failed(code) {
          var short = /^[a-z0-9]{1,16}$/i.test(code) ? " " + code : "";
          reject("check" + short);
        }
        widget = window.turnstile.render(holder, {
          sitekey: SITEKEY,
          action: "api-pass",
          callback: done(resolve),
          "error-callback": done(failed),
          "expired-callback": done(failed),
          "timeout-callback": done(failed),
          "unsupported-callback": done(function () {
            failed("unsupported");
          }),
        });
      };
      document.head.appendChild(script);
    }).then(
      function (token) {
        return ask({ token: token }).then(function (answer) {
          if (answer.status === 200 || answer.status === 429 || answer.code) {
            answer.minted = true;
            return answer;
          }
          return { status: 0, code: "pass " + answer.status };
        });
      },
      function (code) {
        return { status: 0, code: code };
      },
    );
  }

  // Refused even without a pass: the check now if a game is on, or else the
  // app's own, once it is up, so the check never slows a page with no score.
  function checkIfOn() {
    return parsed().then(function () {
      return gameOn() ? check() : { status: 0, later: true };
    });
  }

  var kept = passes().slice(0, MOST_PASSES);
  var asked = ask({
    passes: kept.map(function (p) {
      return p.pass;
    }),
    unchecked: true,
  }).then(function (answer) {
    return answer.status === 403 ? checkIfOn() : answer;
  });

  // Never rejects: the app reads why there is no score.
  first.answer = asked.then(function (answer) {
    if (answer.status !== 200) return answer;
    try {
      var got = JSON.parse(answer.text);
      if (got.pass) keep(got.pass);
      parsed().then(function () {
        paint(got.cards, got.scores);
      });
      return answer;
    } catch (e) {
      return { status: 0, code: "scores unreadable" };
    }
  });
})();
