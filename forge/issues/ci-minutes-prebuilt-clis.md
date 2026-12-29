---
kind: todo
priority: backlog
tags: [agent-generated]
epic: CI minutes
order: 70
added: 2026-12-06
---

These steps still compile a Rust CLI at run time instead of running a prebuilt one (inventory refreshed 2026-12-15; warm-cache cost per run measured on GitHub that day):

- **Read-only jobs:** pull-request-human-review.yml (`chores gate`, 24 s per PR event), mise-projects.yml `envs` (`chores deploy-envs`, 22 s per deploy), push-main.yml `decide` (`chores`, 19 s), standards/scripts/evals.sh in every project job and evals-fire-drill.yml (`evals_cli`, `cost_cli`), threat-live.sh (`risk_cli`), bear-down-gameday.yml (`bear_down_cli`), and cloudflare-worker.toml's `cargo install worker-build` on every Worker deploy.
- **Jobs that hold write keys:** infra-mint.yml (the `infra` CLI, 59 s for "What is due"), push-main.yml's deploy steps and all-retire-resources.yml (`chores`). These stay compiled from main until `forge/ci/tools.lock` exists (forge decision 0006 amendment).

Switch them in the order of [prebuilt-binaries-off-github](prebuilt-binaries-off-github.md): publish `bear_down_cli` and `infra` like the others, then move each read-only call site, then the jobs with write keys ([CI minutes](../docs/research/2026-12-ci-minutes.md)).

Done 2026-12-23: pull-request-ci.yml's PR checks (Security summary 44 s, Cost summary 34 s, plus `chores effects`) run attested releases of `chores`, `risk` and `cost`; `tools-clis.yml` publishes `risk` and `cost` keyed by `chores tools key`, and a CLI the PR edits is still built. Later for this job: once 10 or more PR CI runs on the new path are in the window, read `chores forge minutes` and lower `Pull Request CI`'s `p90_seconds` and `monthly_minutes` in forge/ci-budgets.toml to the measured numbers (the ratchet), after the temporary credit-cycle raise, if one is on, has ended.

Done 2026-12-29: the audit in a pull request's `plan` job. `tools-clis.yml` publishes every CLI in [tools.lock](../ci/tools.lock) (`chores`, `cost`, `evals`, `risk`, `royalty`), the [prebuilt-clis action](../../.github/actions/prebuilt-clis/action.yml) fetches and verifies them, and `JIMHILLR_TOOLS_DIR` makes the audit run them. With all five there, the job also skips restoring the audit's Rust cache. `resources.sh` and `security-check.sh` no longer repeat a search for every name. Measured in a four-core cloud sandbox on one change to two Bear Down projects, starting as CI does (dependencies cached, our own crates and all of `royalty` to build): the audit took 87 s before and 23 s after, with the same findings. Fetching the CLIs is not in that number.

Next, in order:

1. **Confirm on GitHub.** Once `chores creds runs --run <id>` shows step times, compare the `plan` job's steps on pull request runs before and after 2026-12-29, and write the numbers here.
2. **Project jobs.** Each one restores the audit's cache and compiles the evals CLI (and `cost_cli` for cost evals) to report its results, once per changed project. On pull requests, fetch `evals` and `cost` with the same action, have `evals.sh` read `JIMHILLR_TOOLS_DIR`, and restore the cache only for a project whose own tasks build an admin CLI (`standards`, `bear_down/live`). Deploy jobs keep building from source.
3. **One release of `chores`.** Move all-licenses.yml and all-free-tier-usage.yml to the action, then delete `tools-chores.yml`: its tag covers only the tree of `chores/`, so a change to a library `chores` uses doesn't make a new one.
