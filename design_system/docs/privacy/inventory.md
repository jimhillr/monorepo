# What our web apps store

Everything our sites store on a visitor's device, or make the browser
send to someone else, as found in the code on 2026-12-05 for
[design_system decision 0001](../decisions/0001-privacy-and-consent.md). "Consent" is
judged against the EU bar in [law.md](law.md).

No site sets a cookie of its own. Every row below is browser storage or a
script.

Once decision 0001's phase 1 lands, each project's `docs/privacy.toml`
replaces its rows here and `chores consent check` keeps it true; this
page then becomes a snapshot.

## Browser storage

| Site | Key | Where | Purpose | Leaves the device? | Consent in the EU? |
| --- | --- | --- | --- | --- | --- |
| Every design-system app | `ds-theme` | `localStorage` | Theme, scheme and accessible mode the visitor picked ([design_system/dioxus/src/lib.rs](../../dioxus/src/lib.rs), [js/theme.js](../../js/theme.js)) | No | No: a preference set on purpose |
| cookbook, cahokia (sign-in) | `auth_app_state` | `sessionStorage` | PKCE and CSRF state during an Auth0 sign-in, removed after it ([auth_sdk/src/web.rs](../../../auth_sdk/src/web.rs)) | No | No: authentication |
| bear_down | `bear_down.team` | `localStorage` | The team the fan picked ([bear_down/web/src/teams.rs](../../../bear_down/web/src/teams.rs)) | No | No: a preference set on purpose |
| bear_down | `bear_down.vote.<season>.<week>.<tab>.<game>` | `localStorage` | Lets each browser vote once per game ([feedback.rs](../../../bear_down/web/src/feedback.rs)) | No (the vote is sent, the key is not) | No: remembers what the fan did |
| bear_down | `bear_down.ab_id` | `localStorage` | A random id that keeps the browser in one A/B arm all season ([main.rs](../../../bear_down/web/src/main.rs)) | No (only the arm, A or B, is sent) | **Yes**: an experiment, not something the fan asked for. Kept only with `experiment` consent since 2026-12-20 |
| bear_down | `bear_down.seen.<arm>.<season>.<week>.<tab>` | `sessionStorage` | Sends one exposure event per visit | No (the event is sent, without an id) | **Yes**: measurement. Made, and the event sent, only with `measurement` consent since 2026-12-20 |
| Blue Eel (sparkhill/blue_eel) | `blueeel.learner`, `blueeel.progress.*`, `blueeel.sequence`, `blueeel.technique` | `localStorage` | The learner's name, progress and settings ([progress.rs](../../../sparkhill/blue_eel/src/progress.rs)) | No | No: the learner's own work and settings |
| controlled_chaos | `controlled_chaos.settings` | `localStorage` | Display settings ([settings.rs](../../../controlled_chaos/src/settings.rs)) | No | No: a preference set on purpose |
| cookbook | PostHog's `ph_<token>_posthog` and session keys | `localStorage` (`persistence: "localStorage"`) | PostHog's anonymous visitor id and session ([posthog.js](../../../cookbook/web/public/posthog.js)) | **Yes**, to PostHog US | **Yes**. Kept only with `replay` consent since 2026-12-28 |
| pane | `pane.acks.v1`, `pane.visits.v1` | `localStorage` | Jim's acknowledgements and last visit ([acks.rs](../../../pane/model/src/acks.rs), [visits.rs](../../../pane/web/src/visits.rs)) | No | No: an internal tool for Jim, and his own state |

## Scripts that send data to someone else

| Site | Script | What it sends | Consent in the EU? |
| --- | --- | --- | --- |
| cookbook (production host only) | PostHog `array.js`, loaded by [posthog.js](../../../cookbook/web/public/posthog.js) | Page views, clicks, errors, console logs, network timings and a session recording with inputs masked, to `us.i.posthog.com`. Skipped for Do Not Track, Global Privacy Control and our own test traffic | **Yes**, and in California too (CIPA section 631). Loads only with `replay` consent since 2026-12-28 |
| cahokia, cookbook, controlled_chaos, sparkhill/website, design_system preview | Cloudflare Web Analytics beacon (`static.cloudflareinsights.com`) | Page URL, referrer and load timings to Cloudflare, with no cookie, no storage and no visitor id | In scope of article 5(3) under EDPB 2/2023; see the decision's stance |
| cookbook, cahokia | Auth0 sign-in (`*.auth0.com`) | Only when the visitor chooses to sign in; Auth0 sets its own session cookies on its domain | No: authentication the visitor asked for |
| controlled_chaos | `navigator.sendBeacon` to our `telemetry` Worker | Game events and panics, with no id, cookie or storage ([telemetry.rs](../../../controlled_chaos/src/telemetry.rs)) | Same stance as the Cloudflare beacon: aggregate, first-party, no identifier |

## Planned, not built

- [telemetry/issues/posthog-session-replay-production-web-app.md](../../../telemetry/issues/posthog-session-replay-production-web-app.md)
  would add PostHog replay to pane, cahokia and bear_down. Under decision
  0001 each would need consent, so each would show the banner.
- [cahokia/issues/keep-family-data-out-of-analytics-and-replay.md](../../../cahokia/issues/keep-family-data-out-of-analytics-and-replay.md)
  already questions replay on cahokia.

## Not found

homer, profiles, the sparkhill marketing site and the design system
preview store nothing beyond `ds-theme` where they use the design system.
No site uses IndexedDB, and no Worker sets a cookie on a product origin.
