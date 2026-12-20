---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Run CI once"
order: 50
added: 2026-12-20
---

Reuse results by project inputs ([plan](../docs/plans/2026-12-run-ci-once.md) phase 5). Key each check by a hash of its project's folder plus what its `mise.toml` and `# affected-by:` lines name, so a result holds across PRs and rebases with the same inputs. Nightly CI ignores reuse; a nightly failure on reused inputs becomes a FIX to the input hash. Done when a rebase with no change to a project's inputs needs no new run for it.
