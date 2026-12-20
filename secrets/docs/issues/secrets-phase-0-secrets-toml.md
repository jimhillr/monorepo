---
added: 2026-11-28
kind: todo
priority: priority
tags: [agent-generated]
epic: "secrets / Phase 0"
order: 0
---

# Phase 0: secrets toml

- Plan: [2026-11-secrets-vision.md](../plans/2026-11-secrets-vision.md)

Write each owning domain's secrets.toml for the 25 names in the forge inventory, with domain, plane, credential level, callers, ttl, shared-compute and rotation. Add `plane` and `kind` to each project.toml once the glossary's planes land. Add `chores secrets check`: every workflow secret is listed, every listed secret has a row in standards/docs/secret-rotation.md, no library lists a secret, no product-plane or shared-plane service lists secret management, no product's secret names another product's resource, and nothing above `read` allows shared compute without Jim's say.
