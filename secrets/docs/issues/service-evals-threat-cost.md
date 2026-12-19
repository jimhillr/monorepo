---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-11-29
---

`secrets/service` is live and holds the strongest credentials we have (the `jimhillr-agt` App private key and `AGENT_KEY`), but secrets has no `evals.toml`, no `docs/threat.toml` (THR-001 warns) and no `docs/cost.toml` for its Worker and Durable Object. So after a deploy nothing checks it, THR-007 never asks for security headers on its responses (it sends none), and `cost check` doesn't count its requests against Workers Free. Add the three files: requirements and evals for `/mint` without a key (401), `/health` (200) and `/version.json` (names the deployed commit); a threat model whose surfaces are secret management API and its three dashboard secrets; and the Worker and Durable Object usage at about 30 mints an hour per host. The weekly live threat check (Security scans in pane) also fails until the threat model claims the `jimhillr-secrets` Worker's workers.dev address. Found by the [services audit](../../../standards/docs/audits/2026-11-29-services-pattern-drift.md#6-two-dev-plane-workers-with-no-evals-or-threat-model), finding 6.
