---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-11-29
---

`secrets/service` is live and holds the strongest credentials we have (the `jimhillr-agt` App private key and `AGENT_KEY`), but its Worker and Durable Object have no `docs/cost.toml`, so `cost check` doesn't count their requests against Workers Free. Add it, with usage at about 30 mints an hour per host, and a `cost` eval for SECR-005 ([requirements](../requirements.md)). Also check whether its pages still send no security headers (THR-007). The threat model landed earlier, and the requirements and evals on 2026-12-26. Found by the [services audit](../../../standards/docs/audits/2026-11-29-services-pattern-drift.md#6-two-dev-plane-workers-with-no-evals-or-threat-model), finding 6.
