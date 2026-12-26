# bear_down_web

The Dioxus page of [bear_down](../README.md): it tells a Bears fan which NFL
games to root for this week. When it loads it fetches `/rooting.json`, which
the `bear_down` CLI writes at build time ([format](../docs/rooting-json.md)),
and ranks the week's games by their swing on the selected goal: the Bears'
Super Bowl odds, their playoff odds, or all four NFC North teams reaching the
divisional round. Each game also has "Disagree? Tell us why", a form that sends the fan's reason to
Bear Down's own [live Worker](../live/README.md) only when they tap Send (the shared [feedback form](../../feedback/README.md)). Under the guide, a "Past
weeks" picker shows an earlier week's guide from `/archive/` (no feedback
there), once the deploy builds one
([archive plan](../docs/plans/2026-11-archive.md)).

The page uses the shared [design system](../../design_system/README.md) with
bear_down's own "Chicago Bears" theme (`design/theme.css`, inside this crate so `asset!` can link it as a file; the CSP allows no inline styles).

- `index.html`: the page shell (`lang="en-US"`, title, description and Open Graph tags) and this week's guide prerendered in the app's markup (`bear_down page`), which the app swaps for its own once its guide loads.
- `src/main.rs`: the page, the rooting guide and its tabs.
- `src/view.rs`: the site's menu and which of the app's places is showing, by its address (`/schedule`, `/watch`, `/how-it-works`; older `?view=` links still work; decision 0021); the places are in `bear_down_core::nav`, which the static pages share.
- `src/watch_view.rs`: the watch plan (`/watch`); `src/week_ahead.rs`: the schedule (`/schedule`); `src/accuracy.rs`: how it works (`/how-it-works`). The deploy writes a page for each with it prerendered (`bear_down page`, `cli/src/places/`).
- `src/data.rs`: the `rooting.json` and archive index types, and how numbers are shown.
- `src/feedback.rs`: the A/B arm, exposures, and what the shared feedback form is told about the game.
- `src/visits.rs`: says a page opened, so the live Worker can count visitors and visits (decision 0023). The static pages do the same from `../cli/src/visits.js`; change the two together.
- `src/teams.rs`: which team's guide shows and its colors; the names are in `bear_down_core::names`.
- `src/cries.rs`: tests for each team's rallying cry (the words are in `bear_down_core::cries`, [sources](../docs/team-cries.md)).
- `src/live_socket.rs`: when the page has live scores pushed over a WebSocket instead of asking (the file offers it), and when it goes back to asking.
- `src/live_poll.rs`: when the page asks for live scores (`src/live.rs` reads the file): at once on opening, then at the pace the file names.
- `src/kept.rs`: the last scores and odds answer, kept in the tab so a reload shows them at once and does not ask the API each time.
- `src/gameday.rs`: the scoreboard's header, from `bear_down_core::gameday`, which the prerendered page shares.
- `src/screens.rs`: Rust tests of the guide, the schedule, the menu, the footer and How it works, and in `src/screens/` past weeks, picking a team and the watch plan, on the pretend device ([design_system_pretend_device](../../design_system/pretend_device/README.md)), for what the page shows for a guide, a clock and a live scoreboard, with no browser.
- `tests/`: Playwright tests (they import `tests/app.ts`, whose `page.goto` waits for the app to take over from the prerendered guide) for the A/B arms, disagreeing, past weeks, teams, playoffs, page head and accessibility.

It is deployed by [bear_down/cloudflare](../cloudflare/README.md).
How to build and test it is in [CONTRIBUTING.md](CONTRIBUTING.md).

## Release size

The workspace `[profile.release]` in `../Cargo.toml` keeps the deployed page
small (WEB-304, WEB-307): `lto`, `codegen-units = 1`, `strip = "debuginfo"`,
and `opt-level = "z"` for this crate and every dependency. The simulator in
`bear_down_core` keeps `opt-level = 3`, so the nightly build stays fast.
`strip` is not `true`: that drops the `target_features` section and
wasm-bindgen then refuses the wasm. `tests/release_profile.rs` checks it.

Measured on 2026-12-05 with `dx bundle --platform web --release` (dx 0.7.10,
after wasm-opt):

| Build | wasm | wasm gzipped | JS gzipped |
| --- | --- | --- | --- |
| No release profile | 2,409,444 | 597,616 | 14,002 |
| Size-tuned profile | 694,514 | 260,589 | 13,999 |

The same profile makes a 100,000-season Bears run of the CLI about 15%
faster (41 s to 34 s), from `lto`.
