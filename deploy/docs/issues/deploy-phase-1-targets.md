---
added: 2026-11-28
kind: todo
priority: backlog
tags: [agent-generated]
epic: "deploy / Phase 1"
order: 10
---

# Phase 1: targets.toml

Generate `deploy/targets.toml` from every `mise.toml` with `DEPLOY_URL`, plus `infra`, `infra-credentials`, `tofu_state`, `forge/gate` and the self-hosted forge. Each target has a `kind` and `depends_on`. Add a drift check to `//:audit`.
