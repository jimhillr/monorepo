---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-08
---

Make every landing on main run the full suite and deploy only from a SHA whose full suite passed ([decision 0040](../../standards/docs/decisions/0040-ci-speed-and-full-suite.md), CI-203, CI-301 and CI-302 in [ci.md](../../standards/docs/ci.md)). In `.github/workflows/push-main.yml`: drop the deploy-only mode (the `decide` job and `chores main-deploy`'s skip of `ci`), run `mise run ci` and the ci-stage evals for every project as Nightly CI does, and add a concurrency group with `cancel-in-progress: false` so a newer landing replaces any waiting suite. The file has no group today because each run deploys only what its own push changed, so make `deploy-check.sh` deploy every project changed since the commit its live `version.json` names. Hand-run rollbacks check for a green full suite on the ref, or run it first. Remove the superseded deploy-only section of [mise.md](../../standards/docs/mise.md#deploys) and `chores main-deploy` if nothing else uses it. Measure the first day's wall time and billed minutes with `chores forge minutes` and put them in the decision's cost table.
