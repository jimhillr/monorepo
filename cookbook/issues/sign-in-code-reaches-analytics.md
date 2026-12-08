---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

COOK-T4 in `docs/threat.toml` says session replay drops the Auth0 `code` and `state` from captured URLs, but `web/public/posthog.js` redacts only the `$current_url` and `$referrer` event properties in `before_send`. PostHog also captures the page address elsewhere: session properties such as `$session_entry_url`, the recording's own page-address (meta) events, and the navigation entry of `capture_performance.network_timing`; and `enable_recording_console_log` sends every console line, including `auth_sdk`'s sign-in log lines, to PostHog. On a callback load PostHog (deferred script) starts before the wasm app has done OIDC discovery and the token exchange and stripped the code, so the code likely reaches PostHog on every sign-in. PKCE makes a leaked code useless without the verifier, so this is defense in depth, but the threat model claims more than the code does. Simplest fix: in `posthog.js`, don't load PostHog at all on a page load whose query has `code`, `state` or `error` (the callback), and turn `enable_recording_console_log` off unless a bug needs it. Add a test in `web/src/main.rs` like the existing ones, and make COOK-T4 say exactly what is and isn't recorded. Check the same for Cloudflare Web Analytics if its beacon is ever loaded. Moot if [remove-public-sign-in](remove-public-sign-in.md) lands first, except the console-log part. Found by the [risk audit 2026-11-29](../docs/audits/2026-11-29-risk-risk.md).
