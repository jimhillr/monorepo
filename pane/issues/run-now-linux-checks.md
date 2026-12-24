---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Start checks from pane"
order: 20
added: 2026-12-24
---

Start Linux checks from pane on the [job runner](../../operate/job_runner/README.md), as [decision 0006](../docs/decisions/0006-start-checks-from-pane.md) does for the job engine. Start with the first real step that lands there, such as [jobs-security-scans](../../operate/issues/jobs-security-scans.md). Bind pane to `jhr-sv-p1-7fmhtn6d` and call `POST /run` with `main` as the commit, only for steps that change nothing. These take minutes, so answer at once and let the page poll `runs/<id>/result.json` instead of waiting (option D). The runner takes one run at a time: show its `409` as "another check is running". Add a daily limit for each check, since Container minutes past 375 a month cost money, and declare the extra minutes in `operate/docs/cost.toml`. $0 inside that allowance.
