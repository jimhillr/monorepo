---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-09
---

Enforce the existing rule in [workflow-conventions.md](../docs/workflow-conventions.md) that real logic lives in a task or `chores` command, not inline YAML. Cargo Anvil's workflows only add matrices, artifacts, permissions and reporting and never repeat a check ([comparison](../docs/research/2026-12-cargo-anvil-compared.md)). Add a `chores` audit check that warns when a workflow `run:` block is longer than about 10 lines, with a shrinking baseline file listing today's offenders (pull-request-ci.yml's summary and label steps, mise-projects.yml's deploy and version checks), so each can move into a `chores` command over time.
