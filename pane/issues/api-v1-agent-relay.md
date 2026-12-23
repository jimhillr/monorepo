---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Traffic lights and read-only API / Phase 2: agents read pane"
order: 10
added: 2026-12-22
---

Let agents read pane's read-only API ([pane decision 0003](../docs/decisions/0003-traffic-lights-and-read-only-api.md) point 5), the same way they read main's runs (`GET /runs` on secret management, PR 1940): add `GET /pane/v1/<path>` to `secrets/service`, authenticated with the session's agent key, forwarding only `GET` to pane's `/api/v1/<path>` with an Access service token only secret management holds. Mint the token and add the service-token rule to pane's Access policy in `infra` IaC (a credential change: `needs-human`, Jim approves, iam 0001), store it as a secret management Worker secret, never in tf state. Add `chores creds pane checks [--red]` and name it in the skills that triage red checks. Tests: the relay refuses every method but `GET`, any path outside `/pane/v1/`, and a missing agent key.
