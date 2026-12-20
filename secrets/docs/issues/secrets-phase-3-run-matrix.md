---
added: 2026-11-28
kind: todo
priority: backlog
tags: [agent-generated]
epic: "secrets / Phase 3"
order: 30
---

# Phase 3: run approvals from the review matrix

- Plan: [2026-11-secrets-vision.md section 4.7](../plans/2026-11-secrets-vision.md#47-keeping-jim-in-control-of-routine-minting)

Jim, 2026-11-28: base infra approvals on the plane and review-domain matrix. Amend decision 0019 in a standards MR: planes as its columns, the `deletion` domain, a row for new shared-plane services, and a run value in each cell to `standards/reviewers.toml`. Build secret management's plan classifier, which maps each resource change to a plane (from its project's `docs/project.toml`) and a domain, and mints only when every touched cell is `auto` or has a passkey record from a role holder. Secret management reads only a Jim-signed copy of the matrix.
