---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-07
---

Bring [forge decision 0010](../docs/decisions/0010-generated-changes.md) to parity: (1) the GitLab side of the gate (`forge/ci/gate/src/gitlab.rs`) runs `ci_gate::generated::check` for a generator's merge requests, with a `gitlab` login in each `[generators]` entry; (2) the merger (`forge/merger/src/coord_glue.rs`) also runs `check_commits` on the PR's commits before counting a reviewer approval of a generated change, so the gate doesn't rely on the reviewer alone for the commit check. Tests in `forge/ci/gate` and `forge/merger`.
