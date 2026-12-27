---
kind: todo
priority: priority
tags: [agent-generated]
epic: Exact clinching
order: 21
added: 2026-12-27
---

Point 6 of [decision 0026](../docs/decisions/0026-clinching-answers-carry-proofs.md) wants the long checks run every week, from the repo, on the job runner. The checks are built ([clinch_truth](../clinch_truth/README.md)): `clinch-truth last-week` plays all 43,046,721 finishes of each season's last week, and `lemmas`, `drawn`, `forward` and `short` do the rest. Pull requests run the versions without ties. What is missing is the schedule. Add a step to the [job runner](../../operate/job_runner/README.md#adding-a-step) that runs the binary, built into its image from its own stage, a cron in its `wrangler.toml`, a report in R2 and a light on pane that is red when an answer is wrong. A season takes about 3 CPU-minutes and a step may run 15 minutes, so either split the seasons over a few runs of the week or give the step `standard-4` (4 vCPU) and half the seasons a run. Declare the Container minutes in `operate/docs/cost.toml`. Move it to `operate/issues/` if that project should own it.
