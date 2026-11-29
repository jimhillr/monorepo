---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-28
---

Add an audit check for rule 4 in `standards/docs/planes.md`: a shared-plane or product-plane service never calls a dev-plane service (Jim, 2026-11-28: "Dev-plane services should never ever be called by shared-plane services or product-plane services").

Suggested approach: once `docs/project.toml` has `plane` and `kind` (issues/planes-rename.md), list each dev-plane service's hostnames, routes and bindings (pane, the gate, deploy) and fail the audit when a shared-plane or product-plane project's source, `wrangler.toml` service bindings or `docs/cost.toml` names one. Reuse the outside-service detector in `standards/radar/detectors.toml` (COST-009). Add a QUAL or STD rule ID and document it in planes.md.
