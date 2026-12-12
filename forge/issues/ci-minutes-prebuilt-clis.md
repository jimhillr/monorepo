---
kind: todo
priority: backlog
tags: [agent-generated]
epic: CI minutes
order: 70
added: 2026-12-06
---

These steps still compile a Rust CLI in CI instead of downloading the prebuilt binary (the tools-chores.yml release, attested and checked with `gh attestation verify` as all-free-tier-usage.yml does; never in a job that can write main, per the forge decision 0006 amendment): pull-request-ci.yml (threat_cli, cost_cli), pull-request-human-review.yml, push-main.yml and all-retire-resources.yml (chores), evals-fire-drill.yml and standards/scripts/evals.sh (evals_cli), bear-down-gameday.yml (bear_down_cli before it knows whether to rebuild), standards/scripts/audit.sh (chores), royalty-check.sh, threat-live.sh, and cloudflare-worker.toml's `cargo install worker-build`. Publish evals_cli, cost_cli, threat_cli and bear_down_cli like chores and switch each call site; GitLab's checks.yml gets the same with forge decision 0006's tool store ([CI minutes](../docs/research/2026-12-ci-minutes.md), [ci-speed-phase-1](../docs/issues/ci-speed-phase-1-chores-tools.md)).
