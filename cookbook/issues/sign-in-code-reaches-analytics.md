---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Session replay sends every browser console line to PostHog (`enable_recording_console_log` in `web/public/posthog.js`), `auth_sdk`'s log lines included. Turn it off unless a bug needs it, add a test in `web/src/main.rs` like the existing ones, and drop the console words from COOK-T4 in `docs/threat.toml`. The other half of this issue is done: since 2026-12-24 PostHog doesn't load at all on the sign-in callback, so the Auth0 `code` and `state` no longer reach it. Found by the [risk audit 2026-11-29](../docs/audits/2026-11-29-risk-risk.md).
