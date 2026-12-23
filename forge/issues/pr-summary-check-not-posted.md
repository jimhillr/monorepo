---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-23
---

No agent PR has had a `PR summary` check (PR-001) since 2026-12-17, so nothing warns about a missing section, an unknown tag or a long summary. `forge/merger` posts it from the webhook (`post_pr_summary` in [coord_glue.rs](../merger/src/coord_glue.rs)) with a token that asks for Checks write, and [settings.toml](../../standards/settings.toml) (`rotate-github-gate-app-key`) says the `jimhillr-gate` App has only Checks read, so the mint is probably refused; confirm it in the Worker's log. Then pick one: Jim grants the App Checks write, or drop the check run and rely on `chores pr-body --check`. Done when the check shows on a new PR, or its code and the mentions in [pull-requests.md](../../standards/docs/pull-requests.md) and [AGENTS.md](../AGENTS.md) are gone. The reviewer no longer needs it.
