---
added: 2026-12-20
kind: todo
priority: priority
tags: [agent-generated]
epic: "secrets / Zero-trust dev plane"
order: 33
blocked_by: [secrets/docs/issues/zero-trust-2b-service-token-in-claude-env.md]
---

# Zero-trust 2c: Cloudflare Access in front of all of secret management

- Part of [Phase 2](zero-trust-phase-2-migrate-claude-to-zero-trust.md). After [2b](zero-trust-2b-service-token-in-claude-env.md) is verified.

Extend the `secrets_admin` AccessApp in `infra/src/stacks/mod.rs` to the whole origin with a Service Auth policy for the Claude token, keeping Bypass only for status paths and `/device/*`. Then the Worker refuses `/mint`, `/stop`, `/git/*` and `/changes` without a valid Access JWT or approved session.

Design point to settle in the PR: browser-approved sessions (Antigravity, and any one-off session Jim approves) call `/mint` with a session Bearer and no service token, so Service Auth on `/mint` would block them. Likely fix: a separate Access app or hostname for session callers, or accept session Bearer on a bypassed path with the Worker's own check. Jim approves the `infra-credentials` apply. Verify a fresh thread still pushes through the relay.
