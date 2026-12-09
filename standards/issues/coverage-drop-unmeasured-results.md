---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-09
---

`coverage.sh store` (in [standards/scripts/coverage.sh](../scripts/coverage.sh)) drops a stored result only when its project has no Cargo.toml on main, so a project that still has one but that `coverage.sh projects` no longer measures keeps its old number in the badge total forever. On 2026-12-09 that was forge/ci/gate (84.77%) and forge/merger (97.08%), last measured 2026-12-01. Drop any stored result whose project isn't in tonight's `projects` list, or measure those two again, and say which in [testing.md](../docs/testing.md#code-coverage). Found while making COV-001 an error (Jim, 2026-12-09).
