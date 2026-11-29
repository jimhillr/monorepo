# performance user guide

## Who it's for

Jim, any human collaborator, and agents changing a service or site.

## Getting started

Read [rules.md](../rules.md): the summary table lists every budget and what checks it. The [README](../../README.md) links the mission, roadmap and decision.

## How to

### Find a project's budgets

Open its `docs/performance.toml` (from roadmap phase 1). A value not listed there is the default on [rules.md](../rules.md), which keeps half of each Workers Free limit in reserve.

### Change a budget

Tighten it freely. To loosen one, change `docs/performance.toml` and say why in the MR's `## Details`; the MR then needs the `performance-reviewer` (Jim) to approve it (PERF-002).

### When the perf check fails your MR

It names the rule and the value, such as "PERF-102: cookbook Worker bundle 1.2 MB, budget 1 MB". Make the change smaller or faster. Only if the new value is right, update the baseline in `docs/performance.toml` and explain it in the MR.

### When a performance eval turns red

It becomes a `FIX` issue file in the project's issues folder (PERF-401), and agents work it like any other. Look at the eval's history on pane to see when it started.

### Measure a Worker yourself

`wrangler deploy --dry-run --outdir dist` shows the bundle size. In production, Cloudflare's dashboard shows each Worker's CPU time under Metrics.

## Getting help

Open an issue in [performance/docs/issues](../issues), or ask Claude in the project chat.
