---
kind: todo
priority: priority
tags: [agent-generated]
epic: "CI egress denied by default (forge decision 0020)"
order: 30
added: 2026-12-21
---

Phase 2 of [forge decision 0020](../docs/decisions/0020-ci-egress-denied-by-default.md): switch GitHub Linux jobs to `forge/egress --mode enforce` (drops `sudo` and `docker` rights after loading rules) and move `forge/ci/egress.toml` onto the `minting` review path in `standards/reviewers.toml`. Depends on [ci-egress-audit-mode](ci-egress-audit-mode.md). Done when every GitHub Linux job is green under enforce for a week and a test job that calls a PostHog host fails.
