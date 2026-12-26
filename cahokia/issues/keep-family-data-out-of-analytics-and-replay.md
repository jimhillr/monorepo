---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Two open issues would send Cahokia pages to third parties: `telemetry/issues/posthog-session-replay-production-web-app.md` adds PostHog session replay to Cahokia with only inputs masked, and `telemetry/issues/web-analytics-beacon-snippet.md` adds the Cloudflare Web Analytics beacon. Session replay with text unmasked records every name and year drawn in the tree, which will be real families once they can enter their own. Both tools also report the page URL, and on the sign-in callback that URL carries the Auth0 `code` and `state` until `auth_sdk` strips them after the token exchange. Amend the PostHog issue so Cahokia is either left out or uses `maskAllText` and blocks the tree's SVG from recordings, and make both loaders start only after the callback parameters are gone (or skip the callback load). Add a Playwright test that the tree's names never appear in a recorded payload, and a line in the privacy note. Found by the [risk audit 2026-11-29](../docs/audits/2026-11-29-cahokia-risk.md).
