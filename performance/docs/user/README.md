# performance user guide

## Who it's for

Jim, any human collaborator, and agents changing a service or site.

## Getting started

Read [rules.md](../rules.md): the summary table lists every rule and what checks it. The [README](../../README.md) links the mission, roadmap and decisions.

## How to

### Find a Worker's budgets

They are evals in the project's `evals.toml`: `load` evals for lab latency and D1 rows, `metric` evals for production CPU and latency, `http` evals with `max_ms` for probes. Each names the requirement it checks. Exceptions to the Worker size and query defaults (PERF-7xx) are in `standards/perf.toml`.

### Change a budget

Tighten it freely. To loosen one, say why in the MR's `## Details` (PERF-602). A change to `standards/perf.toml` needs the `performance-reviewer` (Jim).

### When a check fails your MR

It names the rule and the value, such as "PERF-701: cookbook Worker bundle 1.2 MB, budget 1 MB". Make the change smaller or faster. Only if the new value is right, update the budget and explain it in the MR.

### When a performance eval turns red

It becomes a `FIX` issue file in the project's issues folder (PERF-604), and agents work it like any other. Look at the eval's history on pane to see when it started.

### Load test a Worker

Only on your own machine or a runner, never against anything Cloudflare runs, previews included (PERF-201). `mise run perf` in the project starts it under `wrangler dev --local` and runs its load evals (from roadmap phase 1).

## Getting help

Open an issue in [performance/docs/issues](../issues), or ask Claude in the project chat.
