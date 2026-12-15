---
kind: todo
priority: backlog
tags: [agent-generated]
epic: CI minutes
order: 70
added: 2026-12-06
---

These steps still compile a Rust CLI at run time instead of running a prebuilt one (inventory refreshed 2026-12-15; warm-cache cost per run measured on GitHub that day):

- **Read-only jobs:** pull-request-ci.yml (`risk_cli` Security summary 44 s, `cost_cli` Cost summary 34 s), pull-request-human-review.yml (`chores gate`, 24 s per PR event), mise-projects.yml `envs` (`chores deploy-envs`, 22 s per deploy), push-main.yml `decide` (`chores`, 19 s), the audit through standards/scripts/audit.sh (`chores`, `cost_cli`; most of the 3-minute Audit standards step), standards/scripts/evals.sh and evals-fire-drill.yml (`evals_cli`), royalty-check.sh (`royalty_cli`), threat-live.sh (`risk_cli`), bear-down-gameday.yml (`bear_down_cli`), and cloudflare-worker.toml's `cargo install worker-build` on every Worker deploy.
- **Jobs that hold write keys:** infra-mint.yml (the `infra` CLI, 59 s for "What is due"), push-main.yml's deploy steps and all-retire-resources.yml (`chores`). These stay compiled from main until `forge/ci/tools.lock` exists (forge decision 0006 amendment).

Switch them in the order of [prebuilt-binaries-off-github](prebuilt-binaries-off-github.md): publish `risk_cli`, `cost_cli`, `evals_cli`, `royalty_cli`, `bear_down_cli` and `infra` like `chores`, then move each read-only call site, then the jobs with write keys ([CI minutes](../docs/research/2026-12-ci-minutes.md)).
