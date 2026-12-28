---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Job engine: off GitHub Actions"
order: 24
added: 2026-12-19
---

Move `evals-triage.yml` (daily: file issues for requirements that aren't green) to the job engine ([plan](../docs/plans/2026-12-off-github-actions.md)). Port `standards/scripts/evals.sh triage` to Rust; it writes issue files, so the write goes through the forge relay (waits for the relay Worker in forge, relay phase 2 from PR 1758). Count the daily live checks too (`evals verdicts --observed`, `reports/evals-observe.jsonl` in R2): until then triage files a requirement as stale that pane shows green. Done when a dry run reports the same issues and the workflow is deleted.
