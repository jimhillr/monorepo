---
added: 2026-12-02
kind: todo
priority: priority
tags: [agent-generated]
epic: "secrets / Zero-trust dev plane"
order: 30
blocked_by: [secrets/docs/issues/zero-trust-2a-accept-access-service-token.md, secrets/docs/issues/zero-trust-2b-service-token-in-claude-env.md, secrets/docs/issues/zero-trust-2c-access-in-front-of-secrets.md, secrets/docs/issues/zero-trust-2d-remove-agent-key.md]
---

# Zero-trust Phase 2: migrate Claude off the static agent key

- Plan: [2026-12-zero-trust-dev-plane.md](../plans/2026-12-zero-trust-dev-plane.md)

Jim, 2026-12-20: "Yes let's remove the static key." He approved a browser sign-in (`/device/start`, then `/admin/approve` on his phone) the same day, so the session path works end to end.

Option B in the plan (scheduled tasks use only the Claude GitHub connector) is no longer possible: the `jimhillr-agt` user was deleted on 2026-12-19, and Jim won't connect any GitHub user for agents. Pushes go through the relay ([forge decision 0015](../../../forge/docs/decisions/0015-relay-in-forge.md)).

Nearly every Claude thread is started by the coordinator, often overnight, so most threads can't wait for a tap. The switch is done in four steps so threads never lose access. Each step is its own to-do and its own PR:

1. [zero-trust-2a-accept-access-service-token.md](zero-trust-2a-accept-access-service-token.md): secret management accepts an Access service-token JWT next to `AGENT_KEY`; `infra mint` makes the token.
2. [zero-trust-2b-service-token-in-claude-env.md](zero-trust-2b-service-token-in-claude-env.md): the token's two headers go into the Claude environment beside the agent key.
3. [zero-trust-2c-access-in-front-of-secrets.md](zero-trust-2c-access-in-front-of-secrets.md): Cloudflare Access covers the whole secret management origin.
4. [zero-trust-2d-remove-agent-key.md](zero-trust-2d-remove-agent-key.md): `AGENT_KEY` is removed everywhere.

Jim chose on 2026-12-20 (card in the "Sign Jim in to the broker" thread): **every Claude thread, scheduled or not, uses one Cloudflare Access service token**, revocable and rotatable in Cloudflare, with no taps. Browser-approved sessions stay for Antigravity and for one-off use.
