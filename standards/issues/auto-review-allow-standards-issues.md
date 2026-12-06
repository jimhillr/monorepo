---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-06
---

The reviewer bot ([All Auto Review](../../.github/workflows/all-auto-review.yml), rules in "The reviewer account" in [pull-requests.md](../docs/pull-requests.md)) treats all of `standards/` as a protected path (`^standards/` in [auto-review.sh](../scripts/auto-review.sh)), so a PR that only adds an issue file in `standards/issues/` waits for Jim. Issue files elsewhere (`<project>/issues/`) don't block it. Jim asked on 2026-12-06 why [PR 1260](https://github.com/jimhillr/monorepo/pull/1260) wasn't auto-approved: `standards/` was one blocker. Carve `standards/issues/` out of the protected list (keep `standards/docs/`, `standards/*.toml` and the scripts protected, since they are the rules), in auto-review.sh, the PR-003 list in pull-requests.md and decision 0014 together. This change edits the reviewer's own rules, so it needs Jim's approval.
