---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-24
---

Infra Drift's refresh-only plan of the `github` stack reads with the read-only infra GitHub App, which GitHub doesn't show the repository's merge settings or a ruleset's bypass list. After each `github` apply the state holds the real values, so the weekly check should report drift nobody made (inferred from Infra Plan run 51487815750; no drift run has finished since 2026-12-08). Give `drift` in `infra/scripts/tofu.sh` the same rule plans have (`infra/src/hidden.rs`): a refresh that only loses settings the read App can't see isn't drift, unless `github_rulesets_edited` says a ruleset was edited since the last apply. Print the `plan-summary: ` lines there too, so agents can name what drifted.
