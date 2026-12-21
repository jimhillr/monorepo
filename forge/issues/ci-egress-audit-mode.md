---
kind: todo
priority: priority
tags: [agent-generated]
epic: "CI egress denied by default (forge decision 0020)"
order: 20
added: 2026-12-21
---

Phase 1 of [forge decision 0020](../docs/decisions/0020-ci-egress-denied-by-default.md): add `forge/egress --mode audit` as the first step of every GitHub workflow job and every GitLab job (the generated per-project jobs too), each naming its sets. Run a week, collect the summaries, and correct [egress.toml](../ci/egress.toml): add every host jobs really need with a `why`, remove inferred ones nobody reached (confirm the artifact and cache storage hosts). Depends on [ci-egress-guard-binary](ci-egress-guard-binary.md). Done when a week of runs has no host outside the file.
