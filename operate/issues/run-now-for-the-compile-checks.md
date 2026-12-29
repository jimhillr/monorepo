---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Job engine: off GitHub Actions"
order: 40
added: 2026-12-29
blocked_by: [forge/issues/private-github-containers-seat.md]
---

Give Nightly CI, Code coverage and Formal verification a Run now button in pane, one PR each, once the [Containers CI seat](../../forge/issues/private-github-containers-seat.md) is on.

They can't move to the [job runner](../job_runner/README.md) as it is. Each compiles every Rust project, for up to an hour, and the runner's Container has no compiler, 1/4 to 1/2 of a CPU and a limit of a few minutes a step. The seat has the CI image and caches. Jim chose on 2026-12-23 to keep it off until there is cash flow (about $40 to $60 a month).

For each check, in this order:

1. **Code coverage** (`nightly-coverage.yml`): it stores the numbers pane's coverage lights read, so keep that format.
2. **Formal verification** (`weekly-verification.yml`): Kani's proofs.
3. **Nightly CI** (`nightly-ci.yml`): also refills the build caches pull requests use, so it moves with those caches.

Each needs a report the job lights can read (`pane_model::job_lights`), a line in pane's `STARTABLE`, `job` instead of `by_hand` and the badge in `standards/repo-health.toml`, and a daily limit on runs by hand in [cost.toml](../docs/cost.toml). Until then the row keeps its Run on GitHub link ([pane decision 0006](../../pane/docs/decisions/0006-start-checks-from-pane.md)).
