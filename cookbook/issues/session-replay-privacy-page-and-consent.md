---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Session replay records every visitor, but all they are told is one line on the home page (`PRIVACY_NOTE` in `web/src/components/home.rs`), shown after recording has started, on one page only. It doesn't say that PostHog (US region) receives the page content, clicks, dead clicks, exceptions, console output, network timing and the visitor's IP address and rough location, that `persistence: "localStorage"` keeps a long-lived visitor id in their browser across visits, how long recordings are kept, or how to opt out besides Do Not Track or Global Privacy Control, and it doesn't mention Cloudflare Web Analytics, which the CSP allows. Visitors in the EU and UK usually have to agree before a replay tool stores an id on their device and records them. Write a short privacy page (`/privacy`, linked from every page's footer and from the user guide's Getting help section) that covers those points and how to ask for a recording to be deleted, set PostHog's recording retention to the shortest free option, and switch to `persistence: "memory"` (no stored id) unless Jim wants cross-visit sessions. Whether to add a consent prompt, or to record only visitors who opt in, is Jim's call: ask him with each option's cost ($0 on PostHog's free tier, fewer recordings with opt-in, and the Claude Code effort, small). The pattern then applies to every product that adopts replay (`telemetry/issues/posthog-session-replay-production-web-app.md`). Found by the [risk audit 2026-11-29](../docs/audits/2026-11-29-risk-risk.md).
