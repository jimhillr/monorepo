---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Site-only API protection / First answer before the check"
order: 10
added: 2026-12-29
---

Build [cost decision 0007](../../cost/docs/decisions/0007-first-answer-before-the-visitor-check.md) for Bear Down's live score, once Jim has approved it: a browser with no site pass gets its first score in one request, and Cloudflare Turnstile runs after the score is on screen. A first visit on a slow phone should show the score in about 1.4 seconds instead of about 4.

1. **Read BALLDONTLIE's terms first-hand** at `https://www.balldontlie.io/terms` (section 6) and set `read` in [docs/api.toml](../docs/api.toml). The decision was checked against a search engine's copy, because the agent's sandbox couldn't open the page. If the sandbox still can't, ask Jim to paste section 6. Stop and tell Jim if it no longer allows backend APIs that support our own site.
2. **Limits.** `pay_gate`'s `Limits` and `Clients` ([pay/gate/src/limits.rs](../../pay/gate/src/limits.rs)) gain an unchecked allowance per client: 12 an hour and 60 a UTC day (or Jim's numbers), set in [live/src/clients.rs](../live/src/clients.rs) from `SCREENS`. A new client is refused, not served uncounted, when the table is full.
3. **Worker.** `POST /v1/live/first` with no pass and no token ([live/src/first.rs](../live/src/first.rs), [live/src/glue/first.rs](../live/src/glue/first.rs)) answers the scores with no pass when `Origin` is the site, `Sec-Fetch-Site` is `same-site`, the client is inside its allowance and the bill breaker is under 80%. Otherwise `403 site_only`, as today. It counts toward the breaker. Every other route still needs a pass.
4. **Page.** [web/public/first-score.js](../web/public/first-score.js) asks with nothing when it holds no pass that works, paints, and only on `403` runs the check first as it does today. The check for the pass starts after the app is up, not beside its download (on 2026-12-26 that made the app start about 2 seconds later). The app keeps the painted score until its first read with a pass, and words the case where the check fails.
5. **Tests.** Rust tests for the allowance (an address gets 12 in an hour and 60 in a day; a second address is unaffected; a full table refuses). A Playwright test in a browser with no pass that holds Turnstile's script back forever and passes only when the first score shows, and one that times it on the slow phone of PERF-302.
6. **Rule and docs.** PERF-304 point 4 in [performance/docs/rules.md](../../performance/docs/rules.md) becomes "a visitor check never comes before the first answer", with the table from the decision. [docs/api.toml](../docs/api.toml) and [cost/docs/api.md](../../cost/docs/api.md) gain the allowance, with an API rule in `cost api-check`. Update BEAR-T7 and BEAR-T14 in [docs/threat.toml](../docs/threat.toml), [live/README.md](../live/README.md) and the user guide.
7. **After deploy**, time a first visit on the live page and ask Jim to open the page once in a private window on their phone during a game.

$0 now, at 5x and at 100x. One to two sessions.
