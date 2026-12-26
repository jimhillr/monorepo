---
added: 2026-12-20
kind: todo
priority: priority
tags: [agent-generated]
epic: "secrets / Zero-trust dev plane"
order: 32
blocked_by: [secrets/docs/issues/zero-trust-2a-accept-access-service-token.md]
---

# Zero-trust 2b: put the service token in the Claude environment

- Part of [Phase 2](zero-trust-phase-2-migrate-claude-to-zero-trust.md). After [2a](zero-trust-2a-accept-access-service-token.md).

Add two network secrets on the secret management host in the `jimhillr` Claude environment, `CF-Access-Client-Id` and `CF-Access-Client-Secret`, beside the existing `X-Jimhillr-Agent-Key`. Only Jim can enter a network secret value today, so this is a human task in `secrets/docs/issues/human/` with its runbook (`## Why it can't be automated`: Claude has no API for environment secrets). The value goes from Infra Mint's output straight into the setting, never through a thread. Verify: a fresh thread's mint is logged as the service token, not the agent key. Update [jimhillr-environment.md](../../../forge/docs/runbooks/jimhillr-environment.md).
