---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Requirements one file each"
order: 6
added: 2026-12-22
---

Once no project has a `docs/requirements.md`, remove the old parser and the either-layout loader, and make `evals check` fail any `docs/requirements.md` with a new EVL rule (as ISS-001 does for `ISSUES.md`). Drop `requirements.md` from the path rules that [requirements-folder-path-rules](requirements-folder-path-rules.md) widened ([standards decision 0054](../../standards/docs/decisions/0054-one-file-per-requirement.md) item 10).
