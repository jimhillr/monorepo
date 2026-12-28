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

The reader is there: [deploy/service/src/targets.rs](../../service/src/targets.rs) takes a JSON map from each target to the files it is built from (`paths`, a folder ends in `/`) and the targets that go first (`after`). Generate that from `targets.toml` into the service's `TARGET_MAP`, with the same answer as `standards/scripts/affected.sh` for the same landing: a project's folder, its `# affected-by:` lines, its path dependencies and the shared files that change every project. A landing's event names a folder (`project/src/`) when it has too many files, so a target that leaves files out, such as docs, must still count when its folder is named.
