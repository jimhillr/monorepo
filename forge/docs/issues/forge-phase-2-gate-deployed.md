---
added: 2026-11-28
kind: todo
priority: backlog
tags: [agent-generated]
epic: "forge / Phase 2"
order: 20
---

# Phase 2: deploy the gate

- Needs: Jim's approval (credential change, decision 0010)

Deploy `jimhillr/gate`. It replaces auto-review, the jimhillr-reviewer plan and the human-review label workflow. The gate acts as the `jimhillr-gate` identity on every host ([decision 0005](../decisions/0005-machine-identities.md)). Write the break-glass runbook.
