---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Side-effect guards / Phase 3: build-time code contained"
order: 30
added: 2026-12-19
---

Turn on Cackle's bubblewrap sandbox (`[sandbox] kind = "Bubblewrap"`) for build scripts, proc macros and tests wherever Cackle runs in CI, so they get no network and a read-only source tree ([plan](../docs/plans/2026-12-side-effect-guards.md#layer-3-build-time-code-cant-reach-secrets-deploy-split-sandbox)). Needs bwrap on the runner. Give any build script that really needs more its own entry with a reason.
